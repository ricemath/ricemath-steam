//! Acceptance tests of `tools/lint/check_fn_docs.py` and its gate step.

use std::path::{Path, PathBuf};
use std::process::Command;

const COMPLETE: &str = "/// A.\n///\n/// # Usage\n///\n/// # Errors\n///\n/// # Examples\n///\n\
                        /// # See also\n#[must_use]\npub fn f() -> Result<(), ()> {\n    Ok(())\n}\n";

/// Tells whether `python3` runs; the tests of the repository tools skip with a reason when it does not.
fn python_available() -> bool {
    let found = Command::new("python3").arg("--version").output().is_ok();
    if !found {
        eprintln!("skipped: python3 is not installed, and this test checks a repository tool");
    }
    found
}

/// Runs the checker on `root`; returns whether it passed and what it printed.
fn run(root: &Path) -> std::io::Result<(bool, String)> {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py");
    let output = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(root)
        .output()?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok((output.status.success(), text))
}

/// Writes `source` as the only source file of a scratch crate and checks it.
fn check(case: &str, source: &str) -> std::io::Result<(bool, String)> {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("fn_docs")
        .join(case);
    std::fs::create_dir_all(root.join("src/nested"))?;
    std::fs::write(root.join("src/nested/probe.rs"), source)?;
    run(&root)
}

#[test]
fn the_crate_passes() {
    if !python_available() {
        return;
    }
    // Given the crate, when the checker runs, then it passes.
    let (passed, text) = run(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    assert!(passed, "{text}");
}

#[test]
fn a_complete_function_passes() {
    if !python_available() {
        return;
    }
    // Given all sections and an attribute, when checked, then it passes.
    let (passed, text) = check("complete", COMPLETE).unwrap();
    assert!(passed, "{text}");
}

#[test]
fn each_missing_section_fails_with_file_and_line() {
    if !python_available() {
        return;
    }
    // Given one section removed, when checked, then file, line and section are printed.
    for (index, section) in ["Usage", "Errors", "Examples", "See also"]
        .iter()
        .enumerate()
    {
        let source = COMPLETE.replace(&format!("/// # {section}\n"), "///\n");
        let (passed, text) = check(&format!("missing{index}"), &source).unwrap();
        assert!(!passed, "{section}");
        let expected = format!("src/nested/probe.rs:11: f: missing # {section}\n");
        assert_eq!(text, expected);
    }
}

#[test]
fn errors_is_needed_only_for_a_result() {
    if !python_available() {
        return;
    }
    // Given no `# Errors`, when the function returns no `Result`, then it passes, even with
    // a `Result` in an argument bound or an array return type.
    let docs = "/// # Usage\n/// # Examples\n/// # See also\n";
    let signatures = [
        "pub fn f() {}",
        "pub const fn f() -> [f64; 2] { [0.0; 2] }",
        "pub fn f<F: Fn() -> Result<(), ()>>(g: F) -> f64 { 0.0 }",
    ];
    for (index, signature) in signatures.iter().enumerate() {
        let source = format!("{docs}{signature}\n");
        let (passed, text) = check(&format!("plain{index}"), &source).unwrap();
        assert!(passed, "{signature}: {text}");
    }
    // Given a multi-line signature that returns a `Result`, then `# Errors` is required.
    let source = format!("{docs}pub fn f<T>(\n    t: T,\n) -> Result<T, ()>\n{{\n}}\n");
    let (passed, text) = check("multiline", &source).unwrap();
    assert!(!passed);
    assert!(text.contains("missing # Errors"), "{text}");
}

#[test]
fn a_heading_inside_a_code_fence_does_not_count() {
    if !python_available() {
        return;
    }
    // Given `# Usage` only as a hidden doctest line, when checked, then it is missing.
    let source = "/// # Examples\n/// ```\n/// # Usage\n/// ```\n/// # See also\npub fn f() {}\n";
    let (passed, text) = check("fenced", source).unwrap();
    assert!(!passed);
    assert!(text.contains("f: missing # Usage"), "{text}");
}

#[test]
fn docs_of_an_earlier_item_do_not_count() {
    if !python_available() {
        return;
    }
    // Given an undocumented function after a documented one, then only the second fails.
    let source = format!("{COMPLETE}\npub fn g() {{}}\n");
    let (passed, text) = check("neighbor", &source).unwrap();
    assert!(!passed);
    assert_eq!(text.lines().count(), 1, "{text}");
    assert!(
        text.contains("g: missing # Usage, # Examples, # See also"),
        "{text}"
    );
}

#[test]
fn a_tree_without_public_functions_fails() {
    if !python_available() {
        return;
    }
    // Given no public function, when checked, then the empty result is not a pass.
    let (passed, text) = check("empty", "pub(crate) fn f() {}\n").unwrap();
    assert!(!passed);
    assert!(text.contains("no public function found"), "{text}");
}

#[test]
fn the_gate_runs_the_checker_and_the_documentation_build() {
    // Given the gate, when read, then it runs the checker and cargo doc with -D warnings once.
    let gate = include_str!("../tools/gate.sh");
    assert!(gate.contains("\npython3 -I tools/lint/check_fn_docs.py\n"));
    assert_eq!(
        gate.matches("RUSTDOCFLAGS=\"-D warnings\" cargo doc")
            .count(),
        1
    );
}
