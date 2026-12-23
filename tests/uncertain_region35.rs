//! Finite-difference check of the region 3 and region 5 gradients.
use ricemath_steam::region3::*;
use ricemath_steam::region5::*;
#[test]
fn fd() {
    let h = 1e-5;
    let f = |rho: f64, t: f64| region3(rho, t).unwrap();
    let g = region3_propagate(&[500.0, 650.0], &[0.0; 2], None).unwrap();
    for k in 0..10 {
        let a = g[k].unwrap();
        let d = (f(500.0 + h, 650.0).h - f(500.0 - h, 650.0).h) / (2.0 * h);
        if k == 5 {
            assert!(
                (a.gradient[0] - d).abs() < 1e-6 * d.abs().max(1e-3),
                "{} {}",
                a.gradient[0],
                d
            );
        }
    }
    let g = region3_pt_propagate(&[40.0, 700.0], &[0.0; 2], None).unwrap();
    let f = |p: f64, t: f64| region3_pt(p, t).unwrap();
    let d = (f(40.0 + h, 700.0).h - f(40.0 - h, 700.0).h) / (2.0 * h);
    assert!(
        (g[5].unwrap().gradient[0] - d).abs() < 1e-5 * d.abs(),
        "{} {}",
        g[5].unwrap().gradient[0],
        d
    );
    let g = saturated_liquid_region3_propagate(&[640.0], &[0.0]).unwrap();
    let f = |t: f64| saturated_liquid_region3(t).unwrap();
    let d = (f(640.0 + h).h - f(640.0 - h).h) / (2.0 * h);
    assert!(
        (g[5].unwrap().gradient[0] - d).abs() < 1e-5 * d.abs(),
        "{} {}",
        g[5].unwrap().gradient[0],
        d
    );
    let g = saturated_vapor_region3_propagate(&[640.0], &[0.0]).unwrap();
    let f = |t: f64| saturated_vapor_region3(t).unwrap();
    let d = (f(640.0 + h).s - f(640.0 - h).s) / (2.0 * h);
    assert!(
        (g[6].unwrap().gradient[0] - d).abs() < 1e-5 * d.abs(),
        "{} {}",
        g[6].unwrap().gradient[0],
        d
    );
    let g = region5_propagate(&[1.0, 1500.0], &[0.0; 2], None).unwrap();
    let d = (region5(1.0, 1500.0 + h).unwrap().h - region5(1.0, 1500.0 - h).unwrap().h) / (2.0 * h);
    assert!((g[5].unwrap().gradient[1] - d).abs() < 1e-6 * d.abs());
}

use ricemath_steam::conductivity::*;
use ricemath_steam::conductivity_critical::*;
use ricemath_steam::uncertain::UncertainError;

fn central(f: impl Fn(f64) -> f64, x: f64, h: f64) -> f64 {
    (f(x + h) - f(x - h)) / (2.0 * h)
}

#[test]
fn conductivity_gradients_match_finite_differences() {
    let g =
        thermal_conductivity_background_propagate(&[998.0_f64, 300.0], &[0.0; 2], None).unwrap();
    let d0 = central(
        |r| thermal_conductivity_background(r, 300.0).unwrap(),
        998.0,
        1e-3,
    );
    let d1 = central(
        |t| thermal_conductivity_background(998.0, t).unwrap(),
        300.0,
        1e-4,
    );
    assert!((g.gradient[0] - d0).abs() < 1e-6 * d0.abs());
    assert!((g.gradient[1] - d1).abs() < 1e-6 * d1.abs());
    let g = thermal_conductivity_rho_t_propagate(&[550.0_f64, 700.0], &[0.0; 2], None).unwrap();
    let d0 = central(
        |r| thermal_conductivity_rho_t(r, 700.0).unwrap(),
        550.0,
        1e-3,
    );
    let d1 = central(
        |t| thermal_conductivity_rho_t(550.0, t).unwrap(),
        700.0,
        1e-4,
    );
    assert!(
        (g.gradient[0] - d0).abs() < 1e-5 * d0.abs(),
        "{} {d0}",
        g.gradient[0]
    );
    assert!(
        (g.gradient[1] - d1).abs() < 1e-5 * d1.abs(),
        "{} {d1}",
        g.gradient[1]
    );
    for (p, t) in [(10.0, 500.0), (1.0, 500.0), (40.0, 700.0), (1.0, 1120.0)] {
        let g = thermal_conductivity_propagate(&[p, t], &[0.0; 2], None).unwrap();
        let d0 = central(|x| thermal_conductivity(x, t).unwrap(), p, 1e-6);
        let d1 = central(|x| thermal_conductivity(p, x).unwrap(), t, 1e-4);
        assert!(
            (g.gradient[0] - d0).abs() < 1e-5 * d0.abs().max(1e-9),
            "{p} {t}: {} {d0}",
            g.gradient[0]
        );
        assert!(
            (g.gradient[1] - d1).abs() < 1e-5 * d1.abs().max(1e-9),
            "{p} {t}: {} {d1}",
            g.gradient[1]
        );
    }
}

#[test]
fn values_have_the_bits_of_the_plain_call() {
    use ricemath_steam::uncertain::Measured;
    let k = thermal_conductivity_u(
        Measured::new(10.0_f64, 0.01).unwrap(),
        Measured::new(500.0, 1.0).unwrap(),
    )
    .unwrap();
    assert_eq!(
        k.value.to_bits(),
        thermal_conductivity(10.0_f64, 500.0).unwrap().to_bits()
    );
    let s = region3_pt_u(
        Measured::new(40.0_f64, 0.1).unwrap(),
        Measured::new(700.0, 1.0).unwrap(),
    )
    .unwrap();
    assert_eq!(
        s.rho.unwrap().value.to_bits(),
        region3_pt(40.0_f64, 700.0).unwrap().rho.to_bits()
    );
}

#[test]
fn near_limit_and_errors() {
    use ricemath_steam::uncertain::{Measured, WarningKind};
    let s = region5_u(
        Measured::new(1.0_f64, 0.01).unwrap(),
        Measured::new(1074.0, 1.0).unwrap(),
    )
    .unwrap();
    assert_eq!(s.h.unwrap().warning.unwrap().kind, WarningKind::NearLimit);
    let k = thermal_conductivity_background_u(
        Measured::new(0.5_f64, 1.0).unwrap(),
        Measured::new(300.0, 0.1).unwrap(),
    )
    .unwrap();
    assert_eq!(k.warning.unwrap().input, "rho");
    assert!(matches!(
        region3_propagate(&[500.0_f64, 650.0], &[-1.0, 0.0], None),
        Err(UncertainError::BadStdDev { .. })
    ));
    assert!(matches!(
        thermal_conductivity_propagate(
            &[10.0_f64, 500.0],
            &[0.0; 2],
            Some(&[[1.0, 2.0], [2.0, 1.0]])
        ),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

/// A density seam: from both sides the corner or the jump rule gives a finite std_dev or an error.
#[test]
fn density_seam_is_classified() {
    for rho in [0.776_397_516 * 322.0 - 0.01, 0.776_397_516 * 322.0 + 0.01] {
        let r = thermal_conductivity_rho_t_propagate(&[rho, 700.0_f64], &[0.5, 0.2], None);
        match r {
            Ok(x) => assert!(x.output.std_dev.is_finite() && x.output.warning.is_some()),
            Err(e) => assert!(matches!(e, UncertainError::Unavailable(_))),
        }
    }
}
