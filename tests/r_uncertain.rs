//! Static checks of the R uncertain layer: the C glue covers each propagate export that the R
//! functions can call, the header copy matches capi, and the package declares no Imports.
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn r_header_copy_matches_capi() {
    // Given the capi uncertainty header, when R builds, then it uses an identical copy.
    assert_eq!(
        read("capi/include/ricemath_steam_uncertain.h"),
        read("r/src/ricemath_steam_uncertain.h")
    );
}

#[test]
fn r_glue_covers_every_scalar_function_and_adds_no_imports() {
    // Given the R wrappers, when the glue table is read, then each wrapper except region_of has a row.
    let steam = read("r/R/steam.R");
    let glue = read("r/src/steam.c");
    let mut seen = 0;
    for line in steam.lines() {
        let Some((name, rest)) = line.split_once(" <- function(") else {
            continue;
        };
        if name.ends_with("_f32") || !rest.contains("call_steam(") || name == "region_of" {
            continue;
        }
        assert!(
            glue.contains(&format!("PROP({name},")),
            "no propagate row for {name}"
        );
        seen += 1;
    }
    assert!(seen >= 30, "only {seen} functions found");
    let description = read("r/DESCRIPTION");
    assert!(!description.contains("Imports:"));
    assert!(read("r/NAMESPACE").contains("S3method(print, ricemathsteam_uncertain)"));
}

#[test]
fn r_uncertain_tests_are_offline_and_name_the_diagnostic_class() {
    // Given the R tests, when read, then they use no network and check the near_limit class.
    let tests = read("r/tests/testthat/test-uncertain.R");
    assert!(tests.contains("near_limit"));
    assert!(!tests.contains("http"));
    assert!(read("r/R/uncertain.R").contains("\"near_limit\""));
}
