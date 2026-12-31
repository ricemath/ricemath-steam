//! The Python statistics tests over the C library: `python/tests/test_bulk_stats.py`.

#[cfg(test)]
#[path = "support/library.rs"]
mod library;

#[cfg(test)]
mod tests {

    use super::library::library;
    use std::path::PathBuf;
    use std::process::Command;

    #[test]
    fn python_bulk_statistics_tests_pass_over_the_c_library() {
        // Given the C library of this build, when the Python statistics tests run, then they all pass.
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let lib = library(&root, "libricemath_steam_capi.so").unwrap();
        let have_pytest = Command::new("python3")
            .args(["-c", "import pytest"])
            .status()
            .is_ok_and(|s| s.success());
        if !have_pytest {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "MISSING TOOL: python3 with pytest"
            );
            eprintln!("skipped: python3 with pytest is missing");
            return;
        }
        let done = Command::new("python3")
            .args([
                "-m",
                "pytest",
                "-q",
                "-p",
                "no:cacheprovider",
                "tests/test_bulk_stats.py",
            ])
            .current_dir(root.join("python"))
            .env("RICEMATH_STEAM_LIB", &lib)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&done.stdout);
        assert!(done.status.success(), "{text}");
    }
}
