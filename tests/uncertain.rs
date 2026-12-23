//! The `_u` and `_propagate` forms of the state selectors: derivatives, bits and seams.

use ricemath_steam::region5::{
    region5, region5_ph, region5_ph_propagate, region5_ps, region5_ps_propagate,
};
use ricemath_steam::select::{
    saturated_liquid, saturated_liquid_propagate, saturated_vapor, saturated_vapor_propagate,
    state_ph, state_ph_propagate, state_ph_u, state_ps_propagate, state_ps_u, state_pt,
    state_pt_propagate, state_pt_u, thermal_coefficients_pt, thermal_coefficients_pt_propagate,
    thermal_coefficients_pt_u,
};
use ricemath_steam::uncertain::Measured;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * a.abs().max(b.abs()).max(1e-300)
}

fn fields(s: &ricemath_steam::State<f64>) -> [f64; 10] {
    [s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w]
}

#[test]
fn state_pt_gradient_matches_central_difference() {
    for &(p, t) in &[
        (10.0, 500.0),
        (0.5, 450.0),
        (30.0, 1500.0),
        (0.01, 300.0),
        (80.0, 400.0),
    ] {
        let r = state_pt_propagate(&[p, t], &[0.0, 0.0], None).unwrap();
        let (hp, ht) = (p * 1e-3, 1e-2);
        let up = fields(&state_pt(p + hp, t).unwrap());
        let dn = fields(&state_pt(p - hp, t).unwrap());
        let ut = fields(&state_pt(p, t + ht).unwrap());
        let dt = fields(&state_pt(p, t - ht).unwrap());
        for k in 0..10 {
            let g = r[k].as_ref().unwrap().gradient;
            assert!(
                close(g[0], (up[k] - dn[k]) / (2.0 * hp), 1e-4),
                "p {k} at {p},{t}"
            );
            assert!(
                close(g[1], (ut[k] - dt[k]) / (2.0 * ht), 1e-4),
                "t {k} at {p},{t}"
            );
        }
    }
}

#[test]
fn value_bits_and_exact_inputs() {
    let plain = state_pt(10.0_f64, 500.0).unwrap();
    let u = state_pt_u(Measured::exact(10.0_f64), Measured::exact(500.0)).unwrap();
    assert_eq!(u.h.unwrap().value.to_bits(), plain.h.to_bits());
    assert_eq!(u.h.unwrap().std_dev, 0.0);
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let u = state_pt_u(m(10.0, 0.01), m(500.0, 1.0)).unwrap();
    assert_eq!(u.rho.unwrap().value.to_bits(), plain.rho.to_bits());
    assert!(u.rho.unwrap().std_dev > 0.0);
    let c = thermal_coefficients_pt(10.0_f64, 500.0).unwrap();
    let cu = thermal_coefficients_pt_u(Measured::exact(10.0_f64), Measured::exact(500.0)).unwrap();
    assert_eq!(cu[2].unwrap().value.to_bits(), c[2].to_bits());
}

#[test]
fn saturated_gradient_is_total_derivative() {
    for liquid in [true, false] {
        let t = 450.0;
        let r = if liquid {
            saturated_liquid_propagate(&[t], &[0.0]).unwrap()
        } else {
            saturated_vapor_propagate(&[t], &[0.0]).unwrap()
        };
        let f = |t: f64| {
            fields(&if liquid {
                saturated_liquid(t).unwrap()
            } else {
                saturated_vapor(t).unwrap()
            })
        };
        let (a, b) = (f(t + 1e-4), f(t - 1e-4));
        for k in 0..10 {
            let g = r[k].as_ref().unwrap().gradient[0];
            assert!(
                close(g, (a[k] - b[k]) / 2e-4, 1e-5),
                "liquid {liquid} field {k}"
            );
        }
    }
}

#[test]
fn thermal_coefficients_gradient() {
    let (p, t) = (10.0, 500.0);
    let r = thermal_coefficients_pt_propagate(&[p, t], &[0.0, 0.0], None).unwrap();
    let (hp, ht) = (1e-5, 1e-4);
    let f = |p: f64, t: f64| thermal_coefficients_pt(p, t).unwrap();
    for (k, out) in r.iter().enumerate() {
        let g = out.as_ref().unwrap().gradient;
        assert!(close(
            g[0],
            (f(p + hp, t)[k] - f(p - hp, t)[k]) / (2.0 * hp),
            1e-5
        ));
        assert!(close(
            g[1],
            (f(p, t + ht)[k] - f(p, t - ht)[k]) / (2.0 * ht),
            1e-5
        ));
    }
}

#[test]
fn region5_inverse_gradient_is_implicit() {
    let a = region5(0.5_f64, 1500.0).unwrap();
    let b = region5(30.0_f64, 2000.0).unwrap();
    let rh = region5_ph_propagate(&[0.5, a.h], &[0.0, 0.0], None).unwrap();
    let rs = region5_ps_propagate(&[30.0, b.s], &[0.0, 0.0], None).unwrap();
    // dT/dh at constant p is 1/cp; dT/ds at constant p is T/cp.
    assert!(close(rh[1].as_ref().unwrap().gradient[1], 1.0 / a.cp, 1e-9));
    assert!(close(rs[1].as_ref().unwrap().gradient[1], b.t / b.cp, 1e-9));
    let (hh, hp) = (1e-3, 1e-6);
    let d = (region5_ph(0.5, a.h + hh).unwrap().rho - region5_ph(0.5, a.h - hh).unwrap().rho)
        / (2.0 * hh);
    assert!(close(rh[2].as_ref().unwrap().gradient[1], d, 1e-4));
    let d = (region5_ps(30.0 + hp, b.s).unwrap().h - region5_ps(30.0 - hp, b.s).unwrap().h)
        / (2.0 * hp);
    assert!(close(rs[5].as_ref().unwrap().gradient[0], d, 1e-4));
}

#[test]
fn saturation_line_is_a_jump_for_density() {
    use ricemath_steam::region4::saturation_pressure;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let t = 450.0;
    let p = saturation_pressure(t).unwrap() * (1.0 + 1e-9);
    let r = state_pt_u(m(p, 1e-4), m(t, 0.01)).unwrap();
    assert!(r.rho.is_err());
    assert!(r.h.is_err());
    assert!(r.t.is_ok_and(|x| x.warning.is_some()));
    // Far from the seam there is no warning.
    let r = state_pt_u(m(p * 2.0, 1e-4), m(t, 0.01)).unwrap();
    assert!(r.rho.is_ok_and(|x| x.warning.is_none()));
}

#[test]
fn high_temperature_seam_gives_corner_for_h_and_jump_for_cp() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = state_pt_u(m(1.0, 0.001), m(1073.15, 0.5)).unwrap();
    assert!(r.h.is_ok_and(|x| x.warning.is_some()));
    assert!(r.cp.is_err());
}

#[test]
fn near_limit_and_bad_std_dev() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = state_pt_u(m(0.001, 0.01), m(400.0, 1.0)).unwrap();
    assert_eq!(r.p.unwrap().warning.unwrap().input, "p");
    assert!(state_pt_propagate(&[10.0_f64, 500.0], &[f64::NAN, 0.0], None).is_err());
    let bad = [[1.0, 2.0], [2.0, 1.0]];
    assert!(state_pt_propagate(&[10.0_f64, 500.0], &[0.0, 0.0], Some(&bad)).is_err());
}

#[test]
fn inverse_state_gradient_is_implicit() {
    let a = state_pt(10.0_f64, 500.0).unwrap();
    let r = state_ph_propagate(&[10.0_f64, a.h], &[0.0, 0.0], None).unwrap();
    // dT/dh at constant p is 1/cp.
    assert!(close(r[1].as_ref().unwrap().gradient[1], 1.0 / a.cp, 1e-9));
    let b = state_ps_propagate(&[10.0_f64, a.s], &[0.0, 0.0], None).unwrap();
    assert!(close(b[1].as_ref().unwrap().gradient[1], a.t / a.cp, 1e-9));
    // Value bits equal the plain call; all inputs exact give std_dev 0.
    let u = state_ph_u(Measured::exact(10.0_f64), Measured::exact(a.h)).unwrap();
    let plain = state_ph(10.0_f64, a.h).unwrap();
    assert_eq!(u.t.unwrap().value.to_bits(), plain.t.to_bits());
    assert_eq!(u.t.unwrap().std_dev, 0.0);
    // The density with a pressure uncertainty has a finite, positive std_dev.
    let w = state_ps_u(
        Measured::new(10.0_f64, 0.01).unwrap(),
        Measured::new(a.s, 0.01).unwrap(),
    );
    assert!(w.unwrap().rho.unwrap().std_dev > 0.0);
}
