//! Bulk call in Java and C# (row STEAM-BULK-2-ARRAY-CALLS-IN-THE-OTHER-LANGUAGES-3).
//!
//! The Java test (`BulkTest`) and the C# console test run in the gate steps of Java and C#; this
//! file runs the Java test when the machine has the tools and the built library, checks that each
//! test names its scenario, and checks the lists of missing functions and the documents.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap()
}

fn tool_exists(name: &str) -> bool {
    let present = Command::new(name).arg("--version").output().is_ok();
    assert!(
        present || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "MISSING TOOL: {name}"
    );
    present
}

const WITH_BULK: [&str; 8] = [
    "README.md",
    "docs/go.md",
    "docs/wasm.md",
    "docs/matlab.md",
    "fortran/README.md",
    "r/README.md",
    "java/README.md",
    "csharp/README.md",
];
const WITHOUT_BULK: [&str; 4] = [
    "docs/ada.md",
    "docs/perl.md",
    "docs/cobol.md",
    "docs/excel.md",
];

#[test]
fn java_scenarios_pass() {
    // Given the Java bulk test and the built C library, when it runs, then every scenario passes
    // (bad row first and last, one C call for 1000 rows, constant input, edge lengths).
    let lib = root().join("target/release/libricemath_steam_capi.so");
    if !tool_exists("javac") || !tool_exists("java") || !lib.exists() {
        println!(
            "SKIPPED: Java (javac, java or target/release/libricemath_steam_capi.so is missing)"
        );
        return;
    }
    let out_dir = root().join("target/java/bulk-test");
    fs::create_dir_all(&out_dir).unwrap();
    let sources: Vec<PathBuf> = ["main", "test"]
        .iter()
        .flat_map(|part| {
            let dir = root().join(format!("java/src/{part}/java/com/ricemath/steam"));
            fs::read_dir(dir)
                .unwrap()
                .map(|e| e.unwrap().path())
                .filter(|p| p.extension().is_some_and(|x| x == "java"))
                .collect::<Vec<_>>()
        })
        .collect();
    let compiled = Command::new("javac")
        .args(["--release", "22", "-d"])
        .arg(&out_dir)
        .args(&sources)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let run = Command::new("java")
        .arg("--enable-native-access=ALL-UNNAMED")
        .arg(format!("-Dricemath.steam.lib={}", lib.display()))
        .arg("-cp")
        .arg(&out_dir)
        .arg("com.ricemath.steam.BulkTest")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success() && text.contains("java bulk ok"),
        "{text}{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn language_tests_name_each_scenario() {
    // Given the Java and C# bulk tests, when read, then each has the scenarios of the row and the
    // gate runs them.
    let java = read("java/src/test/java/com/ricemath/steam/BulkTest.java");
    for name in [
        "goodRowsAgreeAndBadRowIsMarked",
        "oneCallForThousandRows",
        "constantInput",
        "edgeLengths",
    ] {
        assert!(java.contains(name), "Java test lacks: {name}");
    }
    let cs = read("csharp/tests/Program.cs");
    for name in [
        "good rows agree and the bad row is marked",
        "one library call for 1000 rows",
        "a constant input applies to each row",
        "edge lengths follow the C rule",
    ] {
        assert!(cs.contains(name), "C# test lacks: {name}");
    }
    assert!(read("tools/gate.sh").contains("UncertainReferenceTest BulkTest"));
}

#[test]
fn bulk_calls_make_one_c_call() {
    // Given the Java and C# code, when read, then each makes the one C call for the whole column
    // and none loops over the rows with a C call.
    let java = read("java/src/main/java/com/ricemath/steam/Bulk.java");
    assert_eq!(java.matches("\"rm_steam_call_batch\"").count(), 1);
    let cs = read("csharp/src/Bulk.cs");
    assert_eq!(cs.matches("rm_steam_call_batch(id").count(), 1);
}

#[test]
fn missing_lists_are_correct() {
    // Given the lists of missing functions, when read, then Ada, Perl, COBOL and Excel name the
    // bulk functions as missing, and no language with the bulk call does.
    for page in WITHOUT_BULK {
        let text = read(page);
        let line = text
            .lines()
            .find(|l| l.starts_with("Not in this language:") && l.contains("call_batch"))
            .unwrap_or_else(|| panic!("{page} does not list call_batch as missing"));
        assert!(line.contains("call_batch_f32"), "{page}");
    }
    for page in WITH_BULK {
        for line in read(page)
            .lines()
            .filter(|l| l.starts_with("Not in this language"))
        {
            assert!(
                !line.contains("call_batch") && !line.contains("bulk"),
                "{page} lists the bulk call as missing"
            );
        }
    }
}

#[test]
fn documents_agree_on_the_languages() {
    // Given the updated documents, when the document check runs, then it finds no fault, and the
    // facts, the guide, the page of functions and README.md name the same languages.
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_bulk_docs.py"))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    let facts = read("docs/bulk-facts.json");
    for lang in ["\"java\"", "\"csharp\""] {
        assert!(facts.contains(lang), "facts lack {lang}");
    }
    let guide = read("docs/guide/bulk-data.md");
    assert!(guide.contains("## Java\n") && guide.contains("## C#\n"));
    assert!(read("docs/pages/functions.md").contains("Java (`Steam.bulk`) and C# (`Steam.Bulk`)"));
    assert!(read("README.md").contains("Java (`Steam.bulk`) and C# (`Steam.Bulk`)"));
}
