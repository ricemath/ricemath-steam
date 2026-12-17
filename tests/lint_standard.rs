//! Acceptance tests for lint standard v1 and its exception scanner.

use std::io::Write;
use std::process::{Command, Stdio};

/// Tells whether `python3` runs; the tests of the repository tools skip with a reason when it does not.
fn python_available() -> bool {
    let found = Command::new("python3").arg("--version").output().is_ok();
    if !found {
        eprintln!("skipped: python3 is not installed, and this test checks a repository tool");
    }
    found
}

/// Checks Rust attributes without creating source files in the repository.
fn exceptions(source: &str) -> String {
    let script = r#"
import runpy
import sys
checker = runpy.run_path("tools/lint/check_lints.py")
faults = []
count = checker["rust_exceptions"](sys.stdin.read(), "probe.rs", faults)
print(count)
print("\n".join(faults), end="")
"#;
    let mut child = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn reason_text_is_not_a_lint_directive() {
    if !python_available() {
        return;
    }
    // Given a reason containing lint syntax, when scanned, then only the real lint counts.
    assert_eq!(
        exceptions(r#"#[expect(dead_code, reason = "allow(unused), expect(unused)")]"#),
        "1\n"
    );
}

#[test]
fn conditional_exceptions_need_reasons_and_count_each_lint() {
    if !python_available() {
        return;
    }
    // Given conditional attributes, when scanned, then each lint counts and missing reasons fail.
    assert_eq!(
        exceptions(r#"#[cfg_attr(test, expect(dead_code, unused_imports, reason = "test"))]"#),
        "2\n"
    );
    assert!(exceptions("#[cfg_attr(test, expect(dead_code))]").contains("needs a reason"));
    assert!(exceptions("#[cfg_attr(test, allow(dead_code))]").contains("is forbidden"));
}

#[test]
fn standard_and_mutation_checks_pass() {
    if !python_available() {
        return;
    }
    // Given this repository, when the checker tests independent mutations, then it passes.
    for args in [
        vec!["-I", "tools/lint/check_lints.py"],
        vec!["-I", "tools/lint/check_lints.py", "--self-test"],
    ] {
        let output = Command::new("python3")
            .args(args)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn comments_cannot_supply_an_exception_reason() {
    if !python_available() {
        return;
    }
    // Given a commented reason, when scanned, then the exception still needs a reason string.
    assert!(
        exceptions(r#"#[expect(dead_code /*, reason = "comment only"*/)]"#)
            .contains("needs a reason")
    );
    // Given comments containing lint syntax, when scanned, then only active lints count.
    assert_eq!(
        exceptions(
            r#"#[expect(dead_code, /* allow(unused) /* nested */ expect(unused) */ reason = "ok")]"#
        ),
        "1\n"
    );
}

#[test]
fn comment_delimiters_in_strings_preserve_active_attributes() {
    if !python_available() {
        return;
    }
    // Given string and nested comment delimiters, when scanned, then active lints remain visible.
    assert_eq!(
        exceptions(
            r##"
/* outer /* nested */ #[allow(dead_code)] */
const EXAMPLE: &str = r#"/* #[allow(dead_code)] //"#;
#[expect(dead_code, reason = "/* a reason, not a comment */")]
fn probe() {}
"##
        ),
        "1\n"
    );
    assert!(
        exceptions(
            r#"#[expect(dead_code, // reason = "comment only"
            )]"#
        )
        .contains("needs a reason")
    );
}
