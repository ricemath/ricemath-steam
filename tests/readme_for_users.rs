//! The README is the crates.io page: it is for users of the crate.

const README: &str = include_str!("../README.md");

fn line_of(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn starts_with_the_name_and_a_description() {
    // Given the README, when read, then the crate name comes first and a description follows.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-steam"));
    assert_eq!(lines.next(), Some(""));
    let paragraph: Vec<_> = lines.take_while(|line| !line.is_empty()).collect();
    assert!(
        paragraph
            .join(" ")
            .contains("properties of water and steam")
    );
}

#[test]
fn install_example_and_citations_are_in_order() {
    // Given the README, when read, then install comes before the example and citations come after.
    let install = line_of("## Install").unwrap();
    let example = line_of("## Example").unwrap();
    let citations = line_of("## Citations and licence").unwrap();
    assert!(install < example && example < citations);
    let command = line_of("cargo add ricemath-steam").unwrap();
    assert!(install < command && command < example);
    if let Some(languages) = line_of("## Other languages") {
        assert!(languages > example);
    }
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
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README has {banned:?}");
    }
}

#[test]
fn each_language_has_a_header_a_status_and_its_document() {
    // Given the language list, when read, then each header has a status and a document link.
    let (_, tail) = README.split_once("\n## Other languages\n").unwrap();
    let (languages, _) = tail.split_once("\n## ").unwrap();
    let expected = [
        ("Python", "docs/python.md"),
        ("C", "docs/c-api.md"),
        ("WebAssembly and JavaScript", "docs/wasm.md"),
        ("Go", "docs/go.md"),
        ("Perl", "docs/perl.md"),
        ("Excel (Office add-in)", "docs/excel.md"),
        ("Excel (XLL add-in)", "docs/excel-xll.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
    ];
    let sections: Vec<_> = languages.split("\n### ").skip(1).collect();
    assert_eq!(sections.len(), expected.len());
    for (section, (name, document)) in sections.iter().zip(expected) {
        assert_eq!(section.lines().next(), Some(name));
        assert!(
            section.contains("Status: complete, not yet published.")
                || section.contains("Status: partial."),
            "{name}: status"
        );
        let link = format!("See [{document}]({document}).");
        assert!(section.contains(&link), "{name}: link");
    }
}
