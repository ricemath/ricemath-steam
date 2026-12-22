//! Tests for the thermal conductivity with the critical enhancement (IAPWS R15-11).
//!
//! Route O: `tests/data/conductivity_critical.tsv` (made by `tools/oracle/gen_conductivity_critical.py`).
//! Route T: the program-verification tables 7, 8 and 9 of the release (W/(m K), 9 digits).
//! Route P: far from the critical point the new and the background value differ by lambda2 only.

use ricemath_steam::{
    Error, state_pt, thermal_conductivity, thermal_conductivity_background,
    thermal_conductivity_rho_t,
};

const DATA: &str = include_str!("data/conductivity_critical.tsv");

fn close(actual: f64, expected: f64, rel: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= rel * expected.abs(),
        "{what}: {actual} against {expected}"
    );
}

/// Given the generator rows, when each function runs, then it agrees within the row bound.
#[test]
fn rows_of_the_independent_generator() {
    let mut n = 0;
    for line in DATA
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let (a1, a2): (f64, f64) = (f[1].parse().unwrap(), f[2].parse().unwrap());
        let result = if f[0] == "thermal_conductivity" {
            thermal_conductivity(a1, a2)
        } else {
            thermal_conductivity_rho_t(a1, a2)
        };
        if f[3] == "-" {
            close(
                result.unwrap(),
                f[4].parse().unwrap(),
                f[5].parse().unwrap(),
                line,
            );
            n += 1;
        } else {
            let (kind, name) = f[3].split_once(':').unwrap();
            match (result.unwrap_err(), kind) {
                (Error::InvalidInput { name: got, .. }, "InvalidInput")
                | (Error::OutOfRange { name: got, .. }, "OutOfRange") => assert_eq!(got, name),
                (e, _) => panic!("{line}: {e:?}"),
            }
        }
    }
    assert!(n >= 18);
}

/// Given the points of tables 7 and 8 of the release, when the function runs, then lambda matches.
#[test]
fn release_tables_7_and_8() {
    // (p MPa, T K, lambda in mW/(m K)), as printed in the tables.
    for (p, t, mw) in [
        (20.0, 620.0, 481.485_195),
        (50.0, 620.0, 545.038_940),
        (0.3, 650.0, 52.231_102_4),
        (50.0, 800.0, 177.709_914),
    ] {
        close(
            thermal_conductivity(p, t).unwrap(),
            mw * 1e-3,
            2e-8,
            "table",
        );
    }
}

/// Given the two points of table 9, when the function runs, then lambda matches.
#[test]
fn release_table_9() {
    close(
        thermal_conductivity_rho_t(222.0, 647.35).unwrap(),
        0.366_879_411,
        2e-8,
        "222",
    );
    close(
        thermal_conductivity_rho_t(322.0, 647.35).unwrap(),
        1.241_824_15,
        2e-8,
        "322",
    );
}

/// Given a state far from the critical point, when both functions run, then they differ by
/// lambda2 only: at least 0 and under 1 % of the background value.
#[test]
fn far_from_critical_point_matches_background() {
    for (p, t) in [(0.1, 300.0), (20.0, 400.0), (1.0, 500.0), (10.0, 900.0)] {
        let s = state_pt(p, t).unwrap();
        let bg = thermal_conductivity_background(s.rho, s.t).unwrap();
        let full = thermal_conductivity(p, t).unwrap();
        assert!(full >= bg && full - bg < 0.01 * bg, "{p} {t}: {full} {bg}");
    }
}

/// Given a state near the critical point, then the enhancement is large (over 50 %).
#[test]
fn near_critical_point_is_enhanced() {
    let bg = thermal_conductivity_background(322.0, 647.35).unwrap();
    assert!(thermal_conductivity_rho_t(322.0, 647.35).unwrap() > 1.5 * bg);
}

/// Given an f32 argument, when the function runs, then the result is the f64 value rounded.
#[test]
fn f32_type() {
    let a = thermal_conductivity(20.0_f32, 620.0_f32).unwrap();
    let b = thermal_conductivity(20.0_f64, 620.0_f64).unwrap();
    close(f64::from(a), b, 1e-6, "f32");
}

/// Given an invalid argument, then the error names it (one case for each limited argument).
#[test]
fn invalid_arguments() {
    assert!(matches!(
        thermal_conductivity(f64::NAN, 300.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        thermal_conductivity(1.0, -5.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        thermal_conductivity(1.0, 1200.0),
        Err(Error::OutOfRange { name: "t", .. })
    ));
    assert!(matches!(
        thermal_conductivity(500.0, 300.0),
        Err(Error::OutOfRange { name: "p", .. })
    ));
    assert!(matches!(
        thermal_conductivity_rho_t(f64::INFINITY, 650.0),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(thermal_conductivity_rho_t(300.0, 300.0).is_err());
}

/// Given f32 region 3 temperature bounds, when evaluated, then rounded bounds are accepted.
#[test]
fn f32_density_temperature_bounds() {
    for t in [623.15_f32, 863.15_f32] {
        assert!(thermal_conductivity_rho_t(500.0_f32, t).is_ok(), "{t}");
    }
}
