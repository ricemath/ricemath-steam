//! Each documented function is in `docs/validation-report.json` or in `NOT_IN_REPORT` with a reason.

use std::collections::BTreeSet;

/// Documented functions that the report has no entry for, each with the reason.
const NOT_IN_REPORT: [(&str, &str); 8] = [
    (
        "thermal_conductivity",
        "open fault: the f32 reference row (p 25, t 273.15) gives OutOfRange t; no f32 entry is possible",
    ),
    (
        "dielectric_constant",
        "no reference rows in a data file: the release table values are constants of tests/dielectric.rs",
    ),
    (
        "refractive_index",
        "no reference rows in a data file: the release table values are constants of tests/refractive.rs",
    ),
    (
        "b23_pressure_batch",
        "batch call; same bits as b23_pressure, checked by property",
    ),
    (
        "b23_temperature_batch",
        "batch call; same bits as b23_temperature, checked by property",
    ),
    (
        "saturation_pressure_batch",
        "batch call; same bits as saturation_pressure, checked by property",
    ),
    (
        "saturation_temperature_batch",
        "batch call; same bits as saturation_temperature, checked by property",
    ),
    (
        "batch_kernel",
        "helper that names the batch kernel; no reference rows",
    ),
];

fn report_functions() -> BTreeSet<String> {
    include_str!("../docs/validation-report.json")
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("{\"key\":\""))
        .filter_map(|l| l.split('"').next())
        .map(|k| k.split('.').next().unwrap_or(k).to_owned())
        .collect()
}

fn documented_functions() -> Vec<String> {
    include_str!("../docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .filter(|n| {
            !n.is_empty()
                && n.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        })
        .map(str::to_owned)
        .collect()
}

/// Given the documented functions, when compared, then each is in the report or in the list.
#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let report = report_functions();
    let listed: BTreeSet<&str> = NOT_IN_REPORT.iter().map(|(n, _)| *n).collect();
    let docs = documented_functions();
    assert!(docs.len() >= 20, "{docs:?}");
    for name in &docs {
        assert!(
            report.contains(name) || listed.contains(name.as_str()),
            "{name}"
        );
    }
}

/// Given the list, when compared with the report, then no name is in both and each has a reason.
#[test]
fn list_has_no_function_of_the_report() {
    let report = report_functions();
    let docs = documented_functions();
    for (name, reason) in NOT_IN_REPORT {
        assert!(
            !report.contains(name),
            "{name} is in the report and in the list"
        );
        assert!(!reason.is_empty(), "{name}: no reason");
        assert!(docs.iter().any(|d| d == name), "{name} has no section");
    }
}
