//! Bulk statistics in Go and Java (row STEAM-BULK-5-STATISTICS-IN-A-CALL-OTHER-LANGUAGES-3).
//! The language tests (`go/cgo/bulk_stats_test.go`, `java/src/test/java/com/ricemath/steam/BulkStatsTest.java`)
//! run in the gate steps of those languages. This file checks that they exist and name each
//! scenario, that the statistics come from the library, the missing lists and the documents.

use std::fs;
use std::path::PathBuf;

/// The crates.io package holds no `go/` folder: these checks are for the repository only.
fn in_repository() -> bool {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("go")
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
fn language_tests_exist_and_gate_runs_them() {
    if !in_repository() {
        return;
    }
    // Given the Go and Java tests, when they are read, then each has the scenarios of BULK-4.
    let go = read("go/cgo/bulk_stats_test.go");
    let java = read("java/src/test/java/com/ricemath/steam/BulkStatsTest.java");
    for key in [
        "AgreeWithPlainResults",
        "StatsMerge",
        "NoValues",
        "AllFailed",
        "UnchangedAndStatsWithNoOptionsSameBits",
        "var _ func(string, ...[]float64) (BulkResult, error) = Bulk",
    ] {
        assert!(go.contains(key), "Go test: {key}");
    }
    for key in [
        "agreeWithPlainResults",
        "merge",
        "withValues(false)",
        "allFailedAndBadOptions",
        "same bits",
        "one call into the C library",
    ] {
        assert!(java.contains(key), "Java test: {key}");
    }
    assert!(read("tools/gate.sh").contains("BulkStatsTest"));
}

#[test]
fn statistics_are_made_by_the_library_not_the_slow_language() {
    if !in_repository() {
        return;
    }
    // Given the source of Go and Java, when it is searched, then it calls the library and holds
    // no mean, deviation or sum loop.
    let go = read("go/cgo/bulk_stats.go");
    let java = read("java/src/main/java/com/ricemath/steam/BulkStatistics.java")
        + &read("java/src/main/java/com/ricemath/steam/Bulk.java");
    for bad in ["math.Sqrt", "math.Min", "math.Max", "math.Pow", "+= "] {
        assert!(!go.contains(bad), "Go calculates {bad}");
    }
    for bad in [
        "Math.sqrt",
        "Math.min",
        "Math.max",
        "Math.pow",
        ".sum()",
        "+= ",
    ] {
        let n = java.matches(bad).count();
        // `Math.max` only sizes the memory of a call; `+=` is not used for values.
        assert!(
            n == 0 || bad == "Math.max",
            "Java calculates {bad} ({n} times)"
        );
    }
    assert!(go.contains("rm_steam_call_batch_stats(") && go.contains("rm_steam_stats_merge("));
    assert!(java.contains("rm_steam_call_batch_stats") && java.contains("rm_steam_stats_merge"));
}

#[test]
fn present_functions_keep_their_signature() {
    if !in_repository() {
        return;
    }
    // Given Go and Java, when the plain bulk function is read, then its signature is as before.
    assert!(
        read("go/cgo/bulk.go")
            .contains("func Bulk(name string, columns ...[]float64) (BulkResult, error) {")
    );
    assert!(
        read("java/src/main/java/com/ricemath/steam/Steam.java")
            .contains("public static BulkResult bulk(String name, double[]... columns) {")
    );
}

#[test]
fn language_pages_record_statistics_availability() {
    if !in_repository() {
        return;
    }
    // Given the language pages, when read, then unavailable statistics are listed as missing
    // and Perl documents its native statistics and merge calls.
    for page in [
        "docs/ada.md",
        "docs/cobol.md",
        "docs/excel.md",
        "docs/excel-xll.md",
    ] {
        let text = read(page);
        let line = text
            .lines()
            .find(|l| l.starts_with("Not in this language:") && l.contains("call_batch"))
            .unwrap_or_else(|| panic!("{page}: no missing list"));
        assert!(
            line.contains("call_batch_stats") && line.contains("merge_statistics"),
            "{page}"
        );
    }

    let perl = read("docs/perl.md");
    for name in ["call_batch_stats", "stats_merge", "summary_merge"] {
        assert!(
            perl.contains(&format!("### `{name}`")),
            "Perl section: {name}"
        );
        assert!(
            !perl.lines().any(|line| {
                line.strip_prefix("Not in this language: ")
                    .is_some_and(|names| names.split(", ").any(|item| item == name))
            }),
            "Perl lists implemented {name} as missing"
        );
    }
}

#[test]
fn documents_name_the_statistics_of_go_and_java() {
    if !in_repository() {
        return;
    }
    // Given the guide, the facts, the function page, README.md, the user pages and CHANGELOG.md,
    // then each names the Go and Java functions.
    for (rel, keys) in [
        (
            "docs/guide/bulk-data.md",
            vec!["steamcgo.BulkStats", "Steam.bulkStats", "StatsMerge"],
        ),
        ("docs/bulk-facts.json", vec!["BulkStats", "bulkStats"]),
        (
            "docs/pages/functions.md",
            vec!["steamcgo.BulkStats", "Steam.bulkStats"],
        ),
        ("README.md", vec!["steamcgo.BulkStats", "Steam.bulkStats"]),
        ("docs/go.md", vec!["BulkStats", "StatsMerge"]),
        ("java/README.md", vec!["bulkStats", "merge"]),
        (
            "CHANGELOG.md",
            vec!["steamcgo.BulkStats", "Steam.bulkStats"],
        ),
    ] {
        let page = read(rel);
        for key in keys {
            assert!(page.contains(key), "{rel}: {key}");
        }
    }
}
