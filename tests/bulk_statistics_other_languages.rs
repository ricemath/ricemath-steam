//! Bulk statistics in R, MATLAB and C# (row STEAM-BULK-5-STATISTICS-IN-A-CALL-OTHER-LANGUAGES-1).
//!
//! The language tests (`r/tests/testthat/test-bulk-stats.R`, `matlab/tests/test_bulk_stats.m`,
//! `csharp/tests/Program.cs`) run in the gate steps of those languages. This file checks that they
//! exist and name each scenario, that the statistics come from the library, and the documents.

use std::fs;
use std::path::PathBuf;

/// The crates.io package holds no `r/` folder: these checks are for the repository only.
fn in_repository() -> bool {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("r").is_dir()
}

/// Text of a joined file: made at run time, because a fresh clone has only the parts.
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn read(rel: &str) -> String {
    if matches!(rel, "CHANGELOG.md" | "PROVENANCE.md") {
        return joined(rel);
    }
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn language_tests_name_each_scenario() {
    if !in_repository() {
        return;
    }
    // Given the three language tests, when they are read, then each has the scenarios of BULK-4.
    let r = read("r/tests/testthat/test-bulk-stats.R");
    let m = read("matlab/tests/test_bulk_stats.m");
    let c = read("csharp/tests/Program.cs");
    for key in [
        "merge",
        "values = FALSE",
        "named fields",
        "all-failed",
        "one call",
    ] {
        assert!(r.contains(key), "R test: {key}");
    }
    for key in [
        "stats_merge",
        "'Values', false",
        "documented names",
        "all-failed",
        "called once",
    ] {
        assert!(m.contains(key), "MATLAB test: {key}");
    }
    for key in [
        "Merge(",
        "values: false",
        "bulk statistics: merge",
        "all rows failed",
        "one call into the C library",
    ] {
        assert!(c.contains(key), "C# test: {key}");
    }
}

#[test]
fn statistics_are_made_by_the_library_not_the_slow_language() {
    if !in_repository() {
        return;
    }
    // Given the source of R, MATLAB and C#, when it is searched, then it calls the library and
    // holds no mean, deviation or sum loop.
    let r = read("r/R/steam.R");
    let m = read("matlab/src/ricemath_steam_bulk.m")
        + &read("matlab/src/ricemath_steam_stats_object.m")
        + &read("matlab/src/ricemath_steam_stats_merge.m");
    let c = read("csharp/src/BulkStatistics.cs") + &read("csharp/src/Bulk.cs");
    for bad in ["mean(", "sd(", "var(", "sum(", "min(", "max("] {
        let body =
            &r[r.find("steam_bulk <- function").unwrap()..r.find("steam_bulk_calls").unwrap()];
        assert!(!body.contains(bad), "R calculates {bad}");
    }
    for bad in ["mean(", "std(", "var(", "sum(", "min(", "max(", "cumsum("] {
        assert!(!m.contains(bad), "MATLAB calculates {bad}");
    }
    for bad in [
        ".Average(",
        ".Sum(",
        "Math.Sqrt",
        "Enumerable.Min",
        "Enumerable.Max",
    ] {
        assert!(!c.contains(bad), "C# calculates {bad}");
    }
    assert!(read("r/src/steam.c").contains("rm_steam_call_batch_stats("));
    assert!(read("r/src/steam.c").contains("rm_steam_stats_merge("));
    assert!(read("matlab/src/mex_core.c").contains("rm_steam_call_batch_stats("));
    assert!(read("matlab/src/mex_core.c").contains("rm_steam_stats_merge("));
    assert!(c.contains("rm_steam_call_batch_stats") && c.contains("rm_steam_stats_merge"));
}

#[test]
fn user_pages_and_changelog_name_the_option_and_the_merge() {
    if !in_repository() {
        return;
    }
    // Given the user page of each language and CHANGELOG.md, then each names the statistics
    // option and the merge function.
    for (rel, option, merge) in [
        ("r/README.md", "summary = TRUE", "steam_stats_merge"),
        (
            "docs/matlab.md",
            "'Summary', true",
            "ricemath_steam_stats_merge",
        ),
        ("csharp/README.md", "summary: true", "Merge("),
        (
            "docs/guide/bulk-data.md",
            "summary: true",
            "steam_stats_merge",
        ),
    ] {
        let page = read(rel);
        assert!(page.contains(option), "{rel}: {option}");
        assert!(page.contains(merge), "{rel}: {merge}");
    }
    let log = read("CHANGELOG.md");
    for key in [
        "steam_stats_merge",
        "ricemath_steam_stats_merge",
        "Statistics.Merge",
    ] {
        assert!(log.contains(key), "CHANGELOG.md: {key}");
    }
}
