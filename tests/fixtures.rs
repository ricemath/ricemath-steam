//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! value rows have a bound and the error rows have none, and the hard cases of `PLAN.md` have
//! rows.

mod common;

use common::{Row, rows};
use ricemath_steam::Float;
use ricemath_steam::region4::saturation_pressure;

const PLAN: [&str; 15] = [
    "b23_pressure",
    "b23_temperature",
    "region1",
    "region2",
    "region3",
    "region5",
    "region_of",
    "saturated_liquid",
    "saturated_vapor",
    "saturation_pressure",
    "saturation_temperature",
    "state_pt",
    "surface_tension",
    "thermal_conductivity_background",
    "viscosity",
];

fn names<T: Float>() -> Vec<String> {
    let mut v: Vec<String> = rows::<T>()
        .into_iter()
        .map(|r| r.key.split('.').next().unwrap_or("").to_string())
        .collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

fn check_bounds(all: &[Row]) {
    for r in all {
        if r.error.is_none() {
            assert!(r.k >= 16.0, "{r:?}");
            assert!(r.scale >= r.o.abs(), "{r:?}");
        } else {
            assert!(r.o.is_nan() && r.k.is_nan() && r.t.is_none(), "{r:?}");
            let e = r.error.as_deref().unwrap_or("");
            assert!(
                e == "NoValue" || e.starts_with("InvalidInput:") || e.starts_with("OutOfRange:"),
                "{r:?}"
            );
        }
    }
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    check_bounds(&rows::<f64>());
    check_bounds(&rows::<f32>());
}

fn has(all: &[Row], key: &str, test: impl Fn(&[f64]) -> bool) -> bool {
    all.iter()
        .any(|r| r.key == key && r.error.is_none() && test(&r.args))
}

/// The hard cases of `PLAN.md` have value rows: region 2 at 100 `MPa` above 863.15 K (terms
/// from 1e-52 to 1e48), region 3 within 1 K of the critical temperature at the critical
/// density, the saturation line and the surface tension at the critical temperature, region
/// 1 at its corners, region 2 and 5 at 1e-6 `MPa`, and the dilute gas of the transport
/// properties.
#[test]
fn the_hard_cases_have_rows() {
    for all in [&rows::<f64>(), &rows::<f32>()] {
        assert!(has(all, "region2.v", |a| a[0] >= 100.0 && a[1] >= 1000.0));
        assert!(has(all, "region3.cp", |a| (a[0] - 322.0).abs() < 1.0
            && (a[1] - 647.096).abs() < 1.0));
        assert!(has(all, "saturation_pressure", |a| a[0] >= 647.09));
        assert!(has(all, "surface_tension", |a| a[0] >= 647.09));
        assert!(has(all, "region1.h", |a| a[0] >= 100.0 && a[1] >= 623.0));
        assert!(has(all, "region1.u", |a| a[1] <= 273.16));
        assert!(has(all, "region2.s", |a| a[0] <= 1e-6));
        assert!(has(all, "region5.s", |a| a[0] <= 1e-6));
        assert!(has(all, "viscosity", |a| a[0] <= 0.0));
        assert!(has(all, "thermal_conductivity_background", |a| a[0] <= 0.0));
        assert!(has(all, "region_of", |a| a[1] > 1073.15));
    }
}

/// The rows of the seed function `saturation_pressure` replay (this also keeps every helper
/// of `tests/common/` in use in this test file).
#[test]
fn the_saturation_rows_replay() {
    let r = common::replay::<f64, _, _>("saturation_pressure", |a| saturation_pressure(a[0]));
    assert_eq!(r.counts().0, 24);
}
