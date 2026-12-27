//! Linux check: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! keeps only the short name in NEEDED.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), String>;

const SHORT: &str = "libricemath_steam_capi.so";

fn readelf_dynamic(path: &Path) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|e| format!("readelf runs: {e}"))?;
    if !out.status.success() {
        return Err(format!("readelf -d failed on {}", path.display()));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("readelf output is UTF-8: {e}"))
}

fn shared_library() -> Result<PathBuf, String> {
    // The cdylib is not always in the test profile folder, so build the package once when it is missing.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let target =
        std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from);
    let lib = target.join("debug").join(SHORT);
    if !lib.is_file() {
        let status = Command::new(env!("CARGO"))
            .args([
                "build",
                "--offline",
                "--locked",
                "-j",
                "2",
                "-p",
                "ricemath-steam-capi",
            ])
            .current_dir(&root)
            .status()
            .map_err(|e| format!("cargo build runs: {e}"))?;
        if !status.success() {
            return Err("cargo build of the C library failed".to_string());
        }
    }
    if !lib.is_file() {
        return Err(format!("shared library missing: {}", lib.display()));
    }
    Ok(lib)
}

fn soname_of(dynamic: &str) -> Option<String> {
    dynamic.lines().find_map(|line| {
        let rest = line.split("Library soname: [").nth(1)?;
        Some(rest.split(']').next()?.to_string())
    })
}

fn needed_of(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| {
            let rest = line.split("Shared library: [").nth(1)?;
            Some(rest.split(']').next()?.to_string())
        })
        .collect()
}

#[test]
fn shared_library_has_soname_short_name() -> TestResult {
    let lib = shared_library()?;
    let dynamic = readelf_dynamic(&lib)?;
    let soname = soname_of(&dynamic);
    if soname.as_deref() == Some(SHORT) {
        Ok(())
    } else {
        Err(format!("SONAME is {soname:?}, expected {SHORT}"))
    }
}

#[test]
fn program_linked_with_full_path_needs_only_short_name() -> TestResult {
    let lib = shared_library()?;
    let dir = std::env::temp_dir().join(format!("soname-link-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("temp folder: {e}"))?;
    let src = dir.join("main.c");
    let exe = dir.join("main");
    std::fs::write(
        &src,
        "const char *rm_steam_version(void);\nint main(void) { return rm_steam_version() == 0; }\n",
    )
    .map_err(|e| format!("write source: {e}"))?;
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&src)
        .arg(&lib)
        .arg("-Wl,-rpath,/nonexistent-build-folder")
        .arg("-o")
        .arg(&exe)
        .status()
        .map_err(|e| format!("cc runs: {e}"))?;
    if !status.success() {
        return Err("cc failed".to_string());
    }
    let dynamic = readelf_dynamic(&exe);
    let _ = std::fs::remove_dir_all(&dir);
    let needed = needed_of(&dynamic?);
    if !needed.iter().any(|n| n == SHORT) {
        return Err(format!("NEEDED is {needed:?}"));
    }
    if needed.iter().any(|n| n.contains('/')) {
        return Err(format!("NEEDED has a path: {needed:?}"));
    }
    Ok(())
}
