//! Regression checks for source documents and required language pages.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn skip(message: &str) {
    std::io::Write::write_fmt(&mut std::io::stderr(), format_args!("SKIP: {message}\n")).ok();
}

fn check_sources(path: &Path) {
    for entry in fs::read_dir(path).expect("read source directory") {
        let path = entry.expect("source entry").path();
        assert!(
            !path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf")),
            "source PDF must stay outside the repository: {}",
            path.display()
        );
        if path.is_dir() {
            check_sources(&path);
        }
    }
}

#[test]
fn source_tree_contains_no_pdfs() {
    // Given the source tree, when every subdirectory is inspected, then no source PDF is present.
    let path = repository().join("docs/sources");
    if !path.is_dir() {
        skip("docs/sources is absent from this package");
        return;
    }
    check_sources(&path);
}

#[test]
fn ada_and_cobol_have_complete_page_identity() {
    // Given each language folder, when its page is read, then its mark, navigation and footer exist.
    let root = repository();
    let readme = fs::read_to_string(root.join("README.md")).expect("crate README");
    let navigation = readme
        .lines()
        .find(|line| line.starts_with("**Languages:** "))
        .expect("canonical language navigation");
    let footer = readme
        .rsplit_once("\n---\n")
        .expect("canonical footer")
        .1
        .trim();
    for (folder, page) in [("ada", "docs/ada.md"), ("cobol", "cobol/README.md")] {
        if !root.join(folder).is_dir() {
            skip(&format!("{folder} is absent from this package"));
            continue;
        }
        let text = fs::read_to_string(root.join(page)).expect("required language page");
        assert!(
            text.lines().any(|line| line == navigation),
            "{page}: navigation"
        );
        assert!(text.trim_end().ends_with(footer), "{page}: footer");
        assert!(
            text.lines().any(|line| line == "<!-- user-page -->"),
            "{page}: mark"
        );
    }
}

#[test]
fn page_checker_requires_every_language_page() {
    // Given an absent or unmarked language page, when checked, then the checker reports the fault.
    let root = repository();
    if !root.join("tools").is_dir() {
        skip("tools is absent from this package");
        return;
    }
    let script = r#"
import pathlib, runpy, sys, tempfile
m = runpy.run_path('tools/check_pages.py')
with tempfile.TemporaryDirectory() as directory:
    root = pathlib.Path(directory)
    faults = m['required_page_faults'](root)
    print('missing' if any(p == 'cobol/README.md' for p, _ in faults) else 'accepted')
    page = root / 'cobol/README.md'
    page.parent.mkdir()
    page.write_text(m['LANGUAGES_LINE'] + '\n' + m['FOOTER'].replace('<!-- user-page -->', ''))
    faults = m['required_page_faults'](root)
    print('unmarked' if any(p == 'cobol/README.md' for p, _ in faults) else 'accepted')
"#;
    let out = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .output()
        .expect("run page checker");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8(out.stdout).expect("checker output"),
        "missing\nunmarked\n"
    );
}
