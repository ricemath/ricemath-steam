//! Shared helpers of the pyo3 tests: the development build of the module and the python3 runner.
//! The build puts `pyrmsteam/` (the ctypes package and the compiled `_native_pyo3`) in
//! `target/pyo3-dev/site/`, and builds the release C library that the ctypes layer loads.

use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// The repository root.
pub(crate) fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Runs a command in the repository root and returns its stdout; the test fails if it fails.
pub(crate) fn sh(program: &str, args: &[&str]) -> String {
    let out = Command::new(program)
        .current_dir(root())
        .args(args)
        .env_remove("CARGO_TARGET_DIR")
        .output();
    let out = out.expect("command starts");
    assert!(
        out.status.success(),
        "{program} failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The cargo of the test run.
pub(crate) fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".into())
}

/// Builds the module in development mode once, and returns the `site` folder for `PYTHONPATH`.
fn site() -> &'static Path {
    static SITE: OnceLock<PathBuf> = OnceLock::new();
    SITE.get_or_init(|| {
        let common = ["build", "--offline", "--locked", "-j", "2"];
        sh(
            &cargo(),
            &[
                &common[..],
                &[
                    "--manifest-path",
                    "python/pyo3/Cargo.toml",
                    "--target-dir",
                    "target/pyo3-dev",
                ],
            ]
            .concat(),
        );
        sh(
            &cargo(),
            &[&common[..], &["--release", "-p", "ricemath-steam-capi"]].concat(),
        );
        let dev = root().join("target/pyo3-dev");
        let package = dev.join("site/pyrmsteam");
        fs::create_dir_all(&package).expect("site folder");
        for entry in fs::read_dir(root().join("python/pyrmsteam")).expect("package folder") {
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
        fs::copy(
            dev.join(format!("debug/{DLL_PREFIX}_native_pyo3{DLL_SUFFIX}")),
            package.join(name),
        )
        .expect("copy module");
        dev.join("site")
    })
}

/// Runs `python3 -c code` with the development build on `PYTHONPATH` and the release C library
/// in `RICEMATH_STEAM_LIB`; the test fails unless python3 succeeds and prints `ok`.
pub(crate) fn python(code: &str) {
    let lib = root().join(format!(
        "target/release/{DLL_PREFIX}ricemath_steam_capi{DLL_SUFFIX}"
    ));
    let out = Command::new("python3")
        .current_dir(root())
        .arg("-c")
        .arg(code)
        .env("PYTHONPATH", site())
        .env("RICEMATH_STEAM_LIB", lib)
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output();
    let out = out.expect("python3 starts");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.trim() == "ok",
        "python3 failed:\n{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
