//! Worked examples page: each example's printed result equals the output of the crate.

use ricemath_steam::{Error, saturation_temperature, state_pt, surface_tension, viscosity};
use std::path::PathBuf;

/// Printed lines of each example, computed by the crate with the same calls as the page.
fn outputs() -> Result<Vec<Vec<String>>, Error> {
    let t = saturation_temperature(0.101_325_f64)?; // MPa
    let steam = state_pt(1.0_f64, 500.0)?; // MPa, K
    let mu = viscosity(1000.0_f64, 300.0)?; // kg/m³, K
    let sigma = surface_tension(300.0_f64)?; // K
    Ok(vec![
        vec![format!("t = {:.3} K", t)],
        vec![
            format!("rho = {:.4} kg/m³", steam.rho),
            format!("h = {:.3} kJ/kg", steam.h),
        ],
        vec![format!("mu = {:.7} Pa s", mu)],
        vec![format!("sigma = {:.6} N/m", sigma)],
    ])
}

/// One example of the page: its fenced blocks, by language.
struct Example {
    rust: Option<String>,
    python: Option<String>,
    result: Option<String>,
}

/// Read the fenced blocks of each `## ` example of the page.
fn examples(page: &str) -> Vec<Example> {
    let body = page.split_once("\n## ").map_or("", |(_, rest)| rest);
    let mut out = Vec::new();
    for part in body.split("\n## ") {
        let mut ex = Example {
            rust: None,
            python: None,
            result: None,
        };
        let mut lang: Option<String> = None;
        let mut text = String::new();
        for line in part.lines() {
            match (&lang, line.strip_prefix("```")) {
                (None, Some(tag)) => {
                    lang = Some(tag.trim().to_string());
                    text.clear();
                }
                (Some(name), Some(_)) if line == "```" => {
                    let slot = match name.as_str() {
                        "rust" => &mut ex.rust,
                        "python" => &mut ex.python,
                        _ => &mut ex.result,
                    };
                    if slot.is_none() {
                        *slot = Some(text.clone());
                    }
                    lang = None;
                }
                (Some(_), _) => {
                    text.push_str(line);
                    text.push('\n');
                }
                (None, _) => {}
            }
        }
        out.push(ex);
    }
    out
}

/// Check the page against the crate output: 3 to 6 examples, each with a Rust and a Python block
/// and a printed result that equals the crate output.
fn check_page(page: &str, expected: &[Vec<String>]) -> Result<(), String> {
    let found = examples(page);
    if found.len() != expected.len() || !(3..=6).contains(&found.len()) {
        return Err(format!(
            "expected {} examples, found {}",
            expected.len(),
            found.len()
        ));
    }
    let mut faults = Vec::new();
    for (i, (ex, want)) in found.iter().zip(expected).enumerate() {
        let n = i + 1;
        if ex.rust.is_none() || ex.python.is_none() {
            faults.push(format!("example {n}: a Rust or Python block is missing"));
        }
        let got = ex.result.clone().unwrap_or_default();
        let want_text = want.iter().fold(String::new(), |acc, l| acc + l + "\n");
        if got != want_text {
            faults.push(format!(
                "example {n}: printed result is {got:?}, crate gives {want_text:?}"
            ));
        }
    }
    if faults.is_empty() {
        Ok(())
    } else {
        Err(faults.join("\n"))
    }
}

fn page_path() -> Option<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if root.join("docs/pages").is_dir() {
        Some(root.join("docs/pages/examples.md"))
    } else {
        println!("docs/pages is not in this copy: the examples page check is skipped");
        None
    }
}

#[test]
fn examples_page_results_match_the_crate() {
    // Given the page, when its printed results are read, then each equals the crate output.
    let Some(path) = page_path() else { return };
    let page = std::fs::read_to_string(&path).expect("docs/pages/examples.md is readable");
    let expected = outputs().expect("the example calls succeed");
    if let Err(fault) = check_page(&page, &expected) {
        panic!("{fault}");
    }
}

#[test]
fn examples_page_wrong_number_fails() {
    // Given a wrong number in the first result, when the page is checked, then the check fails.
    let Some(path) = page_path() else { return };
    let page = std::fs::read_to_string(&path).expect("docs/pages/examples.md is readable");
    let expected = outputs().expect("the example calls succeed");
    // The first printed result follows the first "```text" fence.
    let at = page
        .find("```text\n")
        .expect("the page has a printed result")
        + "```text\n".len();
    let wrong = format!("{}{}", &page[..at], page[at..].replacen("t = ", "t = 9", 1));
    assert_ne!(wrong, page);
    assert!(check_page(&wrong, &expected).is_err());
}
