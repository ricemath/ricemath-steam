//! Repository tests of the bulk table check (`tools/check_bulk.py`); they start python3 and read `tools/`, so the crate package leaves them out.
#![cfg(test)]

use ricemath_steam::{Error, Float, State};
mod tool_present;
use tool_present::tool_present;

fn run_check(root: &std::path::Path) -> (bool, String) {
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_bulk.py");
    let out = std::process::Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(root)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// A scratch tree: a bulk table with `listed`, a source with `pub_fns`, one spec, a gap list.
fn scratch(
    case: &str,
    listed: &str,
    pub_fns: &str,
    spec_cited: bool,
    gaps: &str,
) -> std::path::PathBuf {
    let root = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("bulk")
        .join(case);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("spec")).unwrap();
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("src/bulk.rs"), listed).unwrap();
    std::fs::write(root.join("src/m.rs"), pub_fns).unwrap();
    let cit = if spec_cited {
        "citations:\n  - source: \"S\"\n"
    } else {
        ""
    };
    std::fs::write(
        root.join("spec/m.yaml"),
        format!("functions: [alpha]\n{cit}"),
    )
    .unwrap();
    std::fs::write(root.join("docs/missing-citations.txt"), gaps).unwrap();
    root
}

const ALPHA: &str = "pub fn alpha<T: Float>(t: T) -> Result<T, Error> {\n}\n";
const BETA: &str = "pub fn beta<T: Float>(p: T, t: T) -> Result<State<T>, Error> {\n}\n";

#[test]
fn the_gate_check_passes_on_the_repository() {
    if !tool_present("python3", "--version") {
        return;
    }
    let (ok, text) = run_check(std::path::Path::new(env!("CARGO_MANIFEST_DIR")));
    assert!(ok, "{text}");
}

#[test]
fn the_gate_names_a_fitting_function_that_is_not_in_the_table() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given a public function that fits and is not in the table, then the check names it.
    let src = format!("{ALPHA}{BETA}");
    let root = scratch("fit", "name: \"alpha\"\n", &src, true, "");
    let (ok, text) = run_check(&root);
    assert!(!ok);
    assert!(text.contains("beta: fits the bulk table"), "{text}");
    // A function with another argument type does not fit.
    let other = "pub fn gamma<T: Float>(m: Measured<T>) -> Result<T, Error> {\n}\n";
    let root = scratch(
        "nofit",
        "name: \"alpha\"\n",
        &format!("{ALPHA}{other}"),
        true,
        "",
    );
    assert!(run_check(&root).0);
}

#[test]
fn the_gate_names_a_table_function_without_citation_or_listed_gap() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given a table function with no citation and not on the list, then the check names it.
    let root = scratch("cite", "name: \"alpha\"\n", ALPHA, false, "");
    let (ok, text) = run_check(&root);
    assert!(!ok);
    assert!(
        text.contains("alpha: in the bulk table, no citation"),
        "{text}"
    );
    // Listed as a gap, it passes.
    let root = scratch("gap", "name: \"alpha\"\n", ALPHA, false, "# gaps\nalpha\n");
    assert!(run_check(&root).0);
    // A cited function on the list is a stale entry.
    let root = scratch("stale", "name: \"alpha\"\n", ALPHA, true, "alpha\n");
    assert!(!run_check(&root).0);
}
