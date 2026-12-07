//! Shared helpers of the pyo3 tests: the development build of the module and the python3 runner.
//!
//! The development build puts `pyrmsteam/` (the Python files of the ctypes package and the
//! compiled module `_native_pyo3`) in `target/pyo3-dev/site/` of the repository root, and builds
//! the release C library that the ctypes layer loads.

use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

/// The repository root.
pub(crate) fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Runs a command and returns its output; the test fails if it cannot start.
pub(crate) fn run(cmd: &mut Command) -> Output {
    cmd.output().expect("command starts")
}

fn cargo() -> Command {
    let mut cmd = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cmd.env_remove("CARGO_TARGET_DIR");
    cmd
}

fn build_ok(cmd: &mut Command) {
    let out = run(cmd);
    assert!(
        out.status.success(),
        "build failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Builds the module in development mode once, and returns the `site` folder to put on
/// `PYTHONPATH`.
pub(crate) fn site() -> &'static Path {
    static SITE: OnceLock<PathBuf> = OnceLock::new();
    SITE.get_or_init(|| {
        let root = root();
        let dev = root.join("target/pyo3-dev");
        build_ok(
            cargo()
                .current_dir(&root)
                .args([
                    "build",
                    "--offline",
                    "--locked",
                    "-j",
                    "2",
                    "--manifest-path",
                ])
                .arg(root.join("python/pyo3/Cargo.toml"))
                .arg("--target-dir")
                .arg(&dev),
        );
        build_ok(cargo().current_dir(&root).args([
            "build",
            "--offline",
            "--locked",
            "-j",
            "2",
            "--release",
            "-p",
            "ricemath-steam-capi",
        ]));
        let package = dev.join("site/pyrmsteam");
        fs::create_dir_all(&package).expect("site folder");
        for entry in fs::read_dir(root.join("python/pyrmsteam")).expect("package folder") {
            let path = entry.expect("entry").path();
            if path.is_file() {
                fs::copy(&path, package.join(path.file_name().expect("name"))).expect("copy");
            }
        }
        let built = dev.join(format!("debug/{DLL_PREFIX}_native_pyo3{DLL_SUFFIX}"));
        let name = if cfg!(windows) {
            "_native_pyo3.pyd"
        } else {
            "_native_pyo3.abi3.so"
        };
        fs::copy(built, package.join(name)).expect("copy module");
        dev.join("site")
    })
}

/// Runs `python3 -c code` with the development build on `PYTHONPATH` and the release C library
/// in `RICEMATH_STEAM_LIB`; returns stdout, and fails the test if python3 fails.
pub(crate) fn python(code: &str) -> String {
    let lib = root().join(format!(
        "target/release/{DLL_PREFIX}ricemath_steam_capi{DLL_SUFFIX}"
    ));
    let out = run(Command::new("python3")
        .arg("-c")
        .arg(code)
        .env("PYTHONPATH", site())
        .env("RICEMATH_STEAM_LIB", lib)
        .env("PYTHONDONTWRITEBYTECODE", "1"));
    assert!(
        out.status.success(),
        "python3 failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}
