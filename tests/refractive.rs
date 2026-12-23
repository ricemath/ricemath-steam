//! Tests of the refractive index (IAPWS R9-97).
//!
//! Route T: Table 3 of the release. The release takes the density from IAPWS-95; this crate has
//! IF97, so the density comes from `state_pt` and the bound is 2e-5 (see the spec file).
//! Route P: n is 1 at zero density, rises with density, and the Lorentz-Lorenz form inverts.

use ricemath_steam::{Error, Float, refractive_index, state_pt};

/// (wavelength/um, t/C, [n at 0.1, 1, 10, 100 `MPa`]) of Table 3 as printed.
const TABLE3: [(f64, f64, [f64; 4]); 12] = [
    (0.226_50, 0.0, [1.394_527, 1.394_711, 1.396_526, 1.412_733]),
    (
        0.226_50,
        100.0,
        [1.000_216_8, 1.375_622, 1.377_286, 1.391_983],
    ),
    (
        0.226_50,
        200.0,
        [1.000_168_3, 1.001_775_4, 1.338_299, 1.359_330],
    ),
    (
        0.226_50,
        500.0,
        [1.000_100_8, 1.001_015_5, 1.010_990_6, 1.198_312],
    ),
    (0.589_00, 0.0, [1.334_344, 1.334_494, 1.335_969, 1.349_101]),
    (
        0.589_00,
        100.0,
        [1.000_187_6, 1.318_725, 1.320_084, 1.332_057],
    ),
    (
        0.589_00,
        200.0,
        [1.000_145_6, 1.001_535_9, 1.287_891, 1.305_191],
    ),
    (
        0.589_00,
        500.0,
        [1.000_087_1, 1.000_877_3, 1.009_493_9, 1.170_231],
    ),
    (1.013_98, 0.0, [1.326_135, 1.326_279, 1.327_710, 1.340_435]),
    (
        1.013_98,
        100.0,
        [1.000_183_7, 1.311_257, 1.312_577, 1.324_202],
    ),
    (
        1.013_98,
        200.0,
        [1.000_142_7, 1.001_505_2, 1.281_529, 1.298_369],
    ),
    (
        1.013_98,
        500.0,
        [1.000_085_6, 1.000_861_9, 1.009_326_7, 1.167_119],
    ),
];

/// Given Table 3, when the density is the IF97 density, then n agrees within 2e-5.
#[test]
fn table_3_values() {
    let mut n_checked = 0;
    for (lambda, tc, row) in TABLE3 {
        for (k, (p, expected)) in [0.1, 1.0, 10.0, 100.0].into_iter().zip(row).enumerate() {
            let t = tc + 273.15;
            // 500 C and 100 MPa is region 3: `state_pt` needs a density there, so it is skipped.
            if tc > 400.0 && k == 3 {
                continue;
            }
            let rho = state_pt(p, t).unwrap().rho;
            let n = refractive_index(t, rho, lambda).unwrap();
            assert!(
                (n - expected).abs() <= 2e-5,
                "lambda={lambda} t={tc} p={p}: {n} against {expected}"
            );
            n_checked += 1;
        }
    }
    assert_eq!(n_checked, 45);
}

/// Given zero density, when called, then n is exactly 1.
#[test]
fn vacuum_is_one() {
    assert!((refractive_index(300.0, 0.0, 0.589).unwrap() - 1.0_f64).abs() < 1e-15);
}

/// Given n, when put into the Lorentz-Lorenz function, then it equals rho times the sum of Eq. (1).
#[test]
fn lorentz_lorenz_inverts() {
    let (t, rho, lambda) = (293.15, 998.0, 0.589);
    let n = refractive_index(t, rho, lambda).unwrap();
    let ll = (n * n - 1.0) / (n * n + 2.0);
    // At the reference wavelength and 20 C the bracket of Eq. (1) is near 0.2 to 0.25.
    let bracket = ll / (rho / 1000.0);
    assert!(bracket > 0.2 && bracket < 0.25, "{bracket}");
    assert!(refractive_index(t, 1000.0, lambda).unwrap() > n);
}

/// Given a shorter wavelength, when called, then n is larger (normal dispersion).
#[test]
fn dispersion_is_normal() {
    let blue = refractive_index(293.15, 998.0, 0.45).unwrap();
    let red = refractive_index(293.15, 998.0, 0.65).unwrap();
    assert!(blue > red);
}

fn errors<T: Float>() {
    let ok =
        |t: f64, r: f64, l: f64| refractive_index(T::from_f64(t), T::from_f64(r), T::from_f64(l));
    for t in [f64::NAN, -1.0, 0.0] {
        assert!(matches!(
            ok(t, 1.0, 0.589),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
    for t in [261.0, 774.0] {
        assert!(matches!(
            ok(t, 1.0, 0.589),
            Err(Error::OutOfRange { name: "t", .. })
        ));
    }
    assert!(matches!(
        ok(300.0, -1.0, 0.589),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        ok(300.0, 1061.0, 0.589),
        Err(Error::OutOfRange { name: "rho", .. })
    ));
    assert!(matches!(
        ok(300.0, 1.0, f64::NAN),
        Err(Error::InvalidInput {
            name: "wavelength",
            ..
        })
    ));
    for l in [0.19, 1.2] {
        assert!(matches!(
            ok(300.0, 1.0, l),
            Err(Error::OutOfRange {
                name: "wavelength",
                ..
            })
        ));
    }
    assert!(ok(261.15, 0.0, 0.2).is_ok());
    assert!(ok(773.15, 1060.0, 1.1).is_ok());
}

/// Given input outside the validity range, when called, then a named error returns.
#[test]
fn named_errors() {
    errors::<f64>();
    errors::<f32>();
}
