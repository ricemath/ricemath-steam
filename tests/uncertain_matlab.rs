//! MATLAB uncertain calls: structure of the gateway, the page and the scope document.
//! The MATLAB behaviour itself is tested by `matlab/tests/test_uncertain.m` in the gate.

const PAGE: &str = include_str!("../docs/matlab.md");
const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");
const GATEWAY: &str = include_str!("../matlab/src/mex_core.c");
const TABLE: &str = include_str!("../matlab/generated/ricemath_steam_mex_table.h");
const MATLAB_TEST: &str = include_str!("../matlab/tests/test_uncertain.m");
const GATE: &str = include_str!("../tools/gate.sh");

fn line_of(text: &str, needle: &str) -> usize {
    text.lines()
        .position(|line| line.contains(needle))
        .unwrap_or_else(|| panic!("missing: {needle}"))
}

/// Text of a joined file: made at run time, because a fresh clone has only the parts.
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn plain_path_comes_first_and_the_struct_path_only_for_structs() {
    // Given the gateway, when no argument is a struct, then the plain evaluation runs unchanged.
    let hook = line_of(GATEWAY, "has_struct(&rmx_table[i]");
    let plain = line_of(GATEWAY, "plhs[0] = evaluate(&rmx_table[i]");
    assert!(hook < plain);
    assert!(GATEWAY.contains("!is_number(args[j]) && mxIsStruct(args[j])"));
    assert!(TABLE.contains("rmp_state_pt"));
    assert!(TABLE.contains("{\"region_of\", 2, 1, 0, rmx_region_of, NULL"));
}

#[test]
fn errors_name_std_dev_and_the_array_of_structs() {
    // Given a bad std_dev or an array of structs, when a call runs, then the message names std_dev.
    assert!(GATEWAY.contains("negative, infinite or NaN"));
    assert!(GATEWAY.contains("invalid_std_dev"));
    assert!(GATEWAY.contains("an array of structs is not supported"));
}

#[test]
fn notes_become_warning_and_unavailable() {
    // Given the notes of the C library, when decoded, then near_limit warns and unavailable maps.
    assert!(GATEWAY.contains("ricemath:steam:near_limit"));
    assert!(GATEWAY.contains("RM_STEAM_NOTE_UNAVAILABLE"));
    assert!(GATEWAY.contains("unavailable: %s"));
    assert!(MATLAB_TEST.contains("reference.tsv"));
    assert!(MATLAB_TEST.contains("JUMP"));
    assert!(MATLAB_TEST.contains("CORNER"));
}

#[test]
fn page_shows_plain_first_then_both_calls_with_the_independence_statement() {
    // Given docs/matlab.md, when read, then the plain call comes first, the uncertainty follows.
    let quick = line_of(PAGE, "## Quick start");
    let section = line_of(PAGE, "## Numbers with an uncertainty");
    assert!(quick < section);
    assert!(
        !PAGE
            .lines()
            .take(section)
            .any(|l| l.to_lowercase().contains("std_dev"))
    );
    let table = line_of(PAGE, "| Call | `r = ricemath.steam.state_pt(10, 500)`");
    let independent = line_of(PAGE, "The inputs count as independent.");
    assert!(independent > table && independent - table <= 3);
    assert!(PAGE.contains("Plain calls do not change."));
    assert!(PAGE.contains("`gradient`"));
    assert!(PAGE.contains("is a handle stored in a plain `double`"));
}

#[test]
fn scope_changelog_and_gate_record_the_matlab_status() {
    // Given the scope document, changelog and gate, when read, then each gives the MATLAB status.
    assert!(SCOPE.contains("## MATLAB status"));
    assert!(
        joined("CHANGELOG.md").contains("MATLAB: every in-scope function accepts a scalar struct")
    );
    assert!(GATE.contains("gen_mex.py --check"));
    assert!(GATE.contains("run_tests()"));
}
