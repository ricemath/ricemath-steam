//! The Example section of `fortran/README.md` is one complete program. These tests take that
//! program out of the page, compile it with gfortran against the release C library, run it and
//! compare its output with the output block below it. The program on the page and
//! `fortran/examples/steam_example.f90` must be equal. A changed number in the output block
//! must make the comparison fail.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "outside_program/mod.rs"]
mod tool_present;
use tool_present::tool_present;

const SECTION_START: &str = "## Example\n";
const SECTION_END: &str = "## Functions\n";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fortran_sources_present() -> bool {
    if repo_root().join("fortran").is_dir() {
        true
    } else {
        eprintln!("SKIP: no fortran folder here");
        false
    }
}

fn example_section(readme: &str) -> String {
    let start = readme
        .find(SECTION_START)
        .expect("the page has a section `## Example`");
    let rest = &readme[start..];
    let end = rest
        .find(SECTION_END)
        .expect("a section `## Functions` follows the example");
    rest[..end].to_string()
}

/// The body of the first fenced block with the language `lang` in `section`.
fn fenced_block(section: &str, lang: &str) -> String {
    let open = format!("```{lang}\n");
    let begin = section
        .find(&open)
        .unwrap_or_else(|| panic!("a ```{lang} block"))
        + open.len();
    let body = &section[begin..];
    let end = body
        .find("\n```")
        .unwrap_or_else(|| panic!("the ```{lang} block is closed"));
    body[..end].to_string()
}

/// Lines with the trailing spaces removed and the empty lines at the end removed.
fn normal_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text.lines().map(|l| l.trim_end().to_string()).collect();
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

fn same_output(actual: &str, expected: &str) -> bool {
    normal_lines(actual) == normal_lines(expected)
}

/// The output block with one digit changed: the first digit becomes the next digit (mod 10).
fn with_one_number_changed(block: &str) -> String {
    let index = block
        .find(|c: char| c.is_ascii_digit())
        .expect("the output block has a number");
    let digit = block.as_bytes()[index] - b'0';
    let next = (digit + 1) % 10;
    let mut changed = block.to_string();
    changed.replace_range(index..=index, &next.to_string());
    changed
}

fn gfortran_available() -> bool {
    tool_present("gfortran", "--version")
}

fn release_library(root: &Path) -> PathBuf {
    let lib = root.join("target/release/libricemath_steam_capi.a");
    if !lib.exists() {
        let status = Command::new("cargo")
            .args([
                "build",
                "--offline",
                "--locked",
                "--release",
                "-p",
                "ricemath-steam-capi",
            ])
            .current_dir(root)
            .status()
            .expect("cargo runs");
        assert!(status.success(), "the C library builds");
    }
    lib
}

/// Compiles the module and `program` in `dir` with gfortran, links the release C library, runs
/// the program and returns its standard output.
fn compile_and_run(root: &Path, dir: &Path, program: &Path) -> String {
    let lib = release_library(root);
    fs::create_dir_all(dir).expect("work folder");
    let module = root.join("fortran/src/ricemath_steam.f90");
    let object = dir.join("ricemath_steam.o");
    let built = Command::new("gfortran")
        .arg("-J")
        .arg(dir)
        .arg("-c")
        .arg(&module)
        .arg("-o")
        .arg(&object)
        .output()
        .expect("gfortran runs");
    assert!(
        built.status.success(),
        "module compiles: {}",
        String::from_utf8_lossy(&built.stderr)
    );
    let exe = dir.join("steam_example");
    let linked = Command::new("gfortran")
        .arg("-I")
        .arg(dir)
        .arg("-J")
        .arg(dir)
        .arg("-o")
        .arg(&exe)
        .arg(program)
        .arg(&object)
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread"])
        .output()
        .expect("gfortran runs");
    assert!(
        linked.status.success(),
        "program compiles: {}",
        String::from_utf8_lossy(&linked.stderr)
    );
    let ran = Command::new(&exe).output().expect("program runs");
    assert!(
        ran.status.success(),
        "program stops with status {:?}",
        ran.status
    );
    String::from_utf8_lossy(&ran.stdout).into_owned()
}

// The unpacked crate of the gate has no `fortran/` folder: these tests run only in the repository.
#[test]
fn readme_program_matches_example_file() {
    let root = repo_root();
    if !fortran_sources_present() {
        return;
    }
    let readme = fs::read_to_string(root.join("fortran/README.md")).expect("README");
    let program = fenced_block(&example_section(&readme), "fortran");
    let file =
        fs::read_to_string(root.join("fortran/examples/steam_example.f90")).expect("example file");
    assert_eq!(normal_lines(&program), normal_lines(&file));
}

#[test]
fn readme_program_compiles_runs_and_prints_the_output_block() {
    if !fortran_sources_present() || !gfortran_available() {
        return;
    }
    let root = repo_root();
    let readme = fs::read_to_string(root.join("fortran/README.md")).expect("README");
    let section = example_section(&readme);
    let program = fenced_block(&section, "fortran");
    let expected = fenced_block(&section, "text");
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fortran-readme-program");
    fs::create_dir_all(&dir).expect("work folder");
    let source = dir.join("steam_example.f90");
    fs::write(&source, format!("{program}\n")).expect("write the program from the page");
    let actual = compile_and_run(&root, &dir, &source);
    assert!(
        same_output(&actual, &expected),
        "output differs\nactual:\n{actual}\nexpected:\n{expected}"
    );
}

#[test]
fn changed_number_in_output_block_fails() {
    if !fortran_sources_present() || !gfortran_available() {
        return;
    }
    let root = repo_root();
    let readme = fs::read_to_string(root.join("fortran/README.md")).expect("README");
    let expected = fenced_block(&example_section(&readme), "text");
    let changed = with_one_number_changed(&expected);
    assert_ne!(changed, expected);
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fortran-example-file");
    let source = root.join("fortran/examples/steam_example.f90");
    let actual = compile_and_run(&root, &dir, &source);
    assert!(
        same_output(&actual, &expected),
        "the output matches the block\n{actual}"
    );
    assert!(
        !same_output(&actual, &changed),
        "a changed number in the block must not match"
    );
}
