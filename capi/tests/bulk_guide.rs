//! The Python examples of docs/guide/bulk-data.md run and print what the guide shows.

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::process::Command;

    #[test]
    fn guide_examples_print_what_the_guide_shows() {
        // Given the guide and the C library of this build, when its Python examples run, then each prints the shown text.
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let exe = std::env::current_exe().unwrap();
        let target = exe.parent().unwrap().parent().unwrap().to_path_buf();
        let lib = target.join("libricemath_steam_capi.so");
        if !lib.is_file() {
            eprintln!("skipped: {} is missing", lib.display());
            return;
        }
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
