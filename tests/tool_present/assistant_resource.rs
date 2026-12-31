//! Standalone Rust test run by the assistant gate part against source and installed packages.
use std::process::Command;

#[test]
fn package_resource_equals_documentation() {
    let python = std::env::var("ASSISTANT_PYTHON").unwrap_or_else(|_| "python3".to_owned());
    let output = Command::new(python)
        .args([
            "-c",
            r"
from importlib.resources import files
from pathlib import Path
resource = files('pyrmathsteam').joinpath('assistant.json').read_bytes()
assert resource == Path('docs/assistant/functions.json').read_bytes()
",
        ])
        .output()
        .expect("Python opens the packaged resource");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
