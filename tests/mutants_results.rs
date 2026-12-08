//! Checks the cargo-mutants result notes of `docs/mutants/` (finding F14, statement D7.10).
//!
//! Each module of D1.1 has one note with the command, the date, the counts, the bar and whether
//! the module meets the bar; each missed mutant has a reason on its line.

use std::fs;
use std::path::PathBuf;

/// The modules of D1.1 that have a cargo-mutants result.
const MODULES: [&str; 10] = [
    "region1",
    "region2",
    "region3",
    "region4",
    "region5",
    "b23",
    "surface",
    "viscosity",
    "conductivity",
    "select",
];

/// The counts of one result row: caught, missed, timeout, unviable, and the stated verdict.
struct Row {
    caught: u32,
    missed: u32,
    timeout: u32,
    verdict: String,
}

fn read_note(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "docs", "mutants", name]
        .iter()
        .collect();
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|c| c.trim().to_owned())
        .collect()
}

fn count(cell: &str) -> u32 {
    cell.parse()
        .unwrap_or_else(|e| panic!("count {cell:?}: {e}"))
}

/// The first table row whose first cell is a number (the module note has one such row).
fn module_row(note: &str) -> Row {
    let line = note
        .lines()
        .filter(|l| l.starts_with('|'))
        .find(|l| cells(l).first().is_some_and(|c| c.parse::<u32>().is_ok()))
        .expect("a counts row");
    let c = cells(line);
    assert_eq!(c.len(), 6, "row {line:?}");
    Row {
        caught: count(&c[0]),
        missed: count(&c[1]),
        timeout: count(&c[2]),
        verdict: c[5].clone(),
    }
}

/// True when `s` holds a date of the form `YYYY-MM-DD`.
fn has_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.windows(10).any(|w| {
        w.iter().enumerate().all(|(i, ch)| {
            if i == 4 || i == 7 {
                *ch == b'-'
            } else {
                ch.is_ascii_digit()
            }
        })
    })
}

/// The bar: detected / (detected + missed) >= 90 %, where detected = caught + timeout.
fn meets_bar(row: &Row) -> bool {
    let detected = row.caught + row.timeout;
    10 * detected >= 9 * (detected + row.missed)
}

#[test]
fn each_module_has_a_result_with_command_counts_and_date() {
    for module in MODULES {
        let note = read_note(&format!("{module}.md"));
        let run = note
            .lines()
            .find(|l| l.starts_with("Run:"))
            .unwrap_or_else(|| panic!("{module}: no Run line"));
        assert!(
            run.contains("cargo mutants"),
            "{module}: no command in {run:?}"
        );
        assert!(has_date(run), "{module}: no date in {run:?}");
        assert!(
            note.contains(&format!("src/{module}.rs")),
            "{module}: note does not name its file"
        );
        let row = module_row(&note);
        assert!(row.caught > 0, "{module}: no caught mutant");
    }
}

#[test]
fn each_result_states_the_bar_and_whether_the_module_meets_it() {
    for module in MODULES {
        let note = read_note(&format!("{module}.md"));
        assert!(
            note.lines()
                .any(|l| l.starts_with("Bar:") && l.contains(">= 90%")),
            "{module}: no bar"
        );
        let row = module_row(&note);
        let expected = if meets_bar(&row) { "yes" } else { "no" };
        assert_eq!(row.verdict, expected, "{module}: verdict");
        assert_eq!(row.verdict, "yes", "{module}: below the bar");
    }
}

#[test]
fn each_missed_mutant_is_listed_with_a_reason() {
    for module in MODULES {
        let note = read_note(&format!("{module}.md"));
        let row = module_row(&note);
        let section = note
            .split("## Missed mutants")
            .nth(1)
            .and_then(|s| s.split("## ").next())
            .unwrap_or_else(|| panic!("{module}: no missed section"));
        let listed: Vec<&str> = section
            .lines()
            .filter(|l| l.starts_with("- `src/"))
            .collect();
        assert_eq!(
            listed.len(),
            usize::try_from(row.missed).unwrap_or(usize::MAX),
            "{module}"
        );
        for line in listed {
            assert!(
                line.contains("equivalent: "),
                "{module}: no reason in {line:?}"
            );
        }
    }
}

#[test]
fn the_summary_matches_each_module_note() {
    let summary = read_note("summary.md");
    for module in MODULES {
        let line = summary
            .lines()
            .find(|l| cells(l).first().is_some_and(|c| c == module))
            .unwrap_or_else(|| panic!("{module}: not in summary"));
        let c = cells(line);
        let row = module_row(&read_note(&format!("{module}.md")));
        assert_eq!(count(&c[1]), row.caught, "{module}: caught");
        assert_eq!(count(&c[2]), row.missed, "{module}: missed");
        assert_eq!(count(&c[3]), row.timeout, "{module}: timeout");
        assert_eq!(c[6], row.verdict, "{module}: verdict");
    }
}
