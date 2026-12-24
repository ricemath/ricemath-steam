//! The user pages of Python and R show the plain call first and put measured inputs in a later section.
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn pages_show_plain_call_before_measured_section() {
    // Given each page, when read, then the quick start has no uncertainty wording and a later section says plain calls do not change.
    for path in ["python/README.md", "r/README.md", "docs/python.md"] {
        let text = read(path);
        let at = text
            .find("## Measured inputs")
            .unwrap_or_else(|| panic!("{path}: no section"));
        let before = text[..at].to_lowercase();
        let quick = before.find("## quick start").map_or(0, |i| i);
        assert!(
            !before[quick..].contains("uncertain"),
            "{path}: wording before the section"
        );
        assert!(text[at..].contains("Plain calls do not change"), "{path}");
        assert!(
            text[at..].contains("g[i] * g[j] * u[i] * u[j] * r[i][j]"),
            "{path}"
        );
        assert!(
            text[at..].contains("near_limit") || text[at..].contains("NearLimit"),
            "{path}"
        );
    }
}
