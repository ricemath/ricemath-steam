//! Isolated behaviour checks for the language lint entry point.
#![cfg(unix)]

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Sandbox(PathBuf);

impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn run(dir: &Path, program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(dir)
        .env("HOME", dir)
        .env("PATH", dir.join("bin"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("GIT_CONFIG_COUNT")
        .output()
        .unwrap()
}

fn sandbox() -> Option<Sandbox> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("tools/ is absent from the unpacked crate; lint script check skipped");
        return None;
    }
    let dir = std::env::temp_dir().join(format!(
        "steam-lint-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    for folder in ["tools", "bin", "wasm", "cobol"] {
        fs::create_dir_all(dir.join(folder)).unwrap();
    }
    fs::copy(root.join("tools/lint.sh"), dir.join("tools/lint.sh")).unwrap();
    for name in [
        "git", "dirname", "mktemp", "rm", "sort", "cut", "grep", "cat", "touch", "find", "sed",
        "tr", "sleep",
    ] {
        let target = Path::new("/usr/bin").join(name);
        assert!(target.exists(), "missing test utility: {name}");
        symlink(target, dir.join("bin").join(name)).unwrap();
    }
    fs::write(dir.join("wasm/check.js"), "// syntax test\n").unwrap();
    fs::write(
        dir.join("cobol/check.cbl"),
        "       IDENTIFICATION DIVISION.\n",
    )
    .unwrap();
    for args in [
        vec!["init", "-q"],
        vec!["add", "."],
        vec![
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "initial",
        ],
        vec!["update-ref", "refs/remotes/origin/main", "HEAD"],
    ] {
        let out = run(&dir, "bin/git", &args);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Some(Sandbox(dir))
}

fn linter(dir: &Path, status: u8) {
    let path = dir.join("bin/node");
    fs::write(&path, format!("#!/bin/sh\nexit {status}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn clean_branch_selects_no_language() {
    let Some(dir) = sandbox() else { return };
    let out = run(&dir.0, "/bin/sh", &["tools/lint.sh"]);
    assert!(out.status.success(), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
}

#[test]
fn untracked_file_selects_only_its_language() {
    let Some(dir) = sandbox() else { return };
    linter(&dir.0, 0);
    fs::write(dir.0.join("wasm/new.js"), "// new\n").unwrap();
    let out = run(&dir.0, "/bin/sh", &["tools/lint.sh"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "lint: wasm is done\n"
    );
}

#[test]
fn finding_exits_one_and_names_language() {
    let Some(dir) = sandbox() else { return };
    linter(&dir.0, 1);
    let out = run(&dir.0, "/bin/sh", &["tools/lint.sh", "wasm"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("lint: wasm has findings"));
}

#[test]
fn missing_tool_fails() {
    let Some(dir) = sandbox() else { return };
    let out = run(&dir.0, "/bin/sh", &["tools/lint.sh", "wasm"]);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("node"), "{text}");
    assert!(text.contains("lint: wasm has findings"), "{text}");
}

#[test]
fn committed_change_selects_only_its_language() {
    let Some(dir) = sandbox() else { return };
    linter(&dir.0, 0);
    fs::write(dir.0.join("wasm/check.js"), "// changed\n").unwrap();
    for args in [
        vec!["add", "wasm/check.js"],
        vec![
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "change",
        ],
    ] {
        assert!(run(&dir.0, "bin/git", &args).status.success());
    }
    let out = run(&dir.0, "/bin/sh", &["tools/lint.sh"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "lint: wasm is done\n"
    );
}

#[test]
fn an_early_finding_cannot_be_hidden_by_a_later_success() {
    let Some(dir) = sandbox() else { return };
    let path = dir.0.join("bin/node");
    fs::write(
        &path,
        "#!/bin/sh\ncase $2 in *check.js) exit 1 ;; *) exit 0 ;; esac\n",
    )
    .unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(dir.0.join("wasm/z.js"), "// later success\n").unwrap();
    let out = run(&dir.0, "/bin/sh", &["tools/lint.sh", "wasm"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("lint: wasm has findings"));
}

#[test]
fn all_collects_a_failure_and_finishes_the_other_language() {
    let Some(dir) = sandbox() else { return };
    linter(&dir.0, 0);
    let out = run(&dir.0, "/bin/sh", &["tools/lint.sh", "--all"]);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("lint: wasm is done"), "{text}");
    assert!(text.contains("lint: cobol has findings"), "{text}");
}

#[test]
fn gate_keeps_excel_eslint_command() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("tools/ is absent from the unpacked crate; Excel gate check skipped");
        return;
    }
    assert!(root.join("excel/eslint.config.mjs").is_file());
    let gate = fs::read_to_string(root.join("tools/gate.sh")).unwrap();
    assert!(gate.lines().any(|line| {
        line == "eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests"
    }));
}
