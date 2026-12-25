//! Coverage of the COBOL uncertainty forms. The C header `capi/include/ricemath_steam_uncertain.h`
//! lists each function with an uncertainty form (`rm_steam_<name>_propagate`; the `_f32` form counts
//! with its f64 form). Each one needs a `-U` call in `cobol/`, or an entry with a real reason in
//! `EXCEPTIONS`. The reasons come from `docs/uncertainty-scope.md`, which excludes no function from
//! COBOL, so the list is empty. "Not written yet" is not a reason.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Function name and the reason it cannot have a COBOL uncertainty form.
const EXCEPTIONS: &[(&str, &str)] = &[];

/// Names of the functions with an uncertainty form in the header text.
fn header_names(header: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix("rm_steam_") else {
            continue;
        };
        let rest = rest.strip_suffix("_f32").unwrap_or(rest);
        if let Some(name) = rest.strip_suffix("_propagate") {
            names.insert(name.to_string());
        }
    }
    names
}

/// All COBOL program text under `dir/examples` and `dir/tests`, with continued literals joined.
fn cobol_text(dir: &Path) -> String {
    let mut text = String::new();
    for sub in ["examples", "tests"] {
        let Ok(entries) = std::fs::read_dir(dir.join(sub)) else {
            continue;
        };
        for entry in entries {
            let path = entry.expect("entry").path();
            if path.extension().is_some_and(|e| e == "cob") {
                text.push_str(&std::fs::read_to_string(&path).expect("program"));
            }
        }
    }
    text.replace("\n      -    \"", "")
}

/// Faults of an exception list: an empty reason or the reason "Not written yet".
fn exception_faults(list: &[(&str, &str)]) -> Vec<String> {
    let mut faults = Vec::new();
    for (name, reason) in list {
        let reason = reason.trim();
        if reason.is_empty() || reason.eq_ignore_ascii_case("not written yet") {
            faults.push(format!("{name}: exception has no real reason"));
        }
    }
    faults
}

/// Faults of the coverage check: one line for each function that has no form and no listed reason,
/// then the faults of the exception list.
fn coverage_faults(header: &str, cobol: &str, list: &[(&str, &str)]) -> Vec<String> {
    let mut faults = exception_faults(list);
    for name in header_names(header) {
        let listed = list.iter().any(|(n, _)| *n == name);
        if !cobol.contains(&format!("\"rm_steam_{name}_propagate\"")) && !listed {
            faults.push(format!("{name}: no COBOL -U entry and no reason"));
        }
    }
    faults
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn header() -> String {
    std::fs::read_to_string(root().join("capi/include/ricemath_steam_uncertain.h"))
        .expect("header exists")
}

#[test]
fn every_uncertainty_form_is_covered() {
    let header = header();
    assert!(header_names(&header).len() >= 30);
    let faults = coverage_faults(&header, &cobol_text(&root().join("cobol")), EXCEPTIONS);
    assert!(faults.is_empty(), "{faults:?}");
}

#[test]
fn removed_form_fails() {
    // A temporary copy of cobol/: the repository files stay as they are.
    let copy = std::env::temp_dir().join(format!("cobol_cov_{}", std::process::id()));
    for sub in ["examples", "tests"] {
        std::fs::create_dir_all(copy.join(sub)).expect("temporary folder");
        for entry in std::fs::read_dir(root().join("cobol").join(sub)).expect("folder") {
            let path = entry.expect("entry").path();
            if path.extension().is_some_and(|e| e == "cob") {
                let text = std::fs::read_to_string(&path).expect("program");
                let text = text.replace("rm_steam_viscosity_propagate", "rm_steam_removed_form");
                let target = copy.join(sub).join(path.file_name().expect("name"));
                std::fs::write(target, text).expect("copy written");
            }
        }
    }
    let faults = coverage_faults(&header(), &cobol_text(&copy), EXCEPTIONS);
    std::fs::remove_dir_all(&copy).expect("temporary folder removed");
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].starts_with("viscosity:"), "{faults:?}");
}

#[test]
fn exception_needs_a_real_reason() {
    let cobol = cobol_text(&root().join("cobol"));
    for reason in ["", "  ", "Not written yet", "not written yet"] {
        let list = [("viscosity", reason)];
        let faults = coverage_faults(&header(), &cobol, &list);
        assert!(
            faults.iter().any(|f| f.starts_with("viscosity:")),
            "reason {reason:?}: {faults:?}"
        );
    }
    let ok = [("viscosity", "the reason is in docs/uncertainty-scope.md")];
    assert_eq!(exception_faults(&ok).len(), 0);
}

#[test]
fn user_page_lists_functions_and_examples() {
    let page = std::fs::read_to_string(root().join("docs/pages/functions.md")).expect("page");
    let start = page
        .find("### COBOL: uncertainty forms")
        .expect("COBOL uncertainty section");
    let section = &page[start..];
    let section = section.split("\n## ").next().expect("section end");
    for name in header_names(&header()) {
        assert!(section.contains(&format!("`{name}`")), "{name} not on page");
    }
    assert!(
        section.contains("\"rm_steam_surface_tension\""),
        "plain call"
    );
    assert!(
        section.contains("\"rm_steam_surface_tension_propagate\""),
        "call with an uncertainty"
    );
}
