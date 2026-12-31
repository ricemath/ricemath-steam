//! Bulk call in Go and JavaScript (row STEAM-BULK-2-ARRAY-CALLS-IN-THE-OTHER-LANGUAGES-2).
//!
//! The Go test runs in the gate step of Go (cgo, tag `ricemath_capi`) and the JavaScript test in the
//! WebAssembly step; this file runs both when the machine has the tools and the built library, and
//! checks that each test names its scenario and that the documents show each language.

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
    let present = Command::new(name).arg("version").output().is_ok()
        || Command::new(name).arg("--version").output().is_ok();
    assert!(
        present || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "MISSING TOOL: {name}"
    );
    present
}

#[test]
fn go_scenarios_pass() {
    // Given the Go bulk tests, when they run over the C library, then each scenario passes
    // (bad row first and last, one C call for 1000 rows, constant input, edge lengths).
    let lib = root().join("target/release/libricemath_steam_capi.a");
    if !tool_exists("go") || !lib.exists() {
        println!(
            "SKIPPED: Go cgo (go or target/release/libricemath_steam_capi.a is not on this machine)"
        );
        return;
    }
    let out = Command::new("go")
        .args([
            "test",
            "-tags",
            "ricemath_capi",
            "-count=1",
            "-run",
            "Bulk",
            "./cgo/",
        ])
        .env("CGO_ENABLED", "1")
        .current_dir(root().join("go"))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.contains("ok"),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn javascript_scenarios_pass() {
    // Given the wasm module and the JavaScript bulk test, when node runs it, then every scenario
    // passes (one calculation call for 1000 rows included).
    let wasm = root().join("target/wasm/steam.wasm");
    if !tool_exists("node") || !wasm.exists() {
        println!("SKIPPED: JavaScript (node or target/wasm/steam.wasm is not on this machine)");
        return;
    }
    let out = Command::new("node")
        .arg(root().join("wasm/tests/bulk.mjs"))
        .arg(&wasm)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.contains("wasm bulk ok"),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn language_tests_name_each_scenario() {
    // Given the Go and JavaScript bulk tests, when read, then each has the scenarios of the row.
    let go = read("go/cgo/bulk_test.go");
    for name in [
        "TestBulkGoodRowsAgreeAndBadRowIsMarked",
        "TestBulkOneCallForThousandRows",
        "TestBulkConstantInput",
        "TestBulkEdgeLengths",
    ] {
        assert!(go.contains(name), "Go test lacks: {name}");
    }
    let js = read("wasm/tests/bulk.mjs");
    for name in [
        "good rows agree and the bad row is marked",
        "one wasm call for 1000 rows",
        "a constant input applies to each row",
        "edge lengths follow the C rule",
    ] {
        assert!(js.contains(name), "JavaScript test lacks: {name}");
    }
    assert!(
        read("tools/gate.sh").contains("node wasm/tests/bulk.mjs"),
        "the gate lacks the wasm bulk test"
    );
}

#[test]
fn documents_show_each_language() {
    // Given the updated documents, when the document check runs, then it finds no fault, and the
    // facts and the guide show Go and JavaScript.
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_bulk_docs.py"))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    let facts = read("docs/bulk-facts.json");
    for lang in ["\"go\"", "\"javascript\""] {
        assert!(facts.contains(lang), "facts lack {lang}");
    }
    let guide = read("docs/guide/bulk-data.md");
    assert!(guide.contains("## Go\n") && guide.contains("## JavaScript\n"));
    assert!(read("docs/pages/functions.md").contains("Go (`steamcgo.Bulk`)"));
}
