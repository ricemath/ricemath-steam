//! Runs the self-test of `tools/gate_scope.py`, the program that leaves out the gate steps of the
//! languages a review change does not touch. Skips with a message when python3 or the file is absent.
use std::path::Path;
use std::process::Command;

/// The self-test of `tools/gate_scope.py` passes.
#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.exists() {
        eprintln!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    if Command::new("python3").arg("--version").output().is_err() {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("skipped: python3 is not installed");
        return;
    }
    let out = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("run python3 tools/gate_scope.py --self-test");
    assert!(
        out.status.success(),
        "gate_scope self-test failed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
