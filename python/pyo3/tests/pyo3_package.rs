//! The pyo3 package: workspace exclusion, the manifest, the compiled module and the file set.
//! Scenario names are those of the work packet (feature `pyo3_package`).

mod support;

use support::{cargo, python, root, sh};

/// Scenario 'pyo3 package is excluded from the root workspace'.
#[test]
fn pyo3_package_is_excluded_from_the_root_workspace() {
    let meta = sh(
        &cargo(),
        &[
            "metadata",
            "--no-deps",
            "--offline",
            "--format-version",
            "1",
        ],
    );
    assert!(meta.contains("ricemath-steam-capi") && !meta.contains("pyrmsteam-native-pyo3"));
    let text = std::fs::read_to_string(root().join("Cargo.toml")).expect("root manifest");
    let table = text
        .split("\n[workspace]\n")
        .nth(1)
        .expect("[workspace]")
        .split("\n[")
        .next();
    assert!(
        table
            .unwrap_or_default()
            .lines()
            .any(|l| l == r#"exclude = ["python/pyo3"]"#)
    );
}

/// Scenario 'pyo3 manifest is pinned and linted'.
#[test]
fn pyo3_manifest_is_pinned_and_linted() {
    python(
        r#"
import tomllib
top, pkg = (tomllib.load(open(p, "rb")) for p in ("Cargo.toml", "python/pyo3/Cargo.toml"))
assert pkg["lib"]["crate-type"] == ["cdylib"], pkg["lib"]
dep = pkg["dependencies"]["pyo3"]
assert dep["version"].startswith("=") and dep["version"].count(".") == 2, dep
assert sorted(dep["features"]) == ["abi3-py311", "extension-module"], dep
assert pkg["lints"] == {"workspace": True} and pkg["workspace"]["lints"] == top["workspace"]["lints"]
assert not any("numpy" in n for n in [*pkg["dependencies"], *pkg.get("dev-dependencies", {})])
print("ok")
"#,
    );
}

/// Scenario 'compiled module imports'.
#[test]
fn compiled_module_imports() {
    python(
        r#"
import importlib.machinery as m
import pyrmsteam._native_pyo3 as n
assert isinstance(n.__loader__, m.ExtensionFileLoader), n.__loader__
assert n.__file__.endswith(tuple(m.EXTENSION_SUFFIXES)) and n.__name__ == "pyrmsteam._native_pyo3"
print("ok")
"#,
    );
}

/// Scenario 'file set is kept': the base is the parent of the commit that added the package.
#[test]
fn file_set_is_kept() {
    let added = sh(
        "git",
        &[
            "log",
            "--diff-filter=A",
            "--format=%H",
            "--",
            "python/pyo3/Cargo.toml",
        ],
    );
    if let Some(first) = added.lines().last() {
        for path in sh("git", &["diff", "--name-only", &format!("{first}^")]).lines() {
            let kept = ["src/", "capi/", "wasm/", "tests/fixtures/", "tools/oracle/"];
            assert!(
                !kept.iter().any(|p| path.starts_with(p)),
                "changed outside the file set: {path}"
            );
        }
    }
    python(
        r#"
import pathlib, re
assert not [p for p in pathlib.Path("python/pyo3/src").iterdir() if re.search(r"\bunsafe\b(?!_)", p.read_text())]
print("ok")
"#,
    );
}
