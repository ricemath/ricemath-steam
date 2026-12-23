//! Plain API compatibility. Regenerate explicitly with:
//! `cargo bench --offline --locked -j 2 --bench plain_calls -- --snapshot | python3 tools/oracle/gen_plain_api.py`
//! Tests read the baseline and never write it.

#[path = "support/plain_api.rs"]
mod plain_api;

use std::collections::BTreeMap;

fn baseline() -> BTreeMap<String, String> {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/plain_api.txt"
    ))
    .expect("generate tests/data/plain_api.txt first")
    .lines()
    .filter(|line| !line.starts_with('#') && !line.is_empty())
    .map(|line| {
        let (key, value) = line.split_once('\t').expect("key and value");
        (key.to_owned(), value.to_owned())
    })
    .collect()
}

#[test]
fn pinned_signatures_and_result_bits_are_unchanged() {
    // Given pinned calls, when replayed, then changed or missing entries name the function.
    let current = plain_api::snapshot().unwrap();
    assert!(plain_api::render().unwrap().contains("# Generated"));
    let faults = plain_api::differences(&baseline(), &current);
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn changed_missing_and_additional_entries_are_distinguished() {
    let current = plain_api::snapshot().unwrap();
    for (key, value) in baseline() {
        let mut changed = current.clone();
        changed.insert(key.clone(), format!("{value} changed"));
        assert_eq!(
            plain_api::differences(&BTreeMap::from([(key.clone(), value.clone())]), &changed),
            core::slice::from_ref(&key)
        );
        changed.remove(&key);
        assert_eq!(
            plain_api::differences(&BTreeMap::from([(key.clone(), value)]), &changed),
            [key]
        );
    }
    let mut extended = current.clone();
    extended.insert("new function".into(), "allowed".into());
    assert_eq!(
        plain_api::differences(&current, &extended),
        Vec::<String>::new()
    );
}

#[test]
fn every_public_function_has_a_scope_decision() {
    // Given the scope table, when compared with src, then each public function has a decision.
    let doc = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/uncertainty-scope.md"
    ))
    .unwrap();
    for key in plain_api::signatures()
        .unwrap()
        .keys()
        .filter(|key| key.starts_with("rust ") || key.starts_with("c "))
    {
        let prefix = format!(
            "| `{}` |",
            key.trim_start_matches("rust ").trim_start_matches("c ")
        );
        let row = doc
            .lines()
            .find(|line| line.starts_with(&prefix))
            .unwrap_or_else(|| panic!("scope decision missing: {key}"));
        assert!(
            row.contains("| in scope |") || row.contains("| out of scope:"),
            "{row}"
        );
    }
}

#[test]
fn baseline_covers_both_types_and_three_points_for_each_plain_call() {
    let pinned = baseline();
    assert!(!pinned.is_empty(), "the baseline must not be empty");
    for (key, signature) in &pinned {
        if !key.starts_with("rust ") || !signature.contains("Result<") || signature.contains("&[") {
            continue;
        }
        for typ in ["f32", "f64"] {
            for point in 0..3 {
                let key = format!("bits {} {typ} {point}", key.trim_start_matches("rust "));
                let result = pinned
                    .get(&key)
                    .unwrap_or_else(|| panic!("missing normal point: {key}"));
                assert!(!result.starts_with("Err:"), "{key}: {result}");
            }
        }
    }
}
