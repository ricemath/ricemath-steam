//! Fortran binding: builds `fortran/` against the release C library with gfortran and runs the
//! Fortran test programs (`fortran/test/*.f90`) and the example, which must compile unchanged.
//! The programs check: the generic names resolve plain calls to the plain procedures with the
//! same bits, the reference table `tests/data/uncertain_reference.tsv`, the correlation
//! argument, the `std_dev` errors, the `near_limit` note and the note text function.

use std::process::Command;
#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

#[cfg(unix)]
#[test]
fn fortran_programs_build_and_pass() {
    if !tool_present("bash", "--version") {
        return;
    }
    if !tool_present("gfortran", "--version") {
        return;
    }
    let root = env!("CARGO_MANIFEST_DIR");
    let output = Command::new("bash")
        .arg(format!("{root}/tools/fortran_check.sh"))
        .current_dir(root)
        .output()
        .expect("bash runs tools/fortran_check.sh");
    let text = String::from_utf8_lossy(&output.stdout);
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{text}\n{errors}");
    assert!(text.contains("uncertain ok"), "{text}");
    assert!(text.contains("errors ok"), "{text}");
}
