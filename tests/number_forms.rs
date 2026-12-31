//! The assigned number-form lists and their generated examples are complete.
use std::path::Path;
use std::process::Command;

#[test]
fn lists_have_no_unresolved_cells_and_match_generated_code() {
    // Given completed lists, when the generator checks them, then no form or example is unresolved.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() || !root.join("docs/number-forms").is_dir() {
        println!("number-form list check skipped in the unpacked crate");
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .expect("run number-form check");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
