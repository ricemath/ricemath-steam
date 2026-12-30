//! The bulk documents against the code (row STEAM-BULK-1-ARRAY-CALLS-RS-C-PYTHON-3).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Text of a joined file: made at run time, because a fresh clone has only the parts.
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// A copy of the files that the check reads, in a fresh folder of the target directory.
fn copy_tree(name: &str) -> PathBuf {
    let dest = root().join("target").join("bulk_docs_tests").join(name);
    let _ = fs::remove_dir_all(&dest);
    for dir in [
        "src",
        "spec",
        "capi/include",
        "python/pyrmathsteam",
        "docs/pages",
    ] {
        copy_dir(&root().join(dir), &dest.join(dir));
    }
    for file in [
        "docs/bulk-facts.json",
        "docs/guide/bulk-data.md",
        "r/R/steam.R",
        "r/README.md",
        "matlab/src/ricemath_steam_bulk.m",
        "docs/matlab.md",
        "fortran/src/ricemath_steam.f90",
        "fortran/README.md",
        "go/cgo/bulk.go",
        "wasm/js/steam.js",
        "java/src/main/java/com/ricemath/steam/Steam.java",
        "csharp/src/Bulk.cs",
        "java/README.md",
        "csharp/README.md",
        "docs/go.md",
        "docs/wasm.md",
        "docs/benchmarks.md",
        "docs/missing-citations.txt",
        "docs/c-api.md",
        "docs/python.md",
        "README.md",
        "python/README.md",
        "CHANGELOG.md",
    ] {
        fs::create_dir_all(dest.join(file).parent().unwrap()).unwrap();
        if matches!(file, "CHANGELOG.md" | "docs/missing-citations.txt") {
            fs::write(dest.join(file), joined(file)).unwrap();
        } else {
            fs::copy(root().join(file), dest.join(file)).unwrap();
        }
    }
    dest
}

fn run_check(tree: &Path) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_bulk_docs.py"))
        .arg(tree)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn documents_agree_with_the_code() {
    // Given the repository, when the check of the bulk documents runs, then it finds no fault.
    let (ok, text) = run_check(&root());
    assert!(ok, "{text}");
}

#[test]
fn facts_with_a_wrong_count_or_language_fail() {
    // Given a copy whose bulk-facts.json has a wrong count, when the check runs, then it fails.
    let tree = copy_tree("facts");
    let path = tree.join("docs/bulk-facts.json");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text.replace("45", "44")).unwrap();
    let (ok, out) = run_check(&tree);
    assert!(!ok && out.contains("functions_with_bulk_call"), "{out}");
    fs::write(&path, text.replace("\"c\", ", "")).unwrap();
    let (ok, out) = run_check(&tree);
    assert!(!ok && out.contains("languages"), "{out}");
}

#[test]
fn a_new_fitting_function_that_is_not_in_the_table_is_named() {
    // Given a copy with a new public function that fits the table, when the check runs, then it names it.
    let tree = copy_tree("newfn");
    let path = tree.join("src/b23.rs");
    let mut text = fs::read_to_string(&path).unwrap();
    text.push_str("\npub fn brand_new_probe<T: Float>(t: T) -> Result<T, Error> {\n    Ok(t)\n}\n");
    fs::write(&path, text).unwrap();
    let (ok, out) = run_check(&tree);
    assert!(!ok && out.contains("brand_new_probe"), "{out}");
}

#[test]
fn a_changed_sources_line_fails() {
    // Given a copy whose Sources line differs from the spec, when the check runs, then it fails.
    let tree = copy_tree("sources");
    let path = tree.join("docs/pages/functions.md");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        text.replacen("**Sources:** IAPWS", "**Sources:** Other", 1),
    )
    .unwrap();
    let (ok, out) = run_check(&tree);
    assert!(!ok && out.contains("Sources line"), "{out}");
}
