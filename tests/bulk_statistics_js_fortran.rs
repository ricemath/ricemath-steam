//! Bulk statistics in JavaScript (wasm) and Fortran (row STEAM-BULK-5-STATISTICS-IN-A-CALL-OTHER-
//! LANGUAGES-2). The language tests (`wasm/tests/bulk_stats.mjs`, `fortran/test/bulk_stats.f90`)
//! run in the gate steps of those languages. This file checks that they exist and name each
//! scenario, that the statistics come from the library, and the documents.

use std::fs;
use std::path::PathBuf;

/// The crates.io package holds no `wasm/` folder: these checks are for the repository only.
fn in_repository() -> bool {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("wasm")
        .is_dir()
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
    // Given the two language tests, when they are read, then each has the scenarios of BULK-4.
    let js = read("wasm/tests/bulk_stats.mjs");
    let f = read("fortran/test/bulk_stats.f90");
    for key in [
        "second pass",
        "merge",
        "values: false",
        "unknown key throws",
        "all-failed",
        "same bits as the plain call",
        "named fields",
    ] {
        assert!(js.contains(key), "wasm test: {key}");
    }
    for key in [
        "second pass",
        "steam_stats_merge",
        "values=.false.",
        "all-failed",
        "same bits",
        "named",
        "one library call",
    ] {
        assert!(f.contains(key), "Fortran test: {key}");
    }
    let gate = read("tools/gate.sh") + &read("tools/fortran_check.sh");
    assert!(gate.contains("bulk_stats.mjs"), "gate runs the wasm test");
    assert!(
        gate.contains("bulk_stats.f90"),
        "gate runs the Fortran test"
    );
}

#[test]
fn statistics_are_made_by_the_library_not_the_slow_language() {
    if !in_repository() {
        return;
    }
    // Given the source of both languages, when it is searched, then it calls the library and
    // holds no mean, deviation or sum loop.
    let js = read("wasm/js/steam.js");
    let body = &js[js.find("const BULK_OPTIONS").unwrap()..js.find("const statsMerge").unwrap()];
    for bad in [
        "Math.sqrt",
        "Math.min",
        "Math.max",
        ".reduce(",
        "/ n",
        "** 2",
    ] {
        // `reduce` is used once, for the number of rows, in the plain part of `bulk`.
        let n = body.matches(bad).count();
        assert!(
            n <= usize::from(bad == ".reduce("),
            "JavaScript calculates {bad}"
        );
    }
    assert!(body.contains("rm_steam_wasm_bulk_call_stats"));
    assert!(body.contains("rm_steam_wasm_stats_merge"));
    let rs = read("wasm/src/stats.rs");
    assert!(
        rs.contains("rm_steam_call_batch_stats")
            || read("wasm/src/lib.rs").contains("rm_steam_call_batch_stats(")
    );
    assert!(rs.contains("rm_steam_stats_merge("));
    let f = read("fortran/src/ricemath_steam.f90");
    let at = f.find("function stats_call").unwrap();
    let body = &f[at..];
    for bad in ["sum(", "sqrt(", "minval(", "count(", "/ real("] {
        assert!(!body.contains(bad), "Fortran calculates {bad}");
    }
    assert!(body.contains("c_call_batch_stats("));
    assert!(body.contains("c_stats_merge("));
}

#[test]
fn user_pages_and_changelog_name_the_option_and_the_merge() {
    if !in_repository() {
        return;
    }
    // Given the user page of each language and CHANGELOG.md, then each names the statistics
    // option and the merge function.
    for (rel, option, merge) in [
        ("docs/wasm.md", "summary: true", "statsMerge"),
        ("fortran/README.md", "summary=.true.", "steam_stats_merge"),
        (
            "docs/guide/bulk-data.md",
            "{summary: true",
            "steam_stats_merge(",
        ),
    ] {
        let page = read(rel);
        assert!(page.contains(option), "{rel}: {option}");
        assert!(page.contains(merge), "{rel}: {merge}");
    }
    let log = read("CHANGELOG.md");
    for key in ["statsMerge", "steam_stats_merge", "summary", "wasm"] {
        assert!(log.contains(key), "CHANGELOG.md: {key}");
    }
}
