//! Helpers for integration tests that need the built C library.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) fn library(root: &Path, name: &str) -> io::Result<PathBuf> {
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
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "C library build failed:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    let lib = target.join("release").join(name);
    if !lib.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("C library is missing: {}", lib.display()),
        ));
    }
    Ok(lib)
}
