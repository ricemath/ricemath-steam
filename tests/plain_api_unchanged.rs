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
    let signatures = plain_api::signatures().unwrap();
    for key in signatures
        .keys()
        .filter(|key| key.starts_with("rust ") || key.starts_with("c "))
        .filter(|key| {
            !["_ratio", "_i64"].iter().any(|suffix| {
                key.strip_suffix(suffix)
                    .is_some_and(|plain| signatures.contains_key(plain))
            })
        })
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

#[test]
fn seam_classifications_follow_the_stated_standard_deviation_rule() {
    let doc = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/uncertainty-scope.md"
    ))
    .unwrap();
    let table = doc.split("## Calculated seam slices").nth(1).unwrap();
    let mut count = 0;
    for row in table.lines().filter(|row| {
        (row.starts_with("| S") || row.starts_with("| C"))
            && row.chars().nth(3).is_some_and(|c| c.is_ascii_digit())
    }) {
        let cells: Vec<_> = row.trim_matches('|').split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 6, "{row}");
        let step: f64 = cells[1].parse().unwrap();
        let left: f64 = cells[2].parse().unwrap();
        let right: f64 = cells[3].parse().unwrap();
        let sigma: f64 = cells[4].parse().unwrap();
        assert!(
            step.is_finite() && left.is_finite() && right.is_finite() && sigma > 0.0,
            "{row}"
        );
        let expected = if step.abs() <= 0.01 * sigma {
            "corner"
        } else {
            "jump"
        };
        assert_eq!(cells[5], expected, "{row}");
        count += 1;
    }
    assert!(count >= 30, "missing seam slices");
}

#[test]
fn libm_version_is_exact() {
    // Given Cargo.toml, when read, then libm is pinned to the one version of all ricemath libraries.
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with("libm"))
        .expect("libm dependency line");
    assert!(line.contains("\"=0.2.16\""), "libm is not pinned: {line}");
}

// Functions of the C interface only; their results are whole numbers or texts, compared in the tests named here.
// not here: error_kind: whole-number code; exact in tests/bulk.rs
// not here: error_kind_name: gives a text; exact in tests/bulk.rs
// not here: function_count: whole number; exact in tests/bulk.rs
// not here: function_id: whole number; exact in tests/bulk.rs
// not here: function_shape: whole numbers; exact in tests/bulk.rs
// not here: note_text: gives a text; checked in tests/uncertain.rs
// not here: stats_merge: counts and sums of a bulk run; checked in tests/bulk_statistics.rs
// not here: summary_merge: counts and sums of a bulk run; checked in tests/bulk_statistics.rs
// not here: call_batch: raw pointers in the C interface; results compared bit for bit with the plain calls in tests/bulk.rs
// not here: call_batch_stats: raw pointers in the C interface; checked in tests/bulk_statistics.rs
