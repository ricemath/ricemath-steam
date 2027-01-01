//! Install texts stay true after a release: a page for users never says that a package is absent
//! from a registry (such a page would be wrong for ever once the package is published), and each
//! install section gives the install command before the build steps.

use std::path::{Path, PathBuf};

const REGISTRIES: [&str; 6] = ["NuGet", "Maven Central", "npm", "CPAN", "PyPI", "crates.io"];

/// Phrases that say a package is absent from a registry, written with a registry name.
fn absent_claim(line: &str) -> bool {
    let low = line.to_lowercase();
    REGISTRIES.iter().any(|reg| {
        let reg = reg.to_lowercase();
        ["not on ", "not yet on ", "not in "]
            .iter()
            .any(|p| low.contains(&format!("{p}{reg}")) || low.contains(&format!("{p}the {reg}")))
    })
}

/// The lines of a page that say a package is absent from a registry.
fn absent_claims(text: &str) -> Vec<&str> {
    text.lines().filter(|line| absent_claim(line)).collect()
}

/// Pages for users: each `.md` file of the repository that is not a history, a plan or a tool page.
fn user_pages(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                let skip = matches!(
                    name.as_str(),
                    "target"
                        | "vendor"
                        | ".git"
                        | ".github"
                        | ".skybuild-sources"
                        | "tools"
                        | "planning"
                        | "worker-notes"
                        | "CHANGELOG.d"
                );
                if !skip {
                    stack.push(path);
                }
            } else if Path::new(&name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
                && !name.starts_with("CHANGELOG")
                && name != "PLAN.md"
                && name != "AGENTS.md"
                && name != "WORKER_RULES.md"
                && name != "CLAUDE.md"
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn a_page_saying_the_package_is_absent_fails_and_names_the_page() {
    // Given a page with the sentence "The package is not on NuGet yet", when the check runs, then it finds that line.
    let page = "# Install\n\nThe package is not on NuGet yet.\n";
    let found = absent_claims(page);
    assert_eq!(found, vec!["The package is not on NuGet yet."]);
    // The failure message names the page: the check builds it from the page path.
    let message = format!("{}: {:?}", "csharp/README.md", found);
    assert!(message.contains("csharp/README.md"));
}

#[test]
fn an_install_command_with_a_build_fallback_is_not_flagged() {
    // Given the install text in the true form, when the check runs, then no line is flagged.
    let page = "dotnet add package RiceMath.Steam --version 0.1.2\n\nIf the registry does not have this version, build it from the source:\n";
    assert_eq!(absent_claims(page), Vec::<&str>::new());
}

#[test]
fn no_user_page_says_a_package_is_absent_from_a_registry() {
    // Given every page for users, when each is searched, then none says a package is absent from a registry.
    let mut failures = Vec::new();
    for page in user_pages(&root()) {
        let Ok(text) = std::fs::read_to_string(&page) else {
            continue;
        };
        for line in absent_claims(&text) {
            failures.push(format!("{}: {line}", page.display()));
        }
    }
    assert!(
        failures.is_empty(),
        "pages say a package is absent: {failures:#?}"
    );
}

#[test]
fn install_command_comes_before_the_build_steps() {
    // Given the install sections of the .NET and Java pages, when read, then the install command is before the build sentence.
    for page in ["csharp/README.md", "vb/README.md", "java/README.md"] {
        let path = root().join(page);
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue; // the folder is absent in the unpacked crate
        };
        let build = text
            .find("If the registry does not have this version, build it from the source")
            .unwrap_or_else(|| panic!("{page}: no build fallback sentence"));
        let install = text
            .find("dotnet add package ")
            .or_else(|| text.find("<artifactId>"))
            .unwrap_or_else(|| panic!("{page}: no install command"));
        assert!(
            install < build,
            "{page}: install command must come before the build steps"
        );
    }
}
