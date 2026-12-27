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
    // The test binary lives in target/<profile>/deps/; the cdylib is in target/<profile>/.
    let exe = std::env::current_exe().expect("test binary path");
    let profile = exe
        .parent()
        .and_then(Path::parent)
        .expect("target profile folder");
    let lib = profile.join(SHORT);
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
    std::fs::write(&src, "int main(void) { return 0; }\n").expect("write source");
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
