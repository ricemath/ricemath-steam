//! Bulk call in R, MATLAB and Fortran (row STEAM-BULK-2-ARRAY-CALLS-IN-THE-OTHER-LANGUAGES-1).
//!
//! The R and MATLAB tests run in the gate steps of those languages; this file runs the Fortran
//! test and the document check, and checks that each language test names its scenario.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap()
}

fn tool_exists(name: &str) -> bool {
    let present = Command::new(name).arg("--version").output().is_ok();
    assert!(
        present || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "MISSING TOOL: {name}"
    );
    present
}

#[test]
fn fortran_scenarios_pass() {
    // Given the Fortran bulk test, when it runs against the C library, then every scenario passes
    // (bad first and last row, one call for 1000 rows, constant input, edge lengths).
    if !tool_exists("gfortran") {
        println!("SKIPPED: Fortran (gfortran is not on this machine)");
        return;
    }
    let out = Command::new("bash")
        .arg(root().join("tools/fortran_check.sh"))
        .arg("fortran/test/bulk.f90")
        .current_dir(root())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && text.contains("bulk ok"), "{text}");
}

#[test]
fn language_tests_name_each_scenario() {
    // Given the R, MATLAB and Fortran bulk tests, when read, then each has the scenarios of the row.
    let r = read("r/tests/testthat/test-bulk.R");
    for name in [
        "good rows agree with the plain call",
        "a failed row in R gives NA and a status code",
        "one library call for 1000 rows",
        "a constant input applies to each row",
        "edge lengths follow the C rule",
    ] {
        assert!(r.contains(name), "R test lacks: {name}");
    }
    let m = read("matlab/tests/test_bulk.m");
    for name in [
        "bad row first and last",
        "called once",
        "one constant",
        "empty column",
        "different lengths",
    ] {
        assert!(m.contains(name), "MATLAB test lacks: {name}");
    }
    let f = read("fortran/test/bulk.f90");
    for name in [
        "check_good_and_bad_rows",
        "check_one_call_for_1000_rows",
        "check_constant_input",
        "check_edge_lengths",
    ] {
        assert!(f.contains(name), "Fortran test lacks: {name}");
    }
}

#[test]
fn documents_show_each_language() {
    // Given the updated documents, when the document check runs, then it finds no fault and the
    // facts list the three languages.
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_bulk_docs.py"))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    let facts = read("docs/bulk-facts.json");
    for lang in ["\"r\"", "\"matlab\"", "\"fortran\""] {
        assert!(facts.contains(lang), "facts lack {lang}");
    }
    assert!(read("docs/guide/bulk-data.md").contains("## Fortran\n"));
}
