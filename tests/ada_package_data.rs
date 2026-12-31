//! The Ada package file has its final author fields, and the Go module has its final name.
//! The files are read at run time. When the folder is not there (the unpacked crate file),
//! the test prints a message and passes.

use std::fs;
use std::path::Path;

fn read_or_skip(root: &Path, rel: &str) -> Option<String> {
    let folder = rel.split('/').next().unwrap_or(rel);
    if !root.join(folder).is_dir() {
        eprintln!("SKIPPED: folder {folder}/ is not in this copy of the repository");
        return None;
    }
    let text = fs::read_to_string(root.join(rel))
        .unwrap_or_else(|e| panic!("{rel} is missing or unreadable: {e}"));
    Some(text)
}

#[test]
fn ada_alire_toml_has_final_author_fields() {
    // Given ada/alire.toml, when its author fields are read, then they are exactly the final values.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(text) = read_or_skip(root, "ada/alire.toml") else {
        return;
    };
    assert!(
        text.lines().any(|l| l == r#"authors = ["Kevin J. Rice"]"#),
        "authors line is wrong in ada/alire.toml"
    );
    assert!(
        text.lines()
            .any(|l| l == r#"maintainers = ["Kevin J. Rice <info@ricemath.com>"]"#),
        "maintainers line is wrong in ada/alire.toml"
    );
    assert!(
        !text.contains("maintainers-logins"),
        "maintainers-logins must not be set in ada/alire.toml"
    );
}

#[test]
fn go_module_has_final_name() {
    // Given go/go.mod, when its module line is read, then it is ricemath.com/steam.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(text) = read_or_skip(root, "go/go.mod") else {
        return;
    };
    assert!(
        text.lines().any(|l| l == "module ricemath.com/steam"),
        "module line is wrong in go/go.mod"
    );
}
