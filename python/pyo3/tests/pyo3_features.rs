//! The pyo3 package and its error classes, by the scenarios of the work packet.
//! Features `pyo3_package` and `pyo3_errors`.
//! The build puts `pyrmsteam/` (the ctypes package and the compiled `_native_pyo3`) in
//! `target/pyo3-dev/site/`, and builds the release C library that the ctypes layer loads.

use std::env::consts::{DLL_PREFIX as PRE, DLL_SUFFIX as SUF};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// Runs a command in the repository root; the test fails unless it succeeds.
fn run(cmd: &mut Command) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = cmd.current_dir(root).output().expect("command starts");
    let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{text}");
}

/// Builds the module in development mode once, and returns the `site` folder for `PYTHONPATH`.
fn site() -> &'static Path {
    static SITE: OnceLock<PathBuf> = OnceLock::new();
    SITE.get_or_init(|| {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let pyo3 = "--manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3-dev";
        for extra in [pyo3, "--release -p ricemath-steam-capi"] {
            let mut cmd = Command::new(&cargo);
            cmd.args("build --offline --locked -j 2".split(' '))
                .args(extra.split(' '));
            run(cmd.env_remove("CARGO_TARGET_DIR"));
        }
        let dev = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/pyo3-dev");
        let package = dev.join("site/pyrmsteam");
        fs::create_dir_all(&package).expect("site folder");
        for entry in fs::read_dir(dev.join("../../python/pyrmsteam")).expect("package folder") {
            let path = entry.expect("entry").path();
            if path.is_file() {
                fs::copy(&path, package.join(path.file_name().expect("name"))).expect("copy");
            }
        }
        let ext = if cfg!(windows) { "pyd" } else { "abi3.so" };
        let built = dev.join(format!("debug/{PRE}_native_pyo3{SUF}"));
        fs::copy(built, package.join(format!("_native_pyo3.{ext}"))).expect("copy");
        dev.join("site")
    })
}

/// Runs `python3 -c code` in the repository root with the development build on `PYTHONPATH`
/// and the release C library in `RICEMATH_STEAM_LIB`.
fn python(code: &str) {
    let lib = site().join(format!("../../release/{PRE}ricemath_steam_capi{SUF}"));
    let mut cmd = Command::new("python3");
    cmd.args(["-c", code])
        .env("PYTHONPATH", site())
        .env("RICEMATH_STEAM_LIB", lib);
    run(cmd.env("PYTHONDONTWRITEBYTECODE", "1"));
}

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
"#,
    );
}

/// Python helper of both scenarios: the error that the ctypes layer raises for a C status.
const COMMON: &str = r"
import pyrmsteam._errors as c
import pyrmsteam._native_pyo3 as n
from pyrmsteam._native import Detail

def ctypes_error(code, field, reason, values=(0, 0, 0, 0, 0.0, 0.0)):
    s, e, f, i, ev, fv = values
    d = Detail(code=code, set=s, expected=e, found=f, index=i, expected_value=ev,
               found_value=fv, field=field.encode(), reason=reason.encode())
    try:
        c.check(code, d)
    except c.SteamError as err:
        return err
    raise AssertionError(code)

def same(a, b):
    assert type(a).__name__ == type(b).__name__ and str(a) == str(b), (a, b)
    assert vars(a) == vars(b), (vars(a), vars(b))
";

/// Scenario 'error classes match the ctypes layer'.
#[test]
fn error_classes_match_the_ctypes_layer() {
    python(&format!(
        r#"{COMMON}
names = sorted(k for k, v in vars(c).items() if isinstance(v, type) and issubclass(v, c.SteamError))
assert len(names) == 7, names
for name in names:
    a, b = getattr(c, name), getattr(n, name)
    assert [x.__name__ for x in a.__mro__] == [x.__name__ for x in b.__mro__], name
assert {{k: v.__name__ for k, v in c.KINDS.items()}} == {{k: v.__name__ for k, v in n.KINDS.items()}}
for status in (1, 2, 3, 4, 5, 6, 7, 0x102, 0x301, 0x7f05):
    cls = n.KINDS.get(status & 255, n.UnknownError)
    same(ctypes_error(status, "p", "why", (31, 3, 4, 5, 1.5, -2.5)), cls(status, "p", "why", (31, 3, 4, 5, 1.5, -2.5)))
    same(ctypes_error(status, "", "r"), cls(status, "", "r"))
"#
    ));
}

/// Scenario 'each status maps to the same class': a core error through the pyo3 mapping gives
/// the class, fields and message that the ctypes layer gives for the C status of that error.
#[test]
fn each_status_maps_to_the_same_class() {
    python(&format!(
        r"{COMMON}
seen = set()
for status, field, reason, b in n._samples():
    assert type(b) is n.KINDS.get(status & 255, n.UnknownError), status
    same(ctypes_error(status, field, reason), b)
    seen.add(status)
assert {{1, 2, 3}} <= {{s & 255 for s in seen}}, seen
assert any(s >= 256 for s in seen) and any(s < 256 for s in seen), seen
"
    ));
}
