//! The pyo3 package: workspace exclusion, the manifest, the compiled module and the file set.
//! Scenario names are those of the work packet (feature `pyo3_package`).

mod support;

use support::python;

/// Scenario 'pyo3 package is excluded from the root workspace'.
#[test]
fn pyo3_package_is_excluded_from_the_root_workspace() {
    python(
        r#"
import os, re, subprocess
cmd = [os.environ.get("CARGO", "cargo"), "metadata", "--no-deps", "--offline", "--format-version", "1"]
meta = subprocess.run(cmd, check=True, capture_output=True, text=True).stdout
assert "ricemath-steam-capi" in meta and "pyrmsteam-native-pyo3" not in meta
table = open("Cargo.toml").read().split("\n[workspace]\n")[1].split("\n[")[0]
assert 'exclude = ["python/pyo3"]' in table.splitlines(), table
print("ok")
"#,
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
    python(
        r#"
import pathlib, re, subprocess
git = lambda *a: subprocess.run(["git", *a], check=True, capture_output=True, text=True).stdout
added = git("log", "--diff-filter=A", "--format=%H", "--", "python/pyo3/Cargo.toml").split()
changed = git("diff", "--name-only", added[-1] + "^").split() if added else []
kept = ("src/", "capi/", "wasm/", "tests/fixtures/", "tools/oracle/")
assert not [p for p in changed if p.startswith(kept)], changed
sources = [*pathlib.Path("python/pyo3/src").glob("*.rs"), *pathlib.Path("python/pyo3/src").glob("*.py")]
assert sources and not [p for p in sources if re.search(r"\bunsafe\b(?!_)", p.read_text())]
print("ok")
"#,
    );
}
