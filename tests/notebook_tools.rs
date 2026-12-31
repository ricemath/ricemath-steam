//! The first-steps notebook, its generator and its checker.
//! The tests that need the built C library run in the gate (`tools/gate.sh`, step "first-steps notebook").

use std::process::Command;

const NOTEBOOK: &str = include_str!("../notebooks/first_steps.ipynb");
const SOURCE: &str = include_str!("../notebooks/first_steps.md");
const README: &str = include_str!("../python/README.md");

fn python(script: &str, arg: &str) -> std::process::Output {
    Command::new("python3")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-I", script, arg])
        .output()
        .expect("python3 starts")
}

#[test]
fn generator_gives_the_same_bytes_twice() {
    // Given a small text, when the generator runs twice, then the notebook has the same bytes.
    let out = python("tools/gen_notebook.py", "--self-test");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn changed_stored_number_fails_and_names_the_cell() {
    // Given a stored number that is changed, when the check runs, then it fails and names the cell.
    let out = python("tools/check_notebook.py", "--self-test");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn notebook_has_the_required_form() {
    // Given the notebook file, when it is read, then it is nbformat 4.5 with 12 to 20 cells and kernel python3.
    assert!(NOTEBOOK.contains("\"nbformat\": 4,"));
    assert!(NOTEBOOK.contains("\"nbformat_minor\": 5"));
    assert!(NOTEBOOK.contains("\"name\": \"python3\""));
    let cells = NOTEBOOK.matches("\"cell_type\"").count();
    assert!((12..=20).contains(&cells), "{cells} cells");
    assert!(NOTEBOOK.contains("%pip install -q pyrmathsteam==0.1.2"));
    assert!(NOTEBOOK.contains("\"id\": \"cell-01\""));
    assert!(!NOTEBOOK.contains("image/png"));
    assert!(SOURCE.contains("```python"));
}

#[test]
fn python_page_links_the_notebook() {
    // Given python/README.md, when it is read, then it has the notebook line with the Colab link.
    assert!(README.contains("Try it in a notebook"));
    assert!(README.contains(
        "https://colab.research.google.com/github/ricemath/ricemath-steam/blob/main/notebooks/first_steps.ipynb"
    ));
}

#[path = "tool_present/assistant.rs"]
mod assistant;
