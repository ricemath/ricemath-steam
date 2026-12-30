//! The README is the crates.io page: it is for users of the crate.

const README: &str = include_str!("../README.md");

fn line_of(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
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
    let oldest = notes.find("### 0.1.0 (2026-12-08)").unwrap();
    assert!(newest < oldest);
    assert!(notes.contains("/blob/main/CHANGELOG.d/_frame.md"));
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
    assert!(sources.contains("/blob/main/PROVENANCE.d/_frame.md"));
    let provenance = joined("PROVENANCE.md");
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

#[test]
fn fits_the_narrow_column() {
    // Given the README, when its tables and Rust blocks are measured, then no table has four columns
    // and no code line is longer than 72 characters.
    let mut fence = None;
    for line in README.lines() {
        if let Some(language) = line.trim_start().strip_prefix("```") {
            fence = fence.map_or(Some(language), |_| None);
        } else if fence.is_some_and(|language| language.starts_with("rust")) {
            assert!(line.chars().count() <= 72, "long code line: {line}");
        } else if fence.is_none() && line.trim_start().starts_with('|') {
            assert!(line.matches('|').count() <= 4, "wide table: {line}");
        }
    }
}

#[test]
fn extra_functions_are_a_list_with_every_text() {
    // Given the former extra function table, when the README is read, then each row is a list item.
    for item in [
        "- `region3_pt`: returns `State`; inputs `p` (MPa), `t` (K). Module `region3`.",
        "- `saturated_liquid_region3`, `saturated_vapor_region3`: returns Saturated `State` above 623.15 K; inputs `t` (K). Module `region3`.",
        "- `saturation_pressure_slope`: returns dp/dT (MPa/K); inputs `t` (K). Module `region4`.",
        "- `saturation_temperature_slope`: returns dT/dp (K/MPa); inputs `p` (MPa). Module `region4`.",
        "- `vaporization_enthalpy`: returns kJ/kg; inputs `t` (K). Module `region4`.",
        "- `region5_thermal_coefficients`: returns expansion (1/K), compressibility (1/MPa), Joule–Thomson (K/MPa); inputs `p` (MPa), `t` (K). Module `region5`.",
        "- `region5_ph`, `region5_ps`: returns `State`; inputs `p` (MPa), `h` (kJ/kg) or `s` (kJ/(kg K)). Module `region5`.",
        "- `state_ph`, `state_ps`: returns `State`; inputs `p` (MPa), `h` (kJ/kg) or `s` (kJ/(kg K)). Module `select`.",
        "- `thermal_coefficients_pt`: returns expansion (1/K), compressibility (1/MPa), Joule–Thomson (K/MPa); inputs `p` (MPa), `t` (K). Module `select`.",
        "- `quality_ph`, `quality_ps`: returns vapor quality (unitless, 0 to 1); inputs `p` (MPa), `h` (kJ/kg) or `s` (kJ/(kg K)). Module `select`.",
        "- `wet_properties_px`: returns `v` (m³/kg), `u`, `h` (kJ/kg), `s` (kJ/(kg K)); inputs `p` (MPa), `x` (unitless). Module `select`.",
    ] {
        assert!(README.lines().any(|line| line == item), "missing {item}");
    }
}
