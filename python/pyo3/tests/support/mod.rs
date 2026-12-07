//! Shared helpers of the pyo3 tests: the development build of the module and the python3 runner.
//! The build puts `pyrmsteam/` (the ctypes package and the compiled `_native_pyo3`) in
//! `target/pyo3-dev/site/`, and builds the release C library that the ctypes layer loads.

use std::env::consts::{DLL_PREFIX as PRE, DLL_SUFFIX as SUF};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// Runs a command in the repository root; the test fails unless it succeeds and prints `ok`
/// (`ok` is not needed if `quiet`).
fn run(cmd: &mut Command, quiet: bool) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = cmd.current_dir(root).output().expect("command starts");
    let text = String::from_utf8_lossy(&out.stdout);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success() && (quiet || text.trim() == "ok"),
        "{text}\n{err}"
    );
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
            run(cmd.env_remove("CARGO_TARGET_DIR"), true);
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
        let name = if cfg!(windows) {
            "_native_pyo3.pyd"
        } else {
            "_native_pyo3.abi3.so"
        };
        let built = dev.join(format!("debug/{PRE}_native_pyo3{SUF}"));
        fs::copy(built, package.join(name)).expect("copy");
        dev.join("site")
    })
}

/// Runs `python3 -c code` in the repository root with the development build on `PYTHONPATH`
/// and the release C library in `RICEMATH_STEAM_LIB`; the code prints `ok` when it passes.
pub(crate) fn python(code: &str) {
    let lib = site().join(format!("../../release/{PRE}ricemath_steam_capi{SUF}"));
    let mut cmd = Command::new("python3");
    cmd.args(["-c", code])
        .env("PYTHONPATH", site())
        .env("RICEMATH_STEAM_LIB", lib);
    run(cmd.env("PYTHONDONTWRITEBYTECODE", "1"), false);
}
