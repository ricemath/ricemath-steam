//! The source package is built by tools/python/build_sdist.sh only.
//!
//! maturin refuses a source package when the licence files are in python/ ("already added"),
//! so the script moves them out for the build and puts them back on EXIT. These tests run the
//! script with a fake maturin: one that checks the copies are gone and writes an archive, and
//! one that fails. A second test reads the workflow files and refuses a direct `maturin sdist`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

/// The two script tests share python/ and its licence copies, so they run one at a time.
static PYTHON_DIR: Mutex<()> = Mutex::new(());

const LICENCES: [&str; 3] = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("build-sdist-test-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("scratch folder");
    dir
}

/// Writes a fake maturin script; `body` runs in python/ with the arguments `sdist --out DIR`.
fn fake_maturin(dir: &Path, name: &str, body: &str) -> String {
    let path = dir.join(name);
    fs::write(&path, format!("#!/usr/bin/env bash\nset -eu\n{body}\n")).expect("fake maturin");
    format!("bash {}", path.display())
}

/// Puts the three licence files into python/ (copies of the root files) and returns the
/// names that this call created, so the caller can remove only those.
fn add_copies() -> Vec<&'static str> {
    let mut created = Vec::new();
    for name in LICENCES {
        let target = root().join("python").join(name);
        if !target.exists() {
            fs::copy(root().join(name), &target).expect("copy licence into python/");
            created.push(name);
        }
    }
    created
}

fn remove_copies(created: &[&str]) {
    for name in created {
        let _ = fs::remove_file(root().join("python").join(name));
    }
}

fn run_script(out: &Path, maturin: &str) -> std::process::Output {
    Command::new("bash")
        .arg(root().join("tools/python/build_sdist.sh"))
        .arg(out)
        .env("MATURIN", maturin)
        .output()
        .expect("run build_sdist.sh")
}

#[test]
fn script_builds_with_copies_present_and_restores_them() {
    let _lock = PYTHON_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let created = add_copies();
    let dir = scratch("ok");
    let out = dir.join("out");
    // The fake maturin: the copies must be gone while it runs, and the archive gets the three
    // licence files once each at its root.
    let stage = dir.join("stage/pyrmathsteam-0.1.2");
    let body = format!(
        "for n in LICENSE-MIT LICENSE-APACHE NOTICE; do\n\
         [ ! -e \"$n\" ] || {{ echo \"copy still present: $n\" >&2; exit 3; }}\n\
         done\n\
         mkdir -p '{stage}' \n\
         for n in LICENSE-MIT LICENSE-APACHE NOTICE; do cp '{root}'/\"$n\" '{stage}'/; done\n\
         mkdir -p \"$3\"\n\
         tar -czf \"$3/pyrmathsteam-0.1.2.tar.gz\" -C '{parent}' pyrmathsteam-0.1.2\n",
        stage = stage.display(),
        root = root().display(),
        parent = dir.join("stage").display(),
    );
    let maturin = fake_maturin(&dir, "ok.sh", &body);
    let result = run_script(&out, &maturin);
    let restored = LICENCES
        .iter()
        .all(|n| root().join("python").join(n).exists());
    remove_copies(&created);
    assert!(
        result.status.success(),
        "script failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(restored, "licence copies are not back in python/");
    let archive = out.join("pyrmathsteam-0.1.2.tar.gz");
    let listing = Command::new("tar")
        .arg("-tzf")
        .arg(&archive)
        .output()
        .expect("list archive");
    let names = String::from_utf8_lossy(&listing.stdout).to_string();
    for name in LICENCES {
        let entry = format!("pyrmathsteam-0.1.2/{name}");
        assert_eq!(
            names.lines().filter(|line| *line == entry).count(),
            1,
            "archive should have {entry} once"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn script_restores_copies_after_a_failed_build() {
    let _lock = PYTHON_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let created = add_copies();
    let dir = scratch("fail");
    let maturin = fake_maturin(&dir, "fail.sh", "exit 1");
    let result = run_script(&dir.join("out"), &maturin);
    let restored = LICENCES
        .iter()
        .all(|n| root().join("python").join(n).exists());
    remove_copies(&created);
    assert!(!result.status.success(), "a failed build must fail the script");
    assert!(restored, "licence copies are not back after a failed build");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn no_workflow_runs_maturin_sdist_directly() {
    let dir = root().join(".github/workflows");
    let mut offenders = Vec::new();
    for entry in fs::read_dir(&dir).expect("workflow folder").flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "yml") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("read workflow");
        for (number, line) in text.lines().enumerate() {
            if line.contains("maturin sdist") && !line.contains("build_sdist.sh") {
                offenders.push(format!("{}:{}", path.display(), number + 1));
            }
        }
    }
    assert!(offenders.is_empty(), "direct maturin sdist: {offenders:?}");
}
