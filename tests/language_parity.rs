//! Given small language trees, gap updates are strict and independent for each language.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const HEADER: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

fn tree(name: &str) -> Option<PathBuf> {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
    assert!(tool.is_file() || !Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists());
    if !tool.is_file() {
        return None;
    }
    let root = std::env::temp_dir().join(format!("rm_language_gaps_{name}_{}", std::process::id()));
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::copy(tool, root.join("tools/check_language_functions.py")).unwrap();
    put(
        &root,
        "capi/include/demo.h",
        "void rm_demo_shared(void);\nvoid rm_demo_remaining(void);\n",
    );
    put(&root, "go/main.go", "");
    put(&root, "python/main.py", "");
    Some(root)
}

fn put(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn run(root: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_language_functions.py"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned(),
    )
}

#[test]
fn writes_two_sorted_files_and_changes_only_the_finished_language() {
    // Given two languages missing the same functions, initialization writes two files.
    let Some(root) = tree("selective") else {
        return;
    };
    assert!(run(&root, &["--write"]).0);
    let go = root.join("tools/language_gaps/go.txt");
    let python = root.join("tools/language_gaps/python.txt");
    let original = format!("{HEADER}remaining\nshared\n");
    assert_eq!(fs::read_to_string(&go).unwrap(), original);
    assert_eq!(fs::read_to_string(&python).unwrap(), original);
    let untouched_time = fs::metadata(&python).unwrap().modified().unwrap();
    // When one language gains a function, the check reports it and write removes only its entry.
    put(&root, "go/main.go", "shared");
    let (ok, text) = run(&root, &[]);
    assert!(
        !ok && text.contains("go: shared is there: run --write"),
        "{text}"
    );
    assert!(run(&root, &["--write"]).0);
    assert_eq!(
        fs::read_to_string(&go).unwrap(),
        format!("{HEADER}remaining\n")
    );
    assert_eq!(fs::read_to_string(&python).unwrap(), original);
    assert_eq!(
        fs::metadata(&python).unwrap().modified().unwrap(),
        untouched_time
    );
    let changed_time = fs::metadata(&go).unwrap().modified().unwrap();
    assert!(run(&root, &["--write"]).0);
    assert_eq!(fs::metadata(&go).unwrap().modified().unwrap(), changed_time);
    // Then a newly absent function cannot be added back by write.
    put(&root, "go/main.go", "");
    let (ok, text) = run(&root, &["--write"]);
    assert!(!ok && text.contains("go: shared is absent"), "{text}");
    assert_eq!(
        fs::read_to_string(&go).unwrap(),
        format!("{HEADER}remaining\n")
    );
    // Completing the language deletes its file; a subsequent regression cannot recreate it.
    put(&root, "go/main.go", "shared remaining");
    assert!(run(&root, &["--write"]).0);
    assert!(!go.exists());
    put(&root, "go/main.go", "");
    assert!(!run(&root, &["--write"]).0);
    assert!(!go.exists());
    assert_eq!(fs::read_to_string(python).unwrap(), original);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_wrong_file_names_and_the_legacy_register() {
    let Some(root) = tree("invalid") else { return };
    assert!(run(&root, &["--write"]).0);
    for name in ["unknown.txt", "go.md"] {
        put(&root, &format!("tools/language_gaps/{name}"), "shared\n");
        let (ok, text) = run(&root, &["--write"]);
        assert!(!ok && text.contains(name), "{text}");
        fs::remove_file(root.join("tools/language_gaps").join(name)).unwrap();
    }
    put(&root, "tools/language_gaps.txt", "shared: go python\n");
    for args in [&[][..], &["--write"][..]] {
        let (ok, text) = run(&root, args);
        assert!(!ok && text.contains("tools/language_gaps.txt"), "{text}");
        assert!(text.contains("git rm tools/language_gaps.txt"), "{text}");
        assert!(
            text.contains("python3 -I tools/check_language_functions.py --write"),
            "{text}"
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn keeps_absent_function_and_exception_checks_strict() {
    let Some(root) = tree("strict") else { return };
    assert!(run(&root, &["--write"]).0);
    for (table, expected) in [
        ("| go | shared | later |\n", "this is no reason: later"),
        (
            "| go | nonexistent | not applicable |\n",
            "the exception is not necessary",
        ),
    ] {
        put(&root, "docs/language-coverage.md", table);
        let (ok, text) = run(&root, &[]);
        assert!(!ok && text.contains(expected), "{text}");
    }
    put(&root, "docs/language-coverage.md", "");
    put(
        &root,
        "capi/include/demo.h",
        "void rm_demo_shared(void);\nvoid rm_demo_remaining(void);\nvoid rm_demo_new(void);\n",
    );
    let (ok, text) = run(&root, &["--write"]);
    assert!(
        !ok && text.contains("go: new is absent") && text.contains("python: new is absent"),
        "{text}"
    );
    fs::remove_dir_all(root).unwrap();
}

fn git(root: &Path, args: &[&str]) -> Output {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

#[test]
fn independent_language_updates_merge_without_conflicts() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let Some(root) = tree("merge") else { return };
    assert!(run(&root, &["--write"]).0);
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "initial"]);
    let initial = git(&root, &["rev-parse", "HEAD"]);
    let initial = String::from_utf8(initial.stdout).unwrap();
    // Given a common base, each change finishes the same function in a different language.
    put(&root, "go/main.go", "shared");
    assert!(run(&root, &["--write"]).0);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "first language"]);
    let first = git(&root, &["rev-parse", "HEAD"]);
    let first = String::from_utf8(first.stdout).unwrap();
    git(&root, &["checkout", "--detach", initial.trim()]);
    put(&root, "python/main.py", "shared");
    assert!(run(&root, &["--write"]).0);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "second language"]);
    // When Git merges the changes, both removals survive and the check passes.
    git(&root, &["merge", "--no-edit", first.trim()]);
    for language in ["go", "python"] {
        assert_eq!(
            fs::read_to_string(root.join(format!("tools/language_gaps/{language}.txt"))).unwrap(),
            format!("{HEADER}remaining\n")
        );
    }
    assert!(run(&root, &[]).0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn documents_the_conflict_recovery_command() {
    // Given the repository guidance, both pages name the base-first recovery and its command.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_language_functions.py").is_file() {
        return;
    }
    for path in ["AGENTS.md", "docs/language-coverage.md"] {
        let text = fs::read_to_string(root.join(path)).unwrap();
        assert!(text.contains("tools/language_gaps/LANGUAGE.txt"));
        assert!(text.contains("take the version of the base"));
        assert!(text.contains("`git rm`"));
        assert!(text.contains("Never join both sides"));
        assert!(text.contains("python3 -I tools/check_language_functions.py --write"));
    }
}

#[test]
fn complete_languages_have_no_gap_file_and_malformed_lines_are_errors() {
    let Some(root) = tree("complete") else { return };
    // Given complete language sources, initialization creates the folder without empty files.
    for path in ["go/main.go", "python/main.py"] {
        put(&root, path, "shared remaining");
    }
    assert!(run(&root, &["--write"]).0);
    assert_eq!(
        fs::read_dir(root.join("tools/language_gaps"))
            .unwrap()
            .count(),
        0
    );
    // When a language regresses, write cannot seed a new list in an existing folder.
    put(&root, "go/main.go", "");
    let (ok, text) = run(&root, &["--write"]);
    assert!(!ok && text.contains("go: shared is absent"), "{text}");
    assert!(!root.join("tools/language_gaps/go.txt").exists());
    put(&root, "tools/language_gaps/go.txt", "shared: python\n");
    let (ok, text) = run(&root, &[]);
    assert!(!ok && text.contains("invalid function name"), "{text}");
    fs::remove_dir_all(root).unwrap();
}
