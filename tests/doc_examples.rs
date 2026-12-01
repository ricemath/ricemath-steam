//! README examples and documentation acceptance checks through the public crate API.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_steam::Error> {
    use ricemath_steam::{Error, Region, region_of, saturation_temperature, state_pt};
    let water = state_pt(3.0_f64, 300.0)?; // MPa, K
    let steam = state_pt(1.0_f64, 500.0)?;
    let boiling = saturation_temperature(1.0_f64)?; // K
    assert_eq!(region_of(water.p, water.t)?, Region::One);
    assert_eq!(region_of(steam.p, steam.t)?, Region::Two);
    assert!(water.h > water.u); // kJ/kg
    assert!(steam.rho < water.rho); // kg/m³
    assert!(boiling < steam.t);
    Ok::<(), Error>(())
}

#[test]
fn readme_sections_and_root_function_index() {
    // Given the root exports, when the README is read, then every function has a unit-bearing row.
    let readme = include_str!("../README.md");
    let headings = [
        "# ricemath-steam",
        "## What you can compute",
        "## Install and compute a water or steam state",
        "## Find a function and its units",
        "## Handle errors and choose a float type",
        "## Understand accuracy and validation",
        "## Citations and licence",
    ];
    let mut rest = readme;
    for heading in headings {
        let (_, tail) = rest.split_once(heading).unwrap();
        rest = tail;
    }
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let (export, _) = export.split_once(';').unwrap();
        let names = export.split_once("::{").map_or_else(
            || export.rsplit("::").next().unwrap(),
            |(_, names)| names.trim_end_matches('}'),
        );
        for name in names.split(',').map(str::trim) {
            if name.starts_with(char::is_lowercase) {
                let prefix = format!("| `{name}` |");
                let row = readme
                    .lines()
                    .find(|line| line.starts_with(&prefix))
                    .unwrap();
                assert_eq!(row.matches('|').count(), 5);
                assert!(row.contains("MPa") || row.contains('K'));
            }
        }
    }
    assert!(!readme.contains("## Other languages"));
}

#[test]
fn readme_rust_blocks_match_runnable_tests() {
    // Given a README Rust block, when extracted, then its body equals its named runnable test.
    let readme = include_str!("../README.md");
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    let block = blocks.first().unwrap().split_once("```").unwrap().0.trim();
    assert_eq!(block.lines().count(), 10);
    let source = include_str!("doc_examples.rs");
    let body = source.split_once("::Error> {\n").unwrap().1;
    let body = body.split_once("\n}").unwrap().0;
    let body = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    assert_eq!(block, body);
}

fn value<'a>(source: &'a str, key: &str) -> &'a str {
    source
        .lines()
        .find_map(|line| line.strip_prefix(key).and_then(|s| s.strip_prefix(" = ")))
        .unwrap()
}

fn strings<'a>(source: &'a str, key: &str) -> Vec<&'a str> {
    value(source, key)
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|s| s.trim().trim_matches('"'))
        .collect()
}

#[test]
fn package_and_repository_metadata_meet_search_limits() {
    // Given package and repository metadata, when inspected, then search fields meet their limits.
    let package = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    assert!(value(package, "description").trim_matches('"').len() <= 200);
    assert!(value(metadata, "description").trim_matches('"').len() <= 350);
    let keywords = strings(package, "keywords");
    assert!((1..=5).contains(&keywords.len()));
    for category in strings(package, "categories") {
        assert!(["science", "mathematics", "no-std"].contains(&category));
    }
    let topics = strings(metadata, "topics");
    assert!((1..=20).contains(&topics.len()));
    for word in keywords.iter().chain(&topics) {
        assert_ne!(*word, "");
        assert!(
            word.bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        );
    }
    let phrases = strings(metadata, "search_phrases");
    assert!((10..=20).contains(&phrases.len()));
    assert!(phrases.iter().all(|phrase| !phrase.is_empty()));
}

#[test]
fn guide_sections_and_rust_blocks_match_runnable_tests() {
    // Given the four landing pages, when read, then each has the required sections and tested code.
    let names = [
        "water-steam-state-from-pressure-temperature",
        "saturation-pressure-and-boiling-temperature",
        "water-state-from-density-temperature",
        "if97-region-and-b23-boundary",
    ];
    let source = include_str!("doc_examples.rs");
    for name in names {
        let path = format!("{}/docs/guide/{name}.md", env!("CARGO_MANIFEST_DIR"));
        let page = std::fs::read_to_string(path).unwrap();
        assert!(page.lines().count() <= 70);
        for heading in ["## Compute", "## Inputs", "## Handle errors", "## Accuracy", "## Pitfalls", "## Related"] {
            assert!(page.contains(heading), "{name}: {heading}");
        }
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1);
        let block = blocks.first().unwrap().split_once("```").unwrap().0.trim();
        let test = format!("fn {}_block_1()", name.replace('-', "_"));
        let body = source.split_once(&test).unwrap().1.split_once("{\n").unwrap().1;
        let body = body.split_once("\n}").unwrap().0;
        let body = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
        assert_eq!(block, body, "{name}");
    }
}
