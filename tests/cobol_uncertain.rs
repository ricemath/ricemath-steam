//! COBOL binding: builds `cobol/examples/uncertain.cob` and the four-function test against the
//! release C library with cobc and runs them. The example compares the -U calls with
//! `tests/data/uncertain_reference.tsv` (value bits equal to the plain call, `std_dev`, gradient),
//! and checks the bad `std_dev` errors, the `near_limit` note, the outside-range error and the note
//! text call. The programs from before the change (`cobol/tests/four.cob`) must still pass.

use std::process::Command;
mod tool_present;
use tool_present::tool_present;

#[cfg(unix)]
#[test]
fn cobol_programs_build_and_pass() {
    if !tool_present("bash", "--version") {
        return;
    }
    if !tool_present("cobc", "--version") {
        return;
    }
    let root = env!("CARGO_MANIFEST_DIR");
    let output = Command::new("bash")
        .arg(format!("{root}/tools/cobol_check.sh"))
        .current_dir(root)
        .output()
        .expect("bash runs tools/cobol_check.sh");
    let text = String::from_utf8_lossy(&output.stdout);
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{text}\n{errors}");
    assert!(text.contains("COBOL uncertain ok"), "{text}");
    assert!(text.contains("near_limit:"), "{text}");
    assert!(text.contains("COBOL four functions ok"), "{text}");
    assert!(text.contains("COBOL uncertain first half ok"), "{text}");
    assert!(
        text.contains("COBOL uncertain remaining forms ok"),
        "{text}"
    );
}

/// Every `_propagate` function of the C header (the `_f32` form counts with its f64 form) has a
/// `-U` call in `cobol/`, or its name and a reason are in `docs/uncertainty-scope.md`.
#[test]
fn every_propagate_function_has_a_cobol_entry() {
    let root = env!("CARGO_MANIFEST_DIR");
    let header = std::fs::read_to_string(format!("{root}/capi/include/ricemath_steam_uncertain.h"))
        .expect("header exists");
    let scope =
        std::fs::read_to_string(format!("{root}/docs/uncertainty-scope.md")).expect("scope exists");
    let mut cobol = String::new();
    for dir in ["cobol/examples", "cobol/tests"] {
        for entry in std::fs::read_dir(format!("{root}/{dir}")).expect("folder exists") {
            let path = entry.expect("entry").path();
            if path.extension().is_some_and(|e| e == "cob") {
                cobol.push_str(&std::fs::read_to_string(&path).expect("program"));
            }
        }
    }
    // A COBOL literal that is too long for column 72 is continued: join the pieces.
    let cobol = cobol.replace("\n      -    \"", "");
    let mut names = std::collections::BTreeSet::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        if let Some(rest) = word.strip_prefix("rm_steam_") {
            if let Some(name) = rest.strip_suffix("_propagate") {
                names.insert(name.to_string());
            }
        }
    }
    assert!(names.len() >= 30, "found {} names", names.len());
    for name in names {
        let call = format!("\"rm_steam_{name}_propagate\"");
        assert!(
            cobol.contains(&call) || scope.contains(&format!("`{name}` has no COBOL form")),
            "{name} has neither a COBOL -U entry nor a reason in docs/uncertainty-scope.md"
        );
    }
}

/// `cobol/examples/uncertain_rest.cob` is the output of its generator.
#[test]
fn cobol_rest_program_is_generated() {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/cobol/examples/uncertain_rest.cob");
    let before = std::fs::read_to_string(&path).expect("program exists");
    let status = Command::new("python3")
        .arg(format!("{root}/tools/gen_cobol_uncertain_rest.py"))
        .current_dir(root)
        .status()
        .expect("python3 runs the generator");
    assert!(status.success());
    let after = std::fs::read_to_string(&path).expect("program exists");
    assert!(
        before == after,
        "uncertain_rest.cob differs from its generator"
    );
}

/// `cobol/examples/uncertain_half.cob` is the output of its generator: a hand edit shows here.
#[test]
fn cobol_first_half_program_is_generated() {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/cobol/examples/uncertain_half.cob");
    let before = std::fs::read_to_string(&path).expect("program exists");
    let status = Command::new("python3")
        .arg(format!("{root}/tools/gen_cobol_uncertain_half.py"))
        .current_dir(root)
        .status()
        .expect("python3 runs the generator");
    assert!(status.success());
    let after = std::fs::read_to_string(&path).expect("program exists");
    assert!(
        before == after,
        "uncertain_half.cob differs from its generator"
    );
}
