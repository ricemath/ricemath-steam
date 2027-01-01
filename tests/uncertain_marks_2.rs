//! Completion checks for the uncertainty marks of the bulk dispatch functions.
#![cfg(test)]

use std::{fs, path::Path};

const FUNCTIONS: &[(&str, &str)] = &[("bulk", "call_batch"), ("bulk", "call_batch_stats")];

fn check_mark(text: &str, module: &str, name: &str) {
    let mut lines = text.lines();
    let header: Vec<_> = lines
        .next()
        .expect("number-form header")
        .split('\t')
        .collect();
    let reason_column = header
        .iter()
        .position(|column| *column == "reason")
        .expect("reason column");
    let row = lines
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|fields| fields.first().copied() == Some(name))
        .unwrap_or_else(|| panic!("{module}::{name}: missing number-form row"));
    let reason = row
        .get(reason_column)
        .unwrap_or_else(|| panic!("{module}::{name}: missing reason column"));
    assert!(
        !reason.contains("to do"),
        "{module}::{name}: unfinished reason: {reason}"
    );
}

#[test]
fn bulk_uncertainty_marks_are_complete() {
    // Given the named functions, when their lists are read, then each reason is complete.
    let lists = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !lists.is_dir() {
        println!("number-form lists absent in the unpacked package; skipping marks check");
        return;
    }
    for &(module, name) in FUNCTIONS {
        let text = fs::read_to_string(lists.join(format!("{module}.tsv")))
            .unwrap_or_else(|error| panic!("{module}::{name}: cannot read list: {error}"));
        check_mark(&text, module, name);
    }
}

#[test]
#[should_panic(expected = "bulk::call_batch: missing number-form row")]
fn absent_function_is_rejected() {
    check_mark("function\treason\nother\tcomplete\n", "bulk", "call_batch");
}

#[test]
#[should_panic(expected = "bulk::call_batch_stats: unfinished reason")]
fn unfinished_reason_is_rejected() {
    check_mark(
        "function\treason\ncall_batch_stats\tuncertain: to do\n",
        "bulk",
        "call_batch_stats",
    );
}
