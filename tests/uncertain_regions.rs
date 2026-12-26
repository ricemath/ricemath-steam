//! The `_u` and `_propagate` forms of regions 1, 2 and 4, the metastable steam, the refractive
//! index and the dielectric constant: bits, exact inputs, warnings, errors, correlation and a
//! fixed-seed Monte Carlo run. The derivative values are replayed against mpmath in
//! `tests/uncertain_reference.rs`.

use ricemath_steam::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_steam::{dielectric, refractive, region1, region2, region2_metastable, region4};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn values_have_the_bits_of_the_plain_call() {
    let s = region1::region1_u(m(3.0, 0.01), m(300.0, 1.0)).unwrap();
    let p = region1(3.0_f64, 300.0).unwrap();
    assert_eq!(s.h.unwrap().value.to_bits(), p.h.to_bits());
    assert_eq!(s.w.unwrap().value.to_bits(), p.w.to_bits());
    let s = region2::region2_u(m(1.0, 0.01), m(500.0, 1.0)).unwrap();
    let p = region2(1.0_f64, 500.0).unwrap();
    assert_eq!(s.cp.unwrap().value.to_bits(), p.cp.to_bits());
    let s = region2_metastable::region2_metastable_u(m(1.0, 0.01), m(450.0, 1.0)).unwrap();
    let p = region2_metastable(1.0_f64, 450.0).unwrap();
    assert_eq!(s.v.unwrap().value.to_bits(), p.v.to_bits());
    let r = region4::saturation_pressure_u(m(373.15, 0.1)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        region4::saturation_pressure(373.15_f64).unwrap().to_bits()
    );
    let r = refractive::refractive_index_u(m(298.15, 0.1), m(997.0, 1.0), m(0.589, 0.001)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        refractive::refractive_index(298.15_f64, 997.0, 0.589)
            .unwrap()
            .to_bits()
    );
    let r = dielectric::dielectric_constant_u(m(298.15, 0.1), m(997.0, 1.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        dielectric::dielectric_constant(298.15_f64, 997.0)
            .unwrap()
            .to_bits()
    );
}

#[test]
fn f32_value_is_the_plain_f32_result() {
    let mf = |v: f32, s: f32| Measured::new(v, s).unwrap();
    let r = region4::saturation_pressure_u(mf(373.15, 0.1)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        region4::saturation_pressure(373.15_f32).unwrap().to_bits()
    );
    let r = region4::vaporization_enthalpy_u(mf(400.0, 0.1)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        region4::vaporization_enthalpy(400.0_f32).unwrap().to_bits()
    );
}

#[test]
fn exact_inputs_give_std_dev_zero() {
    let e = Measured::exact;
    assert_eq!(
        region4::saturation_temperature_slope_u(e(1.0_f64))
            .unwrap()
            .std_dev,
        0.0
    );
    assert_eq!(
        region4::vaporization_enthalpy_u(e(400.0_f64))
            .unwrap()
            .std_dev,
        0.0
    );
    let s = region1::region1_u(e(3.0_f64), e(300.0)).unwrap();
    assert_eq!(s.rho.unwrap().std_dev, 0.0);
    let r = refractive::refractive_index_u(e(298.15_f64), e(997.0), e(0.589)).unwrap();
    assert_eq!(r.std_dev, 0.0);
}

/// The gradient of each one-input function is the derivative of the plain function.
#[test]
fn region4_gradients_match_central_differences() {
    let h = 1e-4;
    let check = |g: f64, up: f64, dn: f64, step: f64| {
        let want = (up - dn) / (2.0 * step);
        assert!((g - want).abs() <= 1e-5 * want.abs(), "{g} vs {want}");
    };
    for t in [300.0, 450.0, 600.0] {
        let g = region4::saturation_pressure_slope_propagate(&[t], &[0.0], None).unwrap();
        check(
            g.gradient[0],
            region4::saturation_pressure_slope(t + h).unwrap(),
            region4::saturation_pressure_slope(t - h).unwrap(),
            h,
        );
        let g = region4::vaporization_enthalpy_propagate(&[t], &[0.0], None).unwrap();
        check(
            g.gradient[0],
            region4::vaporization_enthalpy(t + h).unwrap(),
            region4::vaporization_enthalpy(t - h).unwrap(),
            h,
        );
    }
    for p in [0.01, 1.0, 15.0] {
        let g = region4::saturation_temperature_propagate(&[p], &[0.0], None).unwrap();
        check(
            g.gradient[0],
            region4::saturation_temperature(p + h * 1e-2).unwrap(),
            region4::saturation_temperature(p - h * 1e-2).unwrap(),
            h * 1e-2,
        );
    }
}

#[test]
fn near_limit_names_each_input() {
    let w = |x: Option<ricemath_steam::uncertain::Warning>| {
        let w = x.expect("a warning");
        assert_eq!(w.kind, WarningKind::NearLimit);
        w.input
    };
    assert_eq!(
        w(region4::saturation_pressure_u(m(274.0, 1.0))
            .unwrap()
            .warning),
        "t"
    );
    assert_eq!(
        w(region4::saturation_temperature_u(m(0.0007, 0.0001))
            .unwrap()
            .warning),
        "p"
    );
    assert_eq!(
        w(region4::vaporization_enthalpy_u(m(622.0, 1.0))
            .unwrap()
            .warning),
        "t"
    );
    assert_eq!(
        w(
            dielectric::dielectric_constant_u(m(298.15, 0.1), m(1.0, 1.0))
                .unwrap()
                .warning
        ),
        "rho"
    );
    assert_eq!(
        w(
            dielectric::dielectric_constant_u(m(239.0, 1.0), m(900.0, 1.0))
                .unwrap()
                .warning
        ),
        "t"
    );
    assert_eq!(
        w(
            refractive::refractive_index_u(m(298.15, 0.1), m(997.0, 1.0), m(1.09, 0.01))
                .unwrap()
                .warning
        ),
        "wavelength"
    );
    let s = region1::region1_u(m(30.0, 0.01), m(623.0, 1.0)).unwrap();
    assert_eq!(w(s.h.unwrap().warning), "t");
    let s = region2::region2_u(m(99.99, 0.01), m(1000.0, 1.0)).unwrap();
    assert_eq!(w(s.h.unwrap().warning), "p");
    let s = region2_metastable::region2_metastable_u(m(1.0, 0.01), m(450.0, 5.0)).unwrap();
    assert_eq!(w(s.h.unwrap().warning), "t");
    // Far from the limits there is no warning.
    assert!(
        region4::saturation_pressure_u(m(400.0, 0.1))
            .unwrap()
            .warning
            .is_none()
    );
}

#[test]
fn bad_inputs_are_errors() {
    assert!(matches!(
        Measured::new(1.0_f64, -1.0).map_err(UncertainError::from),
        Err(UncertainError::BadStdDev { .. })
    ));
    // A nominal value outside the range is the plain error.
    assert!(matches!(
        region4::saturation_pressure_u(m(200.0, 0.1)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        region2_metastable::region2_metastable_u(m(1.0, 0.1), m(300.0, 0.1)),
        Err(UncertainError::Plain(_))
    ));
    // A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite.
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert!(matches!(
        region1::region1_propagate(&[3.0_f64, 300.0], &[0.1, 1.0], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let bad = [[2.0, 0.0], [0.0, 1.0]];
    assert!(matches!(
        dielectric::dielectric_constant_propagate(&[298.15_f64, 997.0], &[0.1, 1.0], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let bad = [[1.0, 0.0, 0.9], [0.0, 1.0, -0.9], [0.9, -0.9, 1.0]];
    assert!(matches!(
        refractive::refractive_index_propagate(&[298.15_f64, 997.0, 0.589], &[0.1; 3], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

/// The `std_dev` follows the formula of the owner, with and without correlation.
#[test]
fn correlation_changes_the_std_dev_as_the_formula_says() {
    let v = [298.15_f64, 997.0];
    let s = [0.5, 2.0];
    let none = dielectric::dielectric_constant_propagate(&v, &s, None).unwrap();
    let g = none.gradient;
    let diag = ((g[0] * s[0]).powi(2) + (g[1] * s[1]).powi(2)).sqrt();
    assert!((none.output.std_dev - diag).abs() <= 1e-12 * diag);
    let r = [[1.0, 0.8], [0.8, 1.0]];
    let lin = dielectric::dielectric_constant_propagate(&v, &s, Some(&r)).unwrap();
    let want =
        ((g[0] * s[0]).powi(2) + (g[1] * s[1]).powi(2) + 2.0 * 0.8 * g[0] * s[0] * g[1] * s[1])
            .sqrt();
    assert!((lin.output.std_dev - want).abs() <= 1e-12 * want);
}

/// A fixed-seed Monte Carlo run through the plain function: the linear `std_dev` agrees within 3%.
fn monte_carlo(mean: &[f64], sd: &[f64], corr_ab: Option<f64>, f: &dyn Fn(&[f64]) -> f64) -> f64 {
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut uniform = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (f64::from(u32::try_from(state >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    };
    let mut normal = move || {
        let (a, b) = (uniform(), uniform());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    };
    let n = 20_000;
    let (mut sum, mut sum2) = (0.0, 0.0);
    for _ in 0..n {
        let z: Vec<f64> = mean.iter().map(|_| normal()).collect();
        let mut x: Vec<f64> = mean
            .iter()
            .zip(sd)
            .zip(&z)
            .map(|((m, s), z)| m + s * z)
            .collect();
        if let (Some(r), true) = (corr_ab, x.len() > 1) {
            x[1] = mean[1] + sd[1] * (r * z[0] + (1.0 - r * r).sqrt() * z[1]);
        }
        let y = f(&x);
        sum += y;
        sum2 += y * y;
    }
    let mean_y = sum / f64::from(n);
    (sum2 / f64::from(n) - mean_y * mean_y).sqrt()
}

#[test]
fn monte_carlo_agrees_for_five_functions() {
    let close = |a: f64, b: f64| assert!((a - b).abs() <= 0.03 * b, "{a} vs {b}");
    let r = region4::saturation_pressure_u(m(450.0, 1.0)).unwrap();
    close(
        r.std_dev,
        monte_carlo(&[450.0], &[1.0], None, &|x| {
            region4::saturation_pressure(x[0]).unwrap()
        }),
    );
    let r = region4::vaporization_enthalpy_u(m(450.0, 2.0)).unwrap();
    close(
        r.std_dev,
        monte_carlo(&[450.0], &[2.0], None, &|x| {
            region4::vaporization_enthalpy(x[0]).unwrap()
        }),
    );
    let r = refractive::refractive_index_u(m(298.15, 2.0), m(997.0, 5.0), m(0.589, 0.01)).unwrap();
    close(
        r.std_dev,
        monte_carlo(&[298.15, 997.0, 0.589], &[2.0, 5.0, 0.01], None, &|x| {
            refractive::refractive_index(x[0], x[1], x[2]).unwrap()
        }),
    );
    let s = region1::region1_u(m(3.0, 0.1), m(300.0, 2.0)).unwrap();
    close(
        s.h.unwrap().std_dev,
        monte_carlo(&[3.0, 300.0], &[0.1, 2.0], None, &|x| {
            region1(x[0], x[1]).unwrap().h
        }),
    );
    // Correlated inputs (r = 0.9).
    let v = [298.15_f64, 997.0];
    let sd = [2.0, 5.0];
    let r = [[1.0, 0.9], [0.9, 1.0]];
    let got = dielectric::dielectric_constant_propagate(&v, &sd, Some(&r)).unwrap();
    close(
        got.output.std_dev,
        monte_carlo(&v, &sd, Some(0.9), &|x| {
            dielectric::dielectric_constant(x[0], x[1]).unwrap()
        }),
    );
}
