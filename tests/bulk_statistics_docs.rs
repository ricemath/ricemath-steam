//! The documents of the bulk statistics (row STEAM-BULK-4-STATISTICS-IN-A-CALL-RS-C-PYTHON-3).

use std::fs;
use std::path::PathBuf;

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
fn guide_has_the_three_plain_statements() {
    // Given the guide, when the documents test runs, then it holds the three plain statements.
    let guide = read("docs/guide/bulk-data.md");
    assert!(
        guide.contains("describe the results of the formula, not the uncertainty of the inputs")
    );
    assert!(guide.contains("A failed row is counted and left out"));
    assert!(guide.contains("a range between two bin edges"));
}

#[test]
fn facts_hold_the_statistics() {
    // Given docs/bulk-facts.json, when it is read, then it holds the statistics facts.
    let facts = read("docs/bulk-facts.json");
    for key in [
        "\"statistics\"",
        "call_batch_stats",
        "merge_statistics",
        "bin edges",
    ] {
        assert!(facts.contains(key), "{key}");
    }
}

#[test]
fn functions_page_and_rustdoc_cite_the_sources() {
    // Given the functions page and src/bulk.rs, then each new function has Sources and References.
    let page = read("docs/pages/functions.md");
    for name in ["call_batch_stats", "merge_statistics"] {
        let line = page
            .lines()
            .find(|l| l.starts_with(&format!("- `{name}`: **Sources:**")))
            .unwrap_or_else(|| panic!("no Sources line for {name}"));
        assert!(line.contains("LeVeque"), "{line}");
        assert!(line.contains("locator: missing; read: none"), "{line}");
    }
    assert!(read("src/bulk.rs").matches("# References").count() >= 3);
}

#[test]
fn spec_citations_are_not_invented() {
    // Given the spec, then each citation has a locator and read, and a missing locator goes with none.
    let spec = read("spec/bulk_statistics_bindings.yml");
    assert!(spec.contains("10.1080/00401706.1962.10490022"));
    assert!(spec.contains("10.1080/00031305.1983.10483115"));
    assert_eq!(
        spec.matches("locator: \"missing\"").count(),
        spec.matches("read: none").count()
    );
}

#[test]
fn user_pages_name_the_bulk_statistics() {
    // Given README, CHANGELOG and the Python and C pages, then each names the bulk statistics.
    for rel in [
        "README.md",
        "CHANGELOG.md",
        "python/README.md",
        "docs/python.md",
        "docs/c-api.md",
    ] {
        assert!(
            read(rel).contains("call_batch_stats") || read(rel).contains("tatistics"),
            "{rel}"
        );
    }
    assert!(read("tools/gate.sh").contains("check_bulk_docs.py --examples"));
}
