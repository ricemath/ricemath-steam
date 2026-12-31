//! Each source PDF is outside git; the register keeps its link and SHA-256.

use std::fs;

const FILES: [&str; 5] = [
    "iapws-if97-rev.pdf",
    "iapws-r11-24-ionization-constant-release.pdf",
    "iapws-r8-97-dielectric.pdf",
    "iapws-r9-97-refractive.pdf",
    "iapws-thcond.pdf",
];

fn is_sha(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[test]
fn register_holds_link_and_sha256_of_each_pdf() {
    let text = fs::read_to_string("PROVENANCE.d/_frame.md").expect("register");
    for f in FILES {
        let path = format!("docs/sources/{f}");
        let line = text
            .lines()
            .find(|l| {
                l.contains(&path)
                    && l.contains("https://")
                    && l.split(['|', '`', ' ', ';']).any(is_sha)
            })
            .unwrap_or_else(|| panic!("no register line with link and sha for {path}"));
        assert!(line.contains("https://"), "{path}");
    }
}

#[test]
fn pdfs_are_not_tracked_in_gitignore_terms() {
    let ignore = fs::read_to_string(".gitignore").expect("gitignore");
    assert!(ignore.lines().any(|l| l == "/docs/sources/*.pdf"));
}
