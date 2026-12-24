//! COBOL binding: builds `cobol/examples/uncertain.cob` and the four-function test against the
//! release C library with cobc and runs them. The example compares the -U calls with
//! `tests/data/uncertain_reference.tsv` (value bits equal to the plain call, `std_dev`, gradient),
//! and checks the bad `std_dev` errors, the `near_limit` note, the outside-range error and the note
//! text call. The programs from before the change (`cobol/tests/four.cob`) must still pass.

use std::process::Command;

#[test]
fn cobol_programs_build_and_pass() {
    let root = env!("CARGO_MANIFEST_DIR");
    let output = Command::new("bash")
        .arg(format!("{root}/tools/cobol_check.sh"))
        .current_dir(root)
        .output()
        .expect("bash runs tools/cobol_check.sh");
    let text = String::from_utf8_lossy(&output.stdout);
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{text}\n{errors}");
    assert!(text.contains("COBOL uncertain ok"), "{text}");
    assert!(text.contains("near_limit:"), "{text}");
    assert!(text.contains("COBOL four functions ok"), "{text}");
}
