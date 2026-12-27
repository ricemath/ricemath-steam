//! Install lines for pip and npm name no version number.
//!
//! A version on an install line goes stale with each release, and the command
//! installs the newest version anyway. This test scans the user pages and refuses
//! any `N.N.N` number on a line that holds `pip install` or `npm install`.

use std::fs;
use std::path::{Path, PathBuf};

const ROOT_FILES: [&str; 5] = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "perl/README.md",
];

fn collect_markdown(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_markdown(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            out.push(path);
        }
    }
}

fn user_pages() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages: Vec<PathBuf> = ROOT_FILES.iter().map(|name| root.join(name)).collect();
    collect_markdown(&root.join("docs"), &mut pages);
    pages
}

/// True when the line holds a number of the form `N.N.N` (digits, dot, digits, dot, digits)
/// that is not part of a longer word or number.
fn has_three_part_version(line: &str) -> bool {
    let bytes = line.as_bytes();
    let digits_at = |mut i: usize| -> Option<usize> {
        let start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        (i > start).then_some(i)
    };
    for start in 0..bytes.len() {
        if !bytes[start].is_ascii_digit() {
            continue;
        }
        if start > 0 {
            let prev = bytes[start - 1];
            if prev.is_ascii_alphanumeric() || prev == b'.' {
                continue;
            }
        }
        let Some(after_first) = digits_at(start) else {
            continue;
        };
        if bytes.get(after_first) != Some(&b'.') {
            continue;
        }
        let Some(after_second) = digits_at(after_first + 1) else {
            continue;
        };
        if bytes.get(after_second) != Some(&b'.') {
            continue;
        }
        if digits_at(after_second + 1).is_some() {
            return true;
        }
    }
    false
}

fn is_install_line(line: &str) -> bool {
    line.contains("pip install") || line.contains("npm install")
}

#[test]
fn install_lines_name_no_version() {
    // Given the user pages, when each pip or npm install line is read, then no line names an N.N.N version.
    let mut offending = Vec::new();
    let mut install_lines = 0;
    for page in user_pages() {
        let Ok(text) = fs::read_to_string(&page) else {
            continue;
        };
        for (number, line) in text.lines().enumerate() {
            if is_install_line(line) {
                install_lines += 1;
                if has_three_part_version(line) {
                    offending.push(format!("{}:{}: {}", page.display(), number + 1, line));
                }
            }
        }
    }
    assert!(install_lines > 0, "no pip or npm install line was found");
    assert!(
        offending.is_empty(),
        "install lines name a version:\n{}",
        offending.join("\n")
    );
}

#[test]
fn version_detector_accepts_commands_and_refuses_versions() {
    // Given install lines with and without a version, when the detector reads them, then only the version is refused.
    assert!(!has_three_part_version("pip install pyrmathsteam"));
    assert!(!has_three_part_version("npm install @ricemath/steam"));
    assert!(!has_three_part_version("pip install \"pyrmathsteam[numpy]\""));
    assert!(has_three_part_version("pip install pyrmathsteam==0.0.0"));
    assert!(has_three_part_version("npm install @ricemath/steam@0.1.1"));
    assert!(!has_three_part_version("npm install @ricemath/steam@0.1"));
    assert!(!has_three_part_version("pip install pkg-1.2.3x"));
}
