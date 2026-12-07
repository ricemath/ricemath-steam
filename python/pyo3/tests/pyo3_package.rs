//! The pyo3 package: workspace exclusion, the manifest, the compiled module and the file set.
//! Scenario names are those of the work packet (feature `pyo3_package`).

mod support;

use std::fs;
use std::process::Command;

use support::{python, root, run};

/// Scenario 'pyo3 package is excluded from the root workspace'.
#[test]
fn pyo3_package_is_excluded_from_the_root_workspace() {
    let root = root();
    let out = run(
        Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
            .current_dir(&root)
            .args([
                "metadata",
                "--no-deps",
                "--offline",
                "--format-version",
                "1",
            ]),
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let meta = String::from_utf8_lossy(&out.stdout);
    assert!(
        meta.contains("ricemath-steam-capi"),
        "metadata lists the members"
    );
    assert!(
        !meta.contains("pyrmsteam-native-pyo3"),
        "python/pyo3 is a member"
    );
    let text = fs::read_to_string(root.join("Cargo.toml")).expect("root manifest");
    let workspace = text.split("\n[workspace]\n").nth(1).expect("[workspace]");
    let table = workspace.split("\n[").next().unwrap_or_default();
    assert!(
        table.lines().any(|l| l == r#"exclude = ["python/pyo3"]"#),
        "{table}"
    );
}

/// Scenario 'pyo3 manifest is pinned and linted'.
#[test]
fn pyo3_manifest_is_pinned_and_linted() {
    let root = root();
    let code = format!(
        r#"
import tomllib
top = tomllib.load(open({top:?}, "rb"))
pkg = tomllib.load(open({pkg:?}, "rb"))
assert pkg["lib"]["crate-type"] == ["cdylib"], pkg["lib"]
dep = pkg["dependencies"]["pyo3"]
assert dep["version"].startswith("=") and dep["version"].count(".") == 2, dep
assert sorted(dep["features"]) == ["abi3-py311", "extension-module"], dep
assert pkg["lints"] == {{"workspace": True}}, pkg["lints"]
assert pkg["workspace"]["lints"] == top["workspace"]["lints"]
names = [*pkg.get("dependencies", {{}}), *pkg.get("dev-dependencies", {{}})]
assert not any("numpy" in n for n in names), names
print("ok")
"#,
        top = root.join("Cargo.toml").display().to_string(),
        pkg = root.join("python/pyo3/Cargo.toml").display().to_string(),
    );
    assert_eq!(python(&code).trim(), "ok");
}

/// Scenario 'compiled module imports'.
#[test]
fn compiled_module_imports() {
    let code = r#"
import importlib.machinery as m
import pyrmsteam._native_pyo3 as n
assert isinstance(n.__loader__, m.ExtensionFileLoader), n.__loader__
assert n.__file__.endswith(tuple(m.EXTENSION_SUFFIXES)), n.__file__
assert n.__name__ == "pyrmsteam._native_pyo3", n.__name__
print("ok")
"#;
    assert_eq!(python(code).trim(), "ok");
}

fn git(args: &[&str]) -> String {
    let out = run(Command::new("git").current_dir(root()).args(args));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Scenario 'file set is kept': the base is the parent of the commit that added the package.
#[test]
fn file_set_is_kept() {
    let added = git(&[
        "log",
        "--diff-filter=A",
        "--format=%H",
        "--",
        "python/pyo3/Cargo.toml",
    ]);
    if let Some(first) = added.lines().last() {
        let changed = git(&["diff", "--name-only", &format!("{first}^")]);
        for path in changed.lines() {
            assert!(
                !["src/", "capi/", "wasm/", "tests/fixtures/", "tools/oracle/"]
                    .iter()
                    .any(|p| path.starts_with(p)),
                "changed outside the file set: {path}"
            );
        }
    }
    for entry in fs::read_dir(root().join("python/pyo3/src")).expect("src") {
        let path = entry.expect("entry").path();
        if !path.is_file() {
            continue;
        }
        let text = fs::read_to_string(&path).expect("source");
        let bad = text.match_indices("unsafe").any(|(i, _)| {
            !text
                .get(i + 6..)
                .and_then(|t| t.chars().next())
                .is_some_and(|c| c == '_' || c.is_alphanumeric())
        });
        assert!(!bad, "unsafe in {}", path.display());
    }
}
