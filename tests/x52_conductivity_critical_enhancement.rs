//! X52: the critical enhancement lambda2 is built (scope cut 3 lifted by the owner on 2026-12-22).
//!
//! Given the head, the expansion note and PLAN.md record the new functions.
//! This project has no pytest, so the criteria are Rust tests in this file.

use std::fs;
use std::path::PathBuf;

fn read(rel: &str) -> String {
    fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)).expect("file readable")
}

/// Given the head, when the expansion doc is read, then it lists the new signatures.
#[test]
fn doc_lists_new_signatures() {
    let doc = read("docs/expansion/x52-conductivity-critical-enhanc.md");
    assert!(doc.contains("pub fn thermal_conductivity<T: Float>(p: T, t: T)"));
    assert!(doc.contains("pub fn thermal_conductivity_rho_t<T: Float>(rho: T, t: T)"));
    assert!(doc.contains("Left out, with the reason"));
}

/// Given the head, when PLAN.md is read, then scope cut 3 is lifted and the later list lacks the item.
#[test]
fn plan_records_lifted_cut() {
    let plan = read("PLAN.md");
    assert!(plan.contains("(Lifted 2026-12-22 by the owner"));
    assert!(!plan.contains("the conductivity critical enhancement; the"));
}
