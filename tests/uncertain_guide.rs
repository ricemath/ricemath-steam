//! The guide page on numbers with an uncertainty: its examples run and print what the page shows.
use ricemath_steam::select::{state_pt, state_pt_u};
use ricemath_steam::uncertain::{Measured, UncertainError};

const GUIDE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
const README: &str = include_str!("../README.md");
const FUNCTIONS: &str = include_str!("../docs/pages/functions.md");
const INDEX: &str = include_str!("../docs/guide/index.md");

fn worked_example() -> Result<String, UncertainError> {
    let plain = state_pt(10.0_f64, 500.0)?; // MPa, K
    let measured = state_pt_u(Measured::new(10.0_f64, 0.1)?, Measured::new(500.0, 1.0)?)?;
    let mut out = String::new();
    out.push_str(&format!("plain rho = {:.6} kg/m³\n", plain.rho));
    if let Ok(rho) = measured.rho {
        out.push_str(&format!(
            "rho = {:.6} +/- {:.6} kg/m³\n",
            rho.value, rho.std_dev
        ));
    }
    Ok(out)
}

fn warning_example() -> Result<String, UncertainError> {
    let measured = state_pt_u(Measured::new(10.0_f64, 0.1)?, Measured::new(273.5, 1.0)?)?;
    let mut out = String::new();
    if let Ok(h) = measured.h {
        out.push_str(&format!("h = {:.6} +/- {:.6} kJ/kg\n", h.value, h.std_dev));
        if let Some(w) = h.warning {
            out.push_str(&format!("warning: {w}\n"));
        }
    }
    Ok(out)
}

fn exact_example() -> Result<String, UncertainError> {
    let plain = state_pt(10.0_f64, 500.0)?;
    let exact = state_pt_u(Measured::exact(10.0_f64), Measured::exact(500.0))?;
    let rho = exact.rho.map_err(UncertainError::Unavailable)?;
    Ok(format!(
        "same bits: {}\nstd_dev = {}\n",
        rho.value.to_bits() == plain.rho.to_bits(),
        rho.std_dev
    ))
}

fn error_example() -> String {
    match Measured::new(10.0_f64, -1.0) {
        Err(error) => format!("error: {error}\n"),
        Ok(_) => String::new(),
    }
}

/// The text block that follows the Rust block marked by `marker`.
fn shown(text: &str, marker: &str) -> String {
    let after = text
        .split_once(marker)
        .unwrap_or_else(|| panic!("no marker {marker}"))
        .1;
    let after = after.split_once("```text\n").unwrap().1;
    after.split_once("```").unwrap().0.to_string()
}

#[test]
fn guide_examples_print_what_the_page_shows() {
    // Given each Rust example on the guide page, when it runs, then its output equals the output on the page.
    assert_eq!(
        worked_example().unwrap(),
        shown(GUIDE, "<!-- example: worked -->")
    );
    assert_eq!(
        warning_example().unwrap(),
        shown(GUIDE, "<!-- example: warning -->")
    );
    assert_eq!(
        exact_example().unwrap(),
        shown(GUIDE, "<!-- example: exact -->")
    );
    assert_eq!(error_example(), shown(GUIDE, "<!-- example: error -->"));
}

#[test]
fn guide_code_blocks_match_the_tested_calls() {
    // Given the Rust blocks of the guide, when read, then each has the calls that the tested copy makes.
    assert!(GUIDE.contains("state_pt(10.0_f64, 500.0)?"));
    assert!(
        GUIDE.contains("state_pt_u(Measured::new(10.0_f64, 0.1)?, Measured::new(500.0, 1.0)?)?")
    );
    assert!(
        GUIDE.contains("state_pt_u(Measured::new(10.0_f64, 0.1)?, Measured::new(273.5, 1.0)?)?")
    );
    assert!(GUIDE.contains("state_pt_u(Measured::exact(10.0_f64), Measured::exact(500.0))?"));
    assert!(GUIDE.contains("Measured::new(10.0_f64, -1.0)"));
}

#[test]
fn guide_second_section_says_nothing_changes() {
    // Given the guide page, when its sections are listed, then the second one is "Without uncertainty nothing changes".
    let heads: Vec<_> = GUIDE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(heads[1], "## Without uncertainty nothing changes");
    let section = GUIDE
        .split_once("## Without uncertainty nothing changes\n")
        .unwrap()
        .1;
    let section = section.split_once("\n## ").unwrap().0;
    for word in [
        "type",
        "speed",
        "no new argument",
        "nothing more to install",
    ] {
        assert!(section.contains(word), "missing: {word}");
    }
    for word in ["std_dev", "Measured"] {
        assert!(GUIDE.contains(word));
    }
}

#[test]
fn readme_shows_the_plain_call_first_and_a_later_section() {
    // Given the README, when read, then the plain call comes first and a later section shows both calls and links the guide.
    let at = README.find("\n## Numbers with an uncertainty\n").unwrap();
    let before = README[..at].to_lowercase();
    assert!(!before.contains("uncertain"), "wording before the section");
    assert!(before.find("## quick start").unwrap() < at);
    let section = README[at + 1..].split_once("\n## ").unwrap().0;
    let lines = section.lines().filter(|l| !l.is_empty()).count();
    assert!((5..=25).contains(&lines), "lines: {lines}");
    assert!(section.contains("numbers-with-an-uncertainty.md"));
    assert!(section.contains("state_pt(10.0_f64, 500.0)"));
    assert!(section.contains("state_pt_u("));
    assert!(section.contains("do not change"));
    assert!(section.contains(&worked_example().unwrap()), "output");
    assert!(section.contains("let p = Measured::new(10.0_f64, 0.1)?;"));
    assert!(section.contains("let t = Measured::new(500.0, 1.0)?;"));
    assert!(section.contains("let measured = state_pt_u(p, t)?;"));
    assert!(at < README.find("\n## Accuracy\n").unwrap());
}

#[test]
fn functions_page_names_the_uncertain_form_of_each_function() {
    // Given each function of docs/pages/functions.md, when read, then it has a line on the uncertain form.
    let mut count = 0;
    let mut in_batch = false;
    for part in FUNCTIONS.split("\n### ").skip(1) {
        let name = part.lines().next().unwrap().trim();
        let body = part.split_once("\n## ").map_or(part, |p| p.0);
        if !body.contains("**In plain words:**") {
            continue;
        }
        let line = body
            .lines()
            .find(|l| l.starts_with("**Uncertain form:**"))
            .unwrap_or_else(|| panic!("{name}: no uncertain form line"));
        in_batch |= name.ends_with("_batch") || name == "batch_kernel";
        if line.contains("plain numbers only") {
            continue;
        }
        count += 1;
        assert!(line.contains("`_u`") || line.contains("_u`"), "{name}");
        assert!(line.contains("near_limit"), "{name}: no warning words");
        assert!(
            line.contains("Unavailable:") || line.contains("No jump"),
            "{name}: no jump words"
        );
    }
    assert!(in_batch);
    assert!(count >= 19, "functions with an uncertain form: {count}");
    assert!(FUNCTIONS.contains("numbers-with-an-uncertainty.md"));
}

#[test]
fn index_and_pages_link_the_guide() {
    // Given the guide index and the language pages, when read, then each links the guide page.
    assert!(INDEX.contains("](numbers-with-an-uncertainty.md)"));
    for page in [
        include_str!("../python/README.md"),
        include_str!("../r/README.md"),
        include_str!("../java/README.md"),
        include_str!("../docs/perl.md"),
        include_str!("../docs/matlab.md"),
        include_str!("../docs/ada.md"),
    ] {
        assert!(page.contains("numbers-with-an-uncertainty.md"));
    }
}
