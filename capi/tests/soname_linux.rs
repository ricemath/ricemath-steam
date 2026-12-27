//! Linux check: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! keeps only the short name in NEEDED.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_steam_capi.so";

fn readelf_dynamic(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf runs");
    assert!(out.status.success(), "readelf -d failed on {}", path.display());
    String::from_utf8(out.stdout).expect("readelf output is UTF-8")
}

fn shared_library() -> PathBuf {
    // The cdylib is not always in the test profile folder, so build the package once when it is missing.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    let lib = target.join("debug").join(SHORT);
    if !lib.is_file() {
        let status = Command::new(env!("CARGO"))
            .args(["build", "--offline", "--locked", "-j", "2", "-p", "ricemath-steam-capi"])
            .current_dir(&root)
            .status()
            .expect("cargo build runs");
        assert!(status.success(), "cargo build of the C library failed");
    }
    assert!(lib.is_file(), "shared library missing: {}", lib.display());
    lib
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
fn shared_library_has_soname_short_name() {
    let lib = shared_library();
    let dynamic = readelf_dynamic(&lib);
    assert_eq!(soname_of(&dynamic).as_deref(), Some(SHORT));
}

#[test]
fn program_linked_with_full_path_needs_only_short_name() {
    let lib = shared_library();
    let dir = std::env::temp_dir().join(format!("soname-link-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp folder");
    let src = dir.join("main.c");
    let exe = dir.join("main");
    std::fs::write(&src, "const char *rm_steam_version(void);\nint main(void) { return rm_steam_version() == 0; }\n").expect("write source");
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&src)
        .arg(&lib)
        .arg("-Wl,-rpath,/nonexistent-build-folder")
        .arg("-o")
        .arg(&exe)
        .status()
        .expect("cc runs");
    assert!(status.success(), "cc failed");
    let needed = needed_of(&readelf_dynamic(&exe));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(needed.iter().any(|n| n == SHORT), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}
