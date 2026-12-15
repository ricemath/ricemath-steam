//! The README is the crates.io page: it is for users of the crate.

const README: &str = include_str!("../README.md");

fn line_of(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn starts_with_the_name_the_languages_and_a_description() {
    // Given the README, when its start is read, then the name, the Languages line and the description come before Install.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-steam"));
    assert_eq!(lines.next(), Some(""));
    assert!(lines.next().unwrap().starts_with("**Languages:** [Rust]("));
    assert_eq!(lines.next(), Some(""));
    let paragraph: Vec<_> = lines.take_while(|line| !line.is_empty()).collect();
    assert!(
        paragraph
            .join(" ")
            .contains("properties of water and steam")
    );
    let install = line_of("## Install").unwrap();
    assert!(
        README
            .lines()
            .take(install)
            .any(|line| line.starts_with("This library tells you"))
    );
}

#[test]
fn sections_are_in_the_order_of_the_page() {
    // Given the README, when read, then the sections come in the planned order.
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let lines: Vec<_> = headings.iter().map(|h| line_of(h).unwrap()).collect();
    assert!(lines.windows(2).all(|pair| pair[0] < pair[1]));
    let command = line_of("cargo add ricemath-steam").unwrap();
    assert!(lines[0] < command && command < lines[1]);
    assert!(line_of("## Other languages").is_none());
}

#[test]
fn has_release_notes_with_dates_and_the_footer() {
    // Given the README, when searched, then it has dated release notes, the footer and no progress table.
    let notes = README.split_once("\n## Release notes\n").unwrap().1;
    let notes = notes.split_once("\n## Help").unwrap().0;
    let newest = notes.find("### 0.1.2 (2026-12-14)").unwrap();
    let middle = notes.find("### 0.1.1 (2026-12-08)").unwrap();
    let oldest = notes.find("### 0.1.0 (2026-12-08)").unwrap();
    assert!(newest < middle && middle < oldest);
    assert!(notes.contains("/blob/main/CHANGELOG.md"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("MIT licence"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(!README.contains("Status:"));
    assert!(!README.contains("| Status |"));
}

#[test]
fn sources_do_not_claim_a_read_source() {
    // Given the sources section, when read, then it says that nobody read the releases and links the details.
    let sources = README.split_once("\n## Sources\n").unwrap().1;
    let sources = sources.split_once("\n## ").unwrap().0;
    assert!(sources.contains("Nobody read the release documents"));
    assert!(sources.contains("/blob/main/PROVENANCE.md"));
    let provenance = include_str!("../PROVENANCE.md");
    assert!(provenance.contains("| Read |"));
}

#[test]
fn has_no_text_about_work_on_the_repository() {
    // Given the README, when searched, then it has no text about progress or publish state.
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "not yet published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README has {banned:?}");
    }
}

#[test]
fn every_link_is_absolute_or_inside_the_page() {
    // Given the README, when its links are read, then each is an https link or a # link.
    for link in README.split("](").skip(1) {
        let target = link.split_once(')').unwrap().0;
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "relative link: {target}"
        );
    }
}
