//! Helpers for integration tests that need the built C library.

use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) fn library(root: &Path, name: &str) -> PathBuf {
    let target = root.join("target/capi-tests");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let output = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-steam-capi",
            "--target-dir",
        ])
        .arg(&target)
        .current_dir(root)
        .env_remove("CARGO_BUILD_TARGET")
        .output()
        .unwrap_or_else(|error| panic!("failed to start cargo build: {error}"));
    assert!(
        output.status.success(),
        "C library build failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let lib = target.join("release").join(name);
    assert!(lib.is_file(), "C library is missing: {}", lib.display());
    lib
}
