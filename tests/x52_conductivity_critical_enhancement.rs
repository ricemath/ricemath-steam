//! X52: the critical enhancement lambda2 stays out (scope cut 3, owner decision 0f2d7677).
//!
//! Given the head, the doc and PLAN.md record the decision and no function for lambda2 exists in `src/`.
//! Feature: tests/features/x52_conductivity_critical_enhancement.feature (scenario "lambda2 stays out by scope cut 3").

use std::fs;
use std::path::{Path, PathBuf};

const QUESTION_ID: &str = "0f2d7677-8d73-48e5-8943-eeff78634029";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).expect("file readable")
}

fn rust_sources(dir: &Path, out: &mut String) {
    for entry in fs::read_dir(dir).expect("dir readable") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            rust_sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push_str(&fs::read_to_string(&path).expect("source readable"));
        }
    }
}

/// Given the head, when the expansion doc is read, then it lists lambda2 as left out, with scope cut 3,
/// the owner decision id and the evidence line of PLAN.md.
#[test]
fn doc_lists_lambda2_left_out_with_reason_and_evidence() {
    let doc = read("docs/expansion/x52-conductivity-critical-enhanc.md");
    assert!(doc.contains("lambda2"));
    assert!(doc.contains("left out"));
    assert!(doc.contains("scope cut 3"));
    assert!(doc.contains(QUESTION_ID));
    assert!(doc.contains("PLAN.md:48"));
}

/// Given the head, when PLAN.md is read, then scope cut 3 records the owner decision.
#[test]
fn plan_scope_cut_3_records_owner_decision() {
    let plan = read("PLAN.md");
    let cut = plan
        .lines()
        .skip_while(|l| !l.starts_with("3. The critical enhancement lambda2"))
        .take(4)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        cut.contains(QUESTION_ID),
        "scope cut 3 lacks the question id: {cut}"
    );
    assert!(cut.contains("Do not build lambda2"));
    assert!(plan.contains("4. The viscosity is the industrial form"));
}

/// Given the head, when src/ is searched, then no function named lambda2 or critical enhancement exists.
#[test]
fn no_lambda2_function_under_src() {
    let mut all = String::new();
    rust_sources(&root().join("src"), &mut all);
    assert!(!all.contains("fn lambda2"));
    assert!(!all.contains("fn critical_enhancement"));
    assert!(
        all.contains("pub fn thermal_conductivity_background")
            || all.contains("fn thermal_conductivity_background")
    );
}
