//! The Python examples of docs/guide/bulk-data.md run and print what the guide shows.

#[cfg(test)]
#[path = "support/library.rs"]
mod library;

#[cfg(test)]
mod tests {
    use super::library::library;
    use std::path::PathBuf;
    use std::process::Command;

    #[test]
    fn guide_examples_print_what_the_guide_shows() {
        // Given the guide and the C library of this build, when its Python examples run, then each prints the shown text.
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let lib = library(&root, "libricemath_steam_capi.so").unwrap();
        let done = Command::new("python3")
            .args(["tools/check_bulk_docs.py", "--examples"])
            .current_dir(&root)
            .env("PYTHONPATH", root.join("python"))
            .env("RICEMATH_STEAM_LIB", &lib)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&done.stdout);
        assert!(done.status.success(), "{text}");
    }
}
