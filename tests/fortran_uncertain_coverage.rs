//! Coverage of the Fortran uncertainty forms: each function of the C uncertainty header that has a
//! `_propagate` form (the `_f32` form counts with its f64 form) has a `_u` function in
//! `fortran/src/ricemath_steam.f90`, or is in the reasoned list below. The test reads the header
//! and the Fortran source only.
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Functions that cannot have a Fortran form, each with its reason. "Not written yet" is no reason.
const CANNOT_HAVE_FORM: &[(&str, &str)] = &[];

/// The functions that the header gives a `_propagate` form, without the `_f32` forms.
fn header_functions(header: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix("rm_steam_") else {
            continue;
        };
        if let Some(base) = rest.strip_suffix("_propagate") {
            out.insert(base.to_string());
        }
    }
    out
}

/// The names `x` for which the Fortran source defines `function rm_steam_x_u(`.
fn fortran_functions(source: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in source.lines() {
        let Some(rest) = line.trim_start().strip_prefix("function rm_steam_") else {
            continue;
        };
        let id: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if let Some(base) = id.strip_suffix("_u") {
            out.insert(base.to_string());
        }
    }
    out
}

/// The names that are in `needed` and not in `have` and not excepted.
fn missing(needed: &BTreeSet<String>, have: &BTreeSet<String>) -> Vec<String> {
    needed
        .iter()
        .filter(|n| !have.contains(*n) && !CANNOT_HAVE_FORM.iter().any(|(e, _)| e == n))
        .cloned()
        .collect()
}

#[test]
fn each_header_function_has_a_fortran_uncertain_form() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let header =
        fs::read_to_string(root.join("capi/include/ricemath_steam_uncertain.h")).expect("header");
    let source =
        fs::read_to_string(root.join("fortran/src/ricemath_steam.f90")).expect("fortran source");
    let needed = header_functions(&header);
    assert!(
        needed.len() >= 30,
        "the header has too few forms: {needed:?}"
    );
    let absent = missing(&needed, &fortran_functions(&source));
    assert!(
        absent.is_empty(),
        "fortran/ has no `_u` form for: {absent:?}"
    );
    for (name, reason) in CANNOT_HAVE_FORM {
        assert!(reason.len() > 10, "{name} needs a real reason");
    }
}

#[test]
fn a_copy_of_the_source_without_one_function_fails_and_names_it() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let header =
        fs::read_to_string(root.join("capi/include/ricemath_steam_uncertain.h")).expect("header");
    let source =
        fs::read_to_string(root.join("fortran/src/ricemath_steam.f90")).expect("fortran source");
    let cut = source.replace("function rm_steam_region5_ps_u(", "function removed_ps(");
    let absent = missing(&header_functions(&header), &fortran_functions(&cut));
    assert_eq!(absent, vec!["region5_ps".to_string()]);
}
