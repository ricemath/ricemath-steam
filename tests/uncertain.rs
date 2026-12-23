//! Tests of the uncertain forms of part 2 (surface tension and viscosity so far).
//!
//! Given exact inputs, the value bits equal the plain bits and std_dev is 0. The gradient agrees
//! with a central difference of the plain function; near_limit names the input.
use ricemath_steam::surface::{surface_tension, surface_tension_propagate, surface_tension_u};
use ricemath_steam::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_steam::viscosity::{viscosity, viscosity_propagate, viscosity_u};

#[test]
fn value_bits_equal_plain_and_exact_gives_zero() {
    for t in [273.15_f64, 373.15, 600.0, 647.096] {
        let r = surface_tension_u(Measured::exact(t)).unwrap();
        assert_eq!(r.value.to_bits(), surface_tension(t).unwrap().to_bits());
        assert_eq!(r.std_dev, 0.0);
    }
    for (rho, t) in [
        (0.0_f64, 300.0),
        (998.0, 300.0),
        (322.0, 650.0),
        (5.0, 1173.15),
    ] {
        let r = viscosity_u(Measured::exact(rho), Measured::exact(t)).unwrap();
        assert_eq!(r.value.to_bits(), viscosity(rho, t).unwrap().to_bits());
        assert_eq!(r.std_dev, 0.0);
    }
    let r = surface_tension_u(Measured::exact(373.15_f32)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        surface_tension(373.15_f32).unwrap().to_bits()
    );
}

#[test]
fn gradients_match_central_differences() {
    for t in [280.0_f64, 373.15, 500.0, 640.0] {
        let g = surface_tension_propagate(&[t], &[0.0], None)
            .unwrap()
            .gradient[0];
        let h = 1e-5;
        let d = (surface_tension(t + h).unwrap() - surface_tension(t - h).unwrap()) / (2.0 * h);
        assert!(
            (g - d).abs() <= 1e-6 * d.abs().max(1e-6),
            "t={t} g={g} d={d}"
        );
    }
    for (rho, t) in [
        (0.5_f64, 400.0),
        (998.0, 300.0),
        (322.0, 650.0),
        (700.0, 900.0),
        (50.0, 1100.0),
    ] {
        let g = viscosity_propagate(&[rho, t], &[0.0, 0.0], None)
            .unwrap()
            .gradient;
        let (hr, ht) = (1e-4 * rho.max(1.0), 1e-4);
        let dr = (viscosity(rho + hr, t).unwrap() - viscosity(rho - hr, t).unwrap()) / (2.0 * hr);
        let dt = (viscosity(rho, t + ht).unwrap() - viscosity(rho, t - ht).unwrap()) / (2.0 * ht);
        assert!((g[0] - dr).abs() <= 1e-5 * dr.abs(), "rho {g:?} {dr}");
        assert!((g[1] - dt).abs() <= 1e-5 * dt.abs(), "t {g:?} {dt}");
    }
}

#[test]
fn correlated_inputs_use_the_matrix() {
    let g = viscosity_propagate(&[998.0_f64, 300.0], &[0.0, 0.0], None)
        .unwrap()
        .gradient;
    let u = [2.0, 0.5];
    let r = [[1.0, 0.8], [0.8, 1.0]];
    let c = viscosity_propagate(&[998.0_f64, 300.0], &u, Some(&r)).unwrap();
    let want =
        (g[0] * g[0] * 4.0 + g[1] * g[1] * 0.25 + 2.0 * g[0] * g[1] * 2.0 * 0.5 * 0.8).sqrt();
    assert!((c.output.std_dev - want).abs() <= 1e-12 * want);
    let bad = [[1.0, 0.8], [0.7, 1.0]];
    assert!(matches!(
        viscosity_propagate(&[998.0_f64, 300.0], &u, Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    assert!(matches!(
        viscosity_propagate(&[998.0_f64, 300.0], &[-1.0, 0.0], None),
        Err(UncertainError::BadStdDev { input: "rho" })
    ));
}

#[test]
fn near_limit_names_the_input() {
    let w = surface_tension_u(Measured::new(647.0_f64, 0.1).unwrap())
        .unwrap()
        .warning
        .unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "t"));
    let w = viscosity_u(
        Measured::new(1.0_f64, 1.0).unwrap(),
        Measured::new(300.0, 0.1).unwrap(),
    )
    .unwrap()
    .warning
    .unwrap();
    assert_eq!(w.input, "rho");
    let w = viscosity_u(
        Measured::new(500.0_f64, 1.0).unwrap(),
        Measured::new(274.0, 1.0).unwrap(),
    )
    .unwrap()
    .warning
    .unwrap();
    assert_eq!(w.input, "t");
    // A nominal value outside the range is an error, as in the plain call.
    assert!(surface_tension_u(Measured::new(700.0_f64, 0.1).unwrap()).is_err());
}

#[test]
fn surface_clamp_corner_has_slope_zero_and_no_step() {
    let r = surface_tension_propagate(&[647.096_f64], &[0.5], None).unwrap();
    assert_eq!(r.gradient[0], 0.0);
    assert_eq!(r.output.value, 0.0);
    assert!(r.output.warning.is_some());
}

#[test]
fn region5_coefficients_exact_value_and_gradient() {
    use ricemath_steam::region5::{
        region5_thermal_coefficients, region5_thermal_coefficients_propagate,
        region5_thermal_coefficients_u,
    };
    for (p, t) in [(0.5_f64, 1500.0), (10.0, 1200.0), (40.0, 2000.0)] {
        let plain = region5_thermal_coefficients(p, t).unwrap();
        let u = region5_thermal_coefficients_u(Measured::exact(p), Measured::exact(t)).unwrap();
        for k in 0..3 {
            assert_eq!(u[k].value.to_bits(), plain[k].to_bits());
            assert_eq!(u[k].std_dev, 0.0);
        }
        let r = region5_thermal_coefficients_propagate(&[p, t], &[0.0, 0.0], None).unwrap();
        let (hp, ht) = (1e-5 * p, 1e-5 * t);
        let (pp, pm) = (
            region5_thermal_coefficients(p + hp, t).unwrap(),
            region5_thermal_coefficients(p - hp, t).unwrap(),
        );
        let (tp, tm) = (
            region5_thermal_coefficients(p, t + ht).unwrap(),
            region5_thermal_coefficients(p, t - ht).unwrap(),
        );
        for k in 0..3 {
            let dp = (pp[k] - pm[k]) / (2.0 * hp);
            let dt = (tp[k] - tm[k]) / (2.0 * ht);
            assert!(
                (r[k].gradient[0] - dp).abs() <= 1e-4 * dp.abs().max(1e-12),
                "{k} p {} {dp}",
                r[k].gradient[0]
            );
            assert!(
                (r[k].gradient[1] - dt).abs() <= 1e-4 * dt.abs().max(1e-12),
                "{k} t {} {dt}",
                r[k].gradient[1]
            );
        }
    }
    let w = region5_thermal_coefficients_u(
        Measured::new(0.5_f64, 0.01).unwrap(),
        Measured::new(1074.0, 2.0).unwrap(),
    )
    .unwrap();
    assert_eq!(w[0].warning.unwrap().input, "t");
}
