//! Coverage of the Ada uncertainty forms: each function of the C header with a `_u` or a
//! `_propagate` form (the `_f32` form counts with its f64 form) has a same-name Ada overload
//! that takes a `Measured`, unless `NO_ADA` names it with a reason. The test reads the header
//! and `ada/` at run time and keeps no list of functions in a data file.

use std::fs;
use std::path::{Path, PathBuf};

/// Functions with no Ada uncertainty form, each with its reason.
const NO_ADA: [(&str, &str); 1] = [(
    "thermal_conductivity",
    "Ada has no plain call of (p, t): it has only the parts thermal_conductivity_background and \
     thermal_conductivity_rho_t, and both have a Measured form; a Measured form of the \
     combined call cannot return the bits of a plain call that does not exist",
)];

fn camel(name: &str) -> String {
    name.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join("_")
}

/// Names (without `rm_steam_`, suffix and `_f32`) of the functions with an uncertainty form.
fn header_functions(header: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix("rm_steam_") else {
            continue;
        };
        let base = rest
            .strip_suffix("_u")
            .or_else(|| rest.strip_suffix("_propagate"))
            .or_else(|| rest.strip_suffix("_u_f32"))
            .or_else(|| rest.strip_suffix("_propagate_f32"));
        // `rm_steam_x_f32_u` is the f32 form of `rm_steam_x_u`.
        let base = base.or_else(|| {
            rest.strip_suffix("_f32_u")
                .or_else(|| rest.strip_suffix("_f32_propagate"))
        });
        if let Some(b) = base {
            let b = b.strip_suffix("_f32").unwrap_or(b);
            if !names.iter().any(|n| n == b) {
                names.push(b.to_string());
            }
        }
    }
    names.sort();
    names
}

fn ada_specs(dir: &Path) -> String {
    let mut text = String::new();
    let mut files: Vec<PathBuf> = fs::read_dir(dir.join("src"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "ads"))
        .collect();
    files.sort();
    for f in files {
        text.push_str(&fs::read_to_string(f).unwrap().to_lowercase());
        text.push('\n');
    }
    text
}

/// True when some `function <name> (...)` declaration of the specs takes a `Measured`.
fn has_overload(specs: &str, name: &str) -> bool {
    let key = format!("function {} ", name.to_lowercase());
    specs.match_indices(&key).any(|(i, _)| {
        let decl = specs[i..].split(';').next().unwrap_or("");
        decl.contains("measured")
    })
}

/// The functions of the header that have no Ada overload and no reason.
fn missing(header: &str, ada_dir: &Path) -> Vec<String> {
    let specs = ada_specs(ada_dir);
    header_functions(header)
        .into_iter()
        .filter(|n| !NO_ADA.iter().any(|(x, why)| x == n && !why.is_empty()))
        .filter(|n| !has_overload(&specs, &camel(n)))
        .collect()
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn header() -> String {
    fs::read_to_string(root().join("capi/include/ricemath_steam_uncertain.h")).unwrap()
}

#[test]
fn every_uncertain_function_has_an_ada_overload_or_a_reason() {
    // Given the C header and ada/, when the coverage check runs, then nothing is missing.
    let names = header_functions(&header());
    assert!(names.len() >= 30, "found {names:?}");
    let gone = missing(&header(), &root().join("ada"));
    assert!(gone.is_empty(), "no Ada overload for {gone:?}");
}

#[test]
fn reasoned_list_has_real_reasons() {
    // Given NO_ADA, when it is read, then each entry has a reason that is not "not written yet".
    let names = header_functions(&header());
    for (name, why) in NO_ADA {
        assert!(
            names.iter().any(|n| n == name),
            "{name} is not in the header"
        );
        assert!(why.len() > 40, "reason of {name} is too short");
        let low = why.to_lowercase();
        assert!(
            !low.contains("not written yet") && !low.contains("not yet"),
            "{name}: {why}"
        );
    }
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

#[test]
fn check_fails_and_names_the_function_when_an_overload_is_removed() {
    // Given a temporary copy of ada/ with one overload removed, when the check runs on it,
    // then it reports the function by name.
    let tmp = std::env::temp_dir().join(format!("ada_cov_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    copy_dir(&root().join("ada"), &tmp);
    let spec = tmp.join("src/ricemath_steam-generic_state_uncertain.ads");
    let text = fs::read_to_string(&spec).unwrap();
    let cut = text.replace(
        "function Thermal_Coefficients_Pt (P, T : Measured) return Vector_Result;",
        "",
    );
    assert_ne!(cut, text, "the overload to remove was not found");
    fs::write(&spec, cut).unwrap();
    let gone = missing(&header(), &tmp);
    fs::remove_dir_all(&tmp).unwrap();
    assert_eq!(gone, vec!["thermal_coefficients_pt".to_string()]);
}
