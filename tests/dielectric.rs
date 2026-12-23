//! Tests of the static dielectric constant (IAPWS R8-97).
//!
//! Route T: Table 4 of the release (density and dielectric constant at given (p, T)).
//! Route P: the g factor implied by the result is physical; the constant rises with density.

use ricemath_steam::{Error, Float, dielectric_constant};

/// mol/dm^3 times this is kg/m^3 (molar mass 0.018 015 268 kg/mol of Table 1).
const MOLAR_MASS: f64 = 18.015_268;

/// (T/K, rho/mol dm^-3, eps) of Table 4 as printed.
const TABLE4: [(f64, f64, f64); 10] = [
    (240.0, 54.337_01, 104.349_82),
    (300.0, 55.317_35, 77.747_35),
    (300.0, 55.561_48, 78.112_69),
    (300.0, 68.692_65, 103.696_32),
    (650.0, 2.246_92, 1.267_15),
    (650.0, 40.310_90, 17.717_33),
    (650.0, 52.586_36, 26.621_32),
    (870.0, 1.452_75, 1.127_21),
    (870.0, 20.989_27, 4.982_81),
    (870.0, 45.013_76, 15.097_46),
];

/// Given Table 4, when the function runs, then it agrees within one unit of the last digit.
#[test]
fn table_4_values() {
    for (t, rho, eps) in TABLE4 {
        let got = dielectric_constant(t, rho * MOLAR_MASS).unwrap();
        assert!(
            (got - eps).abs() <= 3e-5, // half a unit of eps plus the effect of the density rounded to 7 digits
            "t={t} rho={rho}: {got} against {eps}"
        );
    }
}

/// Given an f32 argument, when called, then the result is the f64 result rounded once.
#[test]
fn f32_is_rounded_f64() {
    let a = dielectric_constant(300.0_f32, 997.0_f32).unwrap();
    let b = dielectric_constant(300.0_f64, 997.0_f64).unwrap();
    assert!((f64::from(a) - b).abs() <= 1e-5 * b);
}

/// Given a result, when Eq. (2) is solved for A, then Eq. (3) gives a physical g (1.5 to 3.5).
#[test]
fn implied_g_factor_is_physical() {
    let (t, rho) = (400.0, 900.0);
    let eps = dielectric_constant(t, rho).unwrap();
    let molar = rho / (MOLAR_MASS * 1e-3);
    let eps0 = 1.0 / (4e-7 * core::f64::consts::PI * 299_792_458.0_f64.powi(2));
    let b = 6.022_136_7e23 * 1.636e-40 * molar / (3.0 * eps0);
    let left = (eps - 1.0) / (eps + 2.0);
    let a = (left - b) * (2.0 * eps + 1.0) * (eps + 2.0) / eps;
    let g = a * eps0 * 1.380_658e-23 * t / (6.022_136_7e23 * 6.138e-30_f64.powi(2) * molar);
    assert!(g > 1.5 && g < 3.5, "g = {g}");
}

/// Given rising density at fixed T, when called, then the constant rises; it is 1 at rho = 0.
#[test]
fn rises_with_density_and_is_one_in_vacuum() {
    assert!((dielectric_constant(500.0, 0.0).unwrap() - 1.0_f64).abs() < 1e-15);
    let mut prev = 1.0;
    for i in 1..=13 {
        let eps = dielectric_constant(500.0, 100.0 * f64::from(i)).unwrap();
        assert!(eps > prev);
        prev = eps;
    }
}

fn errors<T: Float>() {
    let call = |t: f64, r: f64| dielectric_constant(T::from_f64(t), T::from_f64(r));
    for t in [f64::NAN, f64::INFINITY, -1.0, 0.0] {
        assert!(matches!(
            call(t, 1.0),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
    for t in [237.0, 874.0] {
        assert!(matches!(
            call(t, 1.0),
            Err(Error::OutOfRange { name: "t", .. })
        ));
    }
    for rho in [f64::NAN, -1.0] {
        assert!(matches!(
            call(300.0, rho),
            Err(Error::InvalidInput { name: "rho", .. })
        ));
    }
    assert!(matches!(
        call(300.0, 1301.0),
        Err(Error::OutOfRange { name: "rho", .. })
    ));
    assert!(call(238.0, 0.0).is_ok());
    assert!(call(873.0, 1300.0).is_ok());
}

/// Given input outside the validity range, when called, then a named error returns.
#[test]
fn named_errors() {
    errors::<f64>();
    errors::<f32>();
}
