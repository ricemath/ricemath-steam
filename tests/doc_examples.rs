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
    // Given the task pages, when read, then each has the required sections and tested code.
    let names = [
        "water-steam-state-from-pressure-temperature",
        "saturation-pressure-and-boiling-temperature",
        "water-state-from-density-temperature",
        "if97-region-and-b23-boundary",
        "water-viscosity-conductivity-surface-tension",
    ];
    let source = include_str!("doc_examples.rs");
    for name in names {
        let path = format!("{}/docs/guide/{name}.md", env!("CARGO_MANIFEST_DIR"));
        let page = std::fs::read_to_string(path).unwrap();
        assert!(page.lines().count() <= 70);
        for heading in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(heading), "{name}: {heading}");
        }
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1);
        let block = blocks.first().unwrap().split_once("```").unwrap().0.trim();
        let test = format!("fn {}_block_1()", name.replace('-', "_"));
        let body = source
            .split_once(&test)
            .unwrap()
            .1
            .split_once("{\n")
            .unwrap()
            .1;
        let body = body.split_once("\n}").unwrap().0;
        let body = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
        let block = block.lines().map(str::trim).collect::<Vec<_>>().join("\n");
        assert_eq!(block, body, "{name}");
    }
}

// Given valid inputs, when the guide example runs, then its public-API results satisfy its assertions.
#[test]
fn water_steam_state_from_pressure_temperature_block_1() -> Result<(), ricemath_steam::Error> {
    use ricemath_steam::{Error, Region, region_of, state_pt};
    use std::io::{self, Write};
    let water = state_pt(3.0_f64, 300.0)?; // MPa, K
    let steam = state_pt(1.0_f64, 500.0)?;
    assert_eq!(region_of(water.p, water.t)?, Region::One);
    assert_eq!(region_of(steam.p, steam.t)?, Region::Two);
    assert!(steam.h > water.h);
    writeln!(io::stdout(), "water h = {} kJ/kg", water.h).unwrap();
    writeln!(io::stdout(), "steam rho = {} kg/m³", steam.rho).unwrap();
    Ok::<(), Error>(())
}

// Given valid inputs, when the guide example runs, then its public-API results satisfy its assertions.
#[test]
fn saturation_pressure_and_boiling_temperature_block_1() -> Result<(), ricemath_steam::Error> {
    use ricemath_steam::{Error, saturated_liquid, saturated_vapor};
    use ricemath_steam::{saturation_pressure, saturation_temperature};
    use std::io::{self, Write};
    let boiling = saturation_temperature(1.0_f64)?; // pressure in MPa; result in K
    let pressure = saturation_pressure(boiling)?; // MPa
    let liquid = saturated_liquid(boiling)?;
    let vapor = saturated_vapor(boiling)?;
    assert!(vapor.h > liquid.h); // kJ/kg
    assert!((pressure - 1.0).abs() < 1e-9);
    writeln!(io::stdout(), "boiling T = {boiling} K; p = {pressure} MPa").unwrap();
    writeln!(
        io::stdout(),
        "liquid/vapor h = {}/{} kJ/kg",
        liquid.h,
        vapor.h
    )
    .unwrap();
    Ok::<(), Error>(())
}

// Given valid inputs, when the guide example runs, then its public-API results satisfy its assertions.
#[test]
fn water_state_from_density_temperature_block_1() -> Result<(), ricemath_steam::Error> {
    use ricemath_steam::{Error, Region, region_of, region3};
    use std::io::{self, Write};
    let water = region3(500.0_f64, 650.0)?; // kg/m³, K
    assert_eq!(region_of(water.p, water.t)?, Region::Three);
    assert!(water.cp > water.cv && water.cv > 0.0);
    writeln!(io::stdout(), "p = {} MPa; h = {} kJ/kg", water.p, water.h).unwrap();
    Ok::<(), Error>(())
}

// Given valid inputs, when the guide example runs, then its public-API results satisfy its assertions.
#[test]
fn if97_region_and_b23_boundary_block_1() -> Result<(), ricemath_steam::Error> {
    use ricemath_steam::{Error, Region, b23_pressure, b23_temperature, region_of};
    use std::io::{self, Write};
    let region = region_of(3.0_f64, 300.0)?; // MPa, K
    assert_eq!(region, Region::One);
    let boundary_p = b23_pressure(650.0_f64)?; // K -> MPa
    let boundary_t = b23_temperature(boundary_p)?; // MPa -> K
    assert!((boundary_t - 650.0).abs() < 1e-9);
    writeln!(
        io::stdout(),
        "region = {region:?}; B23 p = {boundary_p} MPa"
    )
    .unwrap();
    writeln!(io::stdout(), "B23 T = {boundary_t} K").unwrap();
    Ok::<(), Error>(())
}

#[test]
fn guide_input_limits_and_region3_errors() {
    // Given edge inputs, when the documented functions run, then limits and errors match the guides.
    use ricemath_steam::{Error, Region, region_of, region3, saturated_vapor};
    use ricemath_steam::{saturation_pressure, state_pt};
    assert!(saturated_vapor(623.15_f32).is_ok());
    assert!(saturation_pressure(647.096_f32).is_ok());
    assert!(matches!(
        saturated_vapor(647.096_f64),
        Err(Error::OutOfRange { name: "t", .. })
    ));
    assert!(matches!(
        region3(0.0_f64, 650.0),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert_eq!(region_of(25.0_f64, 650.0).unwrap(), Region::Three);
    assert!(matches!(
        state_pt(25.0_f64, 650.0),
        Err(Error::OutOfRange { name: "p", .. })
    ));
    assert!(matches!(
        region_of(100.0_f64, 1500.0),
        Err(Error::OutOfRange { name: "p", .. })
    ));
}

#[test]
fn readme_and_guide_links_resolve_and_index_covers_tasks() {
    // Given README tasks, when following local links, then every guide exists and the index covers it.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for link in text.split("](").skip(1) {
            let target = link.split_once(')').unwrap().0;
            let file = target.split('#').next().unwrap();
            assert!(!file.contains("://"), "external link: {target}");
            let resolved = page.parent().unwrap().join(file).canonicalize().unwrap();
            assert!(
                resolved.starts_with(root),
                "link outside repository: {target}"
            );
        }
        if page.file_name().unwrap() != "index.md" && page != root.join("README.md") {
            let name = page.file_name().unwrap().to_str().unwrap();
            assert!(index.contains(&format!("]({name})")), "index omits {name}");
        }
    }
    for link in readme.split("](docs/guide/").skip(1) {
        let name = link.split_once(')').unwrap().0;
        if name != "index.md" {
            assert!(
                index.contains(&format!("]({name})")),
                "README task omitted: {name}"
            );
        }
    }
}

// Given a water state, when transport and surface functions run, then each result is positive.
#[test]
fn water_viscosity_conductivity_surface_tension_block_1() -> Result<(), ricemath_steam::Error> {
    use ricemath_steam::{Error, state_pt, surface_tension};
    use ricemath_steam::{thermal_conductivity_background, viscosity};
    use std::io::{self, Write};
    let water = state_pt(3.0_f64, 300.0)?; // MPa, K
    let mu = viscosity(water.rho, water.t)?; // Pa s
    let lambda = thermal_conductivity_background(water.rho, water.t)?; // W/(m K)
    let sigma = surface_tension(water.t)?; // N/m, water against its vapor
    assert!(mu > 0.0 && lambda > 0.0 && sigma > 0.0);
    writeln!(io::stdout(), "mu = {mu} Pa s; lambda = {lambda} W/(m K)").unwrap();
    writeln!(io::stdout(), "sigma = {sigma} N/m").unwrap();
    Ok::<(), Error>(())
}

#[test]
fn transport_guide_limits_and_critical_surface_tension() {
    // Given the guide limits, when endpoints or invalid inputs are used, then the documented results hold.
    use ricemath_steam::{Error, surface_tension, thermal_conductivity_background, viscosity};
    for temperature in [273.15_f64, 1173.15] {
        assert!(viscosity(0.0, temperature).unwrap() > 0.0);
        assert!(thermal_conductivity_background(0.0, temperature).unwrap() > 0.0);
    }
    assert!(matches!(
        viscosity(-1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        thermal_conductivity_background(-1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        viscosity(0.0_f64, 1174.0),
        Err(Error::OutOfRange { name: "t", .. })
    ));
    assert!(matches!(
        thermal_conductivity_background(0.0_f64, 1174.0),
        Err(Error::OutOfRange { name: "t", .. })
    ));
    assert!(surface_tension(273.15_f64).unwrap() > 0.0);
    assert_eq!(surface_tension(647.096_f64).unwrap().to_bits(), 0);
    assert_eq!(surface_tension(647.096_f32).unwrap().to_bits(), 0);
    assert!(matches!(
        surface_tension(648.0_f64),
        Err(Error::OutOfRange { name: "t", .. })
    ));
}
