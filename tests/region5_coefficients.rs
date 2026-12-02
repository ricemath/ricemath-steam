//! Thermal coefficient oracle replay and thermodynamic identities.
use ricemath_steam::{Error, Float, region5::region5_thermal_coefficients, region5};

fn replay<T: Float>(text: &str) {
    let mut counts = (0, 0);
    // Given generated rows, when evaluated, then every component meets its own bound.
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let c: [&str; 13] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        assert_eq!(c[0], "region5_thermal_coefficients");
        let p = T::from_f64(c[1].parse().unwrap());
        let t = T::from_f64(c[2].parse().unwrap());
        let got = region5_thermal_coefficients(p, t);
        if c[3] != "-" {
            let code = match got.unwrap_err() {
                Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                Error::OutOfRange { name, .. } => format!("OutOfRange:{name}"),
                e => format!("{e:?}"),
            };
            assert_eq!(code, c[3]);
            counts.1 += 1;
            continue;
        }
        for (i, y) in got.unwrap().into_iter().enumerate() {
            let o: f64 = c[4 + 3 * i].parse().unwrap();
            let bound = c[5 + 3 * i].parse::<f64>().unwrap()
                * c[6 + 3 * i].parse::<f64>().unwrap()
                * T::EPSILON.to_f64();
            assert!(
                (y.to_f64() - o).abs() <= bound,
                "{line}: component {i}, got {y:?}"
            );
            if i < 2 {
                assert!(y.to_f64() > 0.0);
            }
        }
        counts.0 += 1;
    }
    assert_eq!(counts.0, 20);
    assert_eq!(counts.1, 10);
}

#[test]
fn oracle_f64() {
    replay::<f64>(include_str!("data/region5_coefficients.tsv"));
}
#[test]
fn oracle_f32() {
    replay::<f32>(include_str!("data/region5_coefficients_f32.tsv"));
}

#[test]
fn release_heat_capacity_identity() {
    let mut count = 0;
    // Given release verification states, when coefficients are evaluated, then cp-cv obeys the identity.
    for line in include_str!("fixtures/values.tsv").lines() {
        let Ok(c): Result<[&str; 11], _> = line.split('\t').collect::<Vec<_>>().try_into() else {
            continue;
        };
        if c[0] != "region5.h" || c[7] == "-" {
            continue;
        }
        let p: f64 = c[1].parse().unwrap();
        let t: f64 = c[2].parse().unwrap();
        let st = region5(p, t).unwrap();
        let [alpha, kappa, _] = region5_thermal_coefficients(p, t).unwrap();
        let rhs = 1000.0 * t * st.v * alpha * alpha / kappa;
        assert!((st.cp - st.cv - rhs).abs() < 1e-9 * (st.cp - st.cv).abs());
        count += 1;
    }
    assert_eq!(count, 3);
}

#[test]
fn dilute_steam() {
    // Given dilute hot steam, when evaluated, then expansion and compressibility approach ideal gas.
    for t in [1073.15, 1500.0, 2000.0, 2273.15] {
        let [alpha, kappa, _] = region5_thermal_coefficients(0.001_f64, t).unwrap();
        assert!((t * alpha - 1.0).abs() < 1e-3);
        assert!((0.001 * kappa - 1.0).abs() < 1e-3);
    }
}

#[test]
fn nonfinite_result() {
    // Given a positive subnormal pressure, when derivatives overflow, then no value is returned.
    assert!(matches!(
        region5_thermal_coefficients(f64::from_bits(1), 1500.0),
        Err(Error::NoValue { .. })
    ));
}
