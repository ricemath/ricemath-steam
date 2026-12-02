//! Thermal coefficient oracle replay and thermodynamic identities.
use ricemath_steam::{Error, Float, select::thermal_coefficients_pt, state_pt};

fn replay<T: Float>(text: &str) {
    let mut counts = (0, 0);
    // Given generated rows, when evaluated, then every component meets its own bound.
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let c: [&str; 13] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        assert_eq!(c[0], "thermal_coefficients_pt");
        let p = T::from_f64(c[1].parse().unwrap());
        let t = T::from_f64(c[2].parse().unwrap());
        let got = thermal_coefficients_pt(p, t);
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
            if i == 1 {
                assert!(y.to_f64() > 0.0);
            }
        }
        counts.0 += 1;
    }
    assert!(counts.0 >= 25);
    assert_eq!(counts.1, 9);
}

#[test]
fn oracle_f64() {
    replay::<f64>(include_str!("data/thermal_coefficients.tsv"));
}
#[test]
fn oracle_f32() {
    replay::<f32>(include_str!("data/thermal_coefficients_f32.tsv"));
}

#[test]
fn release_heat_capacity_identity() {
    let mut count = 0;
    // Given release verification states, when coefficients are evaluated, then cp-cv obeys the identity.
    for line in include_str!("fixtures/values.tsv").lines() {
        let Ok(c): Result<[&str; 11], _> = line.split('\t').collect::<Vec<_>>().try_into() else {
            continue;
        };
        if !["region1.h", "region2.h"].contains(&c[0]) || c[7] == "-" {
            continue;
        }
        let p: f64 = c[1].parse().unwrap();
        let t: f64 = c[2].parse().unwrap();
        let st = state_pt(p, t).unwrap();
        let [alpha, kappa, _] = thermal_coefficients_pt(p, t).unwrap();
        let rhs = 1000.0 * t * st.v * alpha * alpha / kappa;
        assert!((st.cp - st.cv - rhs).abs() < 1e-9);
        count += 1;
    }
    assert_eq!(count, 6);
}

#[test]
fn physical_properties() {
    // Given liquid water, when evaluated, then expansion changes sign near its density maximum.
    assert!(thermal_coefficients_pt(0.1_f64, 275.0).unwrap()[0] < 0.0);
    assert!(thermal_coefficients_pt(0.1_f64, 300.0).unwrap()[0] > 0.0);
    // Given dilute steam, when evaluated, then its expansion and pressure-scaled cooling approach ideal gas.
    let [alpha, kappa, mu] = thermal_coefficients_pt(0.001_f64, 1000.0).unwrap();
    assert!((1000.0 * alpha - 1.0).abs() < 1e-4);
    assert!((0.001 * kappa - 1.0).abs() < 1e-4);
    assert!((0.001 * mu / 1000.0).abs() < 1e-4);
}
