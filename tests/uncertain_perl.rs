//! Perl uncertain calls: structure of the module, the page and the scope document.
//! The Perl behaviour itself is tested by `perl/t/05-uncertain.t` in the gate.

const PAGE: &str = include_str!("../docs/perl.md");
const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");
const STEAM: &str = include_str!("../perl/lib/Math/RiceMath/Steam.pm");
const UNCERTAIN: &str = include_str!("../perl/lib/Math/RiceMath/Steam/Uncertain.pm");
const PERL_TEST: &str = include_str!("../perl/t/05-uncertain.t");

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
fn plain_path_comes_first_and_the_record_path_only_for_references() {
    // Given the Perl function table, when a call has no reference argument, then the plain FFI call runs unchanged.
    let hook = line_of(STEAM, "Uncertain::wanted");
    let plain = line_of(STEAM, "->function( \"rm_steam_$name\"");
    assert!(hook < plain);
    assert!(UNCERTAIN.contains("grep {ref} @args"));
    assert!(UNCERTAIN.contains("region_of"));
}

#[test]
fn errors_name_std_dev_and_the_uncertain_object() {
    // Given a bad std_dev or an Uncertain object, when a call runs, then the message names std_dev or the lost correlations.
    assert!(UNCERTAIN.contains("std_dev of input"));
    assert!(UNCERTAIN.contains("negative, infinite or NaN"));
    assert!(UNCERTAIN.contains("would lose its correlations"));
}

#[test]
fn notes_become_carp_and_unavailable() {
    // Given the notes of the C library, when they are decoded, then near_limit calls carp and unavailable gives undef with a reason.
    assert!(UNCERTAIN.contains("carp \"$name: near_limit"));
    assert!(UNCERTAIN.contains("$kind == 2"));
    assert!(UNCERTAIN.contains("no output is available"));
    assert!(PERL_TEST.contains("carp names the input"));
}

#[test]
fn page_shows_plain_first_then_both_calls_with_the_independence_statement() {
    // Given docs/perl.md, when it is read, then the plain call comes first and the uncertainty section follows.
    let quick = line_of(PAGE, "## Quick start");
    let section = line_of(PAGE, "## Numbers with an uncertainty");
    assert!(quick < section);
    assert!(
        !PAGE
            .lines()
            .take(section)
            .any(|l| l.to_lowercase().contains("std_dev"))
    );
    let table = line_of(PAGE, "| Call | `state_pt( 10, 500 )`");
    let independent = line_of(PAGE, "The inputs count as independent.");
    assert!(independent > table && independent - table <= 3);
    assert!(PAGE.contains("Plain calls do not change."));
    assert!(PAGE.contains("`gradient`"));
}

#[test]
fn scope_and_changelog_record_the_perl_status() {
    // Given the scope document and the changelog, when read, then both give the Perl status.
    assert!(SCOPE.contains("## Perl status"));
    assert!(joined("CHANGELOG.md").contains("Perl: every in-scope function accepts a record"));
}
