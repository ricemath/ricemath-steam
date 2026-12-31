//! Tests of `tools/bibliography.py --check` on small sample trees (each runs in well under a second).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SRC: &str = "pub fn alpha<T: Float>(t: T) -> Result<T, Error> {\n}\n";
const WORKS: &str =
    "[w2000]\nkind = \"paper\"\nauthors = [\"A\"]\ntitle = \"T\"\nyear = 2000\nchecked = \"no\"\n";
const METHOD: &str = "# m\n\n## alpha\n\nDefinition: alpha is t.\n";

fn tool() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py")
}

fn available() -> bool {
    let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools");
    if !tools.is_dir() {
        println!("bibliography integration tests skipped: tools/ is absent");
        return false;
    }
    // The folder is here, so the script must be too: a missing file is a failure, not a skip.
    assert!(
        tool().is_file(),
        "tools/ is present but tools/bibliography.py is missing"
    );
    true
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A sample tree: module `m` with `alpha`; `funcs`, `gaps` and `first` are the register files.
fn sample(tag: &str, funcs: &str, gaps: &str, first: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("bibtest-{}-{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    put(&root, "src/m.rs", SRC);
    put(&root, "docs/bibliography/modules.txt", "m\n");
    put(&root, "docs/bibliography/works.toml", WORKS);
    put(&root, "docs/bibliography/functions.toml", funcs);
    put(&root, "docs/bibliography/first-gaps.txt", first);
    put(&root, "docs/missing-citations.txt", gaps);
    put(&root, "docs/methods/m.md", METHOD);
    let status = Command::new("python3")
        .args(["-I"])
        .arg(tool())
        .arg("--write")
        .arg("--root")
        .arg(&root)
        .status()
        .unwrap();
    assert!(status.success());
    root
}

fn check(root: &Path) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I"])
        .arg(tool())
        .arg("--check")
        .arg("--root")
        .arg(root)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

const DEFINITION: &str =
    "[alpha]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = []\n";

#[test]
fn a_complete_sample_passes() {
    if !available() {
        return;
    }
    let (ok, text) = check(&sample("ok", DEFINITION, "", ""));
    assert!(ok, "{text}");
}

#[test]
fn the_repository_passes() {
    if !available() {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // A fresh clone has only the parts: join them first, as the gate does.
    let joined = Command::new("python3")
        .args(["-I", "tools/parts.py", "--write"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(joined.success());
    let (ok, text) = check(root);
    assert!(ok, "{text}");
}

#[test]
fn a_function_with_no_entry_is_named() {
    if !available() {
        return;
    }
    let (ok, text) = check(&sample("noentry", "", "", ""));
    assert!(!ok);
    assert!(
        text.contains("alpha: public function of m with no entry"),
        "{text}"
    );
}

#[test]
fn a_function_with_read_none_must_be_in_the_gap_list_and_first_gaps() {
    if !available() {
        return;
    }
    let funcs = "[alpha]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"w2000\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n";
    let (ok, text) = check(&sample("gap1", funcs, "", ""));
    assert!(!ok);
    assert!(
        text.contains("alpha: is not complete; add `name<TAB>reason`"),
        "{text}"
    );
    let (ok, text) = check(&sample("gap2", funcs, "alpha\tnot read\n", ""));
    assert!(!ok);
    assert!(text.contains("not in first-gaps.txt"), "{text}");
    let (ok, text) = check(&sample("gap3", funcs, "alpha\tnot read\n", "alpha\n"));
    assert!(ok, "{text}");
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    if !available() {
        return;
    }
    let (ok, text) = check(&sample("stale", DEFINITION, "alpha\told\n", "alpha\n"));
    assert!(!ok);
    assert!(
        text.contains("alpha: is complete and is still in"),
        "{text}"
    );
}

#[test]
fn a_ref_to_an_unknown_work_a_missing_via_and_a_missing_heading_fail() {
    if !available() {
        return;
    }
    let ref_bad = "[alpha]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"nobody1\", locator = \"p. 1\", read = \"direct\", role = \"formula\" }]\n";
    let (ok, text) = check(&sample("nowork", ref_bad, "", ""));
    assert!(!ok);
    assert!(
        text.contains("work 'nobody1' that is not in works.toml"),
        "{text}"
    );
    let via_bad = "[alpha]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"w2000\", locator = \"p. 1\", read = \"via\", via = \"zz\", role = \"formula\" }]\n";
    let (ok, text) = check(&sample("novia", via_bad, "", ""));
    assert!(!ok);
    assert!(text.contains("read via needs `via`"), "{text}");
    let head_bad = DEFINITION.replace("#alpha", "#beta");
    let (ok, text) = check(&sample("nohead", &head_bad, "", ""));
    assert!(!ok);
    assert!(text.contains("method heading is missing"), "{text}");
}

#[test]
fn a_direct_ref_without_a_locator_fails() {
    if !available() {
        return;
    }
    let funcs = "[alpha]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"w2000\", locator = \"\", read = \"direct\", role = \"formula\" }]\n";
    let (ok, text) = check(&sample("noloc", funcs, "alpha\tx\n", "alpha\n"));
    assert!(!ok);
    assert!(text.contains("needs a locator"), "{text}");
}

#[test]
fn a_name_that_is_not_in_src_fails_and_a_stale_generated_file_is_rewritten() {
    if !available() {
        return;
    }
    let funcs = format!("{DEFINITION}\n[ghost]\nkind = \"same-as\"\nof = \"alpha\"\n");
    let (ok, text) = check(&sample("ghost", &funcs, "", ""));
    assert!(!ok);
    assert!(
        text.contains("ghost: no function of this name in src/"),
        "{text}"
    );
    let root = sample("stale-bib", DEFINITION, "", "");
    fs::write(root.join("docs/bibliography/works.bib"), "old").unwrap();
    let (ok, text) = check(&root);
    assert!(ok, "{text}");
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap();
    assert_ne!(bib, "old");
}

#[test]
fn a_spec_read_above_the_register_fails() {
    if !available() {
        return;
    }
    let funcs = "[alpha]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"w2000\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n";
    let root = sample("spec", funcs, "alpha\tx\n", "alpha\n");
    put(
        &root,
        "spec/m.yaml",
        "functions: [alpha]\ncitations:\n  - source: \"S\"\n    locator: \"p. 1\"\n    read: direct\n    work: w2000\nvalidation:\n  - route: O\n",
    );
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(text.contains("is more than the register says"), "{text}");
}
