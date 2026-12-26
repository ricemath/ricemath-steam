//! The Python examples of docs/guide/bulk-data.md run and print what the guide shows.

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::process::Command;

    #[test]
    fn guide_examples_print_what_the_guide_shows() {
        // Given the guide and the C library of this build, when its Python examples run, then each prints the shown text.
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let found = ["release", "debug"]
            .iter()
            .map(|d| {
                root.join("target")
                    .join(d)
                    .join("libricemath_steam_capi.so")
            })
            .find(|p| p.is_file());
        let Some(lib) = found else {
            eprintln!("skipped: libricemath_steam_capi.so is not built");
            return;
        };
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
