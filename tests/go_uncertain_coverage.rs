//! Coverage of the Go uncertainty forms: each function of the C uncertainty header that has a `_u`
//! or `_propagate` form (the `_f32` form counts with its f64 form) has a `U` or `Propagate` form
//! in `go/`, or is in the reasoned list below. The test reads the header and `go/` only.
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Functions that cannot have a Go form, each with its reason. "Not written yet" is no reason.
const CANNOT_HAVE_FORM: &[(&str, &str)] = &[];

fn camel(snake: &str) -> String {
    snake
        .split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect()
}

/// Go names (`XU`, `XPropagate`) that the header requires.
fn header_forms(header: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix("rm_steam_") else {
            continue;
        };
        let rest = rest.replace("_f32", "");
        if let Some(base) = rest.strip_suffix("_propagate") {
            out.insert(format!("{}Propagate", camel(base)));
        } else if let Some(base) = rest.strip_suffix("_u") {
            out.insert(format!("{}U", camel(base)));
        }
    }
    out
}

fn go_forms(dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.expect("entry").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let is_go = Path::new(name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("go"));
        if !is_go || name.to_ascii_lowercase().ends_with("_test.go") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("read go file");
        for line in text.lines() {
            let Some(rest) = line.strip_prefix("func ") else {
                continue;
            };
            let id: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if id.starts_with(|c: char| c.is_ascii_uppercase())
                && (id.ends_with('U') || id.ends_with("Propagate"))
            {
                out.insert(id);
            }
        }
    }
    out
}

/// Names that the header requires and that `dir` lacks, minus the reasoned list.
fn missing(header: &str, dir: &Path) -> Vec<String> {
    let have = go_forms(dir);
    header_forms(header)
        .into_iter()
        .filter(|n| !have.contains(n) && !CANNOT_HAVE_FORM.iter().any(|(f, _)| f == n))
        .collect()
}

fn header() -> String {
    fs::read_to_string("capi/include/ricemath_steam_uncertain.h").expect("header")
}

#[test]
fn every_uncertain_function_has_a_go_form_or_a_reason() {
    // Given the C header and go/, when the coverage runs, then no function lacks a form.
    let forms = header_forms(&header());
    assert!(
        forms.len() >= 60,
        "only {} forms in the header",
        forms.len()
    );
    let lacking = missing(&header(), Path::new("go"));
    assert!(lacking.is_empty(), "no Go form for: {lacking:?}");
}

#[test]
fn removing_one_form_makes_the_coverage_fail_and_names_it() {
    // Given a copy of go/ with one form removed, when the coverage runs, then it names the function.
    let tmp = std::env::temp_dir().join(format!("rm_go_cov_{}", std::process::id()));
    fs::create_dir_all(&tmp).expect("tmp dir");
    for entry in fs::read_dir("go").expect("go dir") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "go") {
            let text = fs::read_to_string(&path).expect("read");
            let text = text.replace("func B23PressureU[", "func b23PressureRemoved[");
            fs::write(tmp.join(path.file_name().expect("name")), text).expect("write");
        }
    }
    let lacking = missing(&header(), &tmp);
    fs::remove_dir_all(&tmp).expect("clean tmp");
    assert_eq!(lacking, vec!["B23PressureU".to_string()]);
}

#[test]
fn reasoned_list_has_a_reason_for_each_entry() {
    // Given the reasoned list, when read, then each entry has a reason that is not a delay.
    for (name, reason) in CANNOT_HAVE_FORM {
        let r = reason.to_lowercase();
        assert!(!name.is_empty() && r.len() >= 10, "weak reason for {name}");
        assert!(!r.contains("not written yet"), "bad reason for {name}");
        assert!(
            header_forms(&header()).contains(*name),
            "{name} not in header"
        );
    }
}
