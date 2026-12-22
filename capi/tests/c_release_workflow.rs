//! Repository checks for C archives and tag-only release uploads.

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
    const TARGETS: [&str; 5] = [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ];

    fn workflow() -> String {
        fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/c-release.yml"),
        )
        .expect("C release workflow exists")
    }

    fn pinned(text: &str) -> bool {
        let mut count = 0;
        for line in text.lines() {
            let line = line.trim().trim_start_matches("- ");
            if let Some(action) = line.strip_prefix("uses:") {
                count += 1;
                let Some((_, sha)) = action.trim().split_once('@') else {
                    return false;
                };
                let sha = sha.split_whitespace().next().unwrap_or("");
                if sha.len() != 40 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                    return false;
                }
            }
        }
        count > 0
    }

    fn release_guarded(text: &str) -> bool {
        let Some((build, release)) = text.split_once("\n  release:\n") else {
            return false;
        };
        release
            .lines()
            .filter(|line| line.starts_with("    if:"))
            .eq([RELEASE_IF])
            && release.contains("    needs: build\n")
            && !build.contains("gh release")
            && !build.contains("contents: write")
    }

    #[test]
    fn workflow_builds_five_targets_and_checksums_with_pinned_actions() {
        // Given the workflow, when read, then all triggers, targets, pins and archive checks exist.
        let text = workflow();
        let trigger = text.split("permissions:").next().unwrap();
        assert!(trigger.contains("  push:\n    tags: ['v*', 'c-v*']"));
        assert!(trigger.contains("  workflow_dispatch:\n"));
        assert!(text.contains("permissions:\n  contents: read\n"));
        assert!(pinned(&text));
        for target in TARGETS {
            assert!(text.contains(&format!("target: {target}\n")));
        }
        for required in [
            "fail-fast: false",
            "cargo build --offline --locked --release",
            "include/$LIB_HEADER",
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "NOTICE",
            "LIB_CAPI_FILE: ricemath_steam_capi",
            "shared: so\n",
            "shared: dylib\n",
            "shared: dll\n",
            "static: a\n",
            "static: lib\n",
            "${LIB_CAPI_FILE}.dll.lib",
            "sha256sum",
            "> SHA256SUMS.txt",
            "sha256sum -c SHA256SUMS.txt",
            "gh release view",
            "gh release create",
            "gh release upload",
            "--clobber",
            "contents: write",
            "secrets.GITHUB_TOKEN",
            "GITHUB_REF_NAME#c-",
            "tag_version#v",
            "Cargo.toml",
            "capi/Cargo.toml",
        ] {
            assert!(text.contains(required), "missing {required}");
        }
        assert!(release_guarded(&text));
    }

    #[test]
    fn manual_release_and_removed_pins_are_rejected() {
        // Given unsafe workflow variants, when checked, then manual uploads and unpinned actions fail.
        let text = workflow();
        assert!(release_guarded(&text));
        for replacement in [
            "    if: github.event_name == 'workflow_dispatch'",
            "    if: startsWith(github.ref, 'refs/tags/v')",
            "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
            "",
        ] {
            assert!(!release_guarded(&text.replace(RELEASE_IF, replacement)));
        }
        let sha = "3d3c42e5aac5ba805825da76410c181273ba90b1";
        assert!(text.contains(sha));
        for replacement in [
            "v7",
            "1234567",
            "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
            "",
        ] {
            assert!(!pinned(&text.replace(sha, replacement)));
        }
    }

    #[test]
    fn prebuilt_documentation_names_archives_targets_and_verification() {
        // Given the C page, when read, then users can locate and verify each prebuilt archive.
        let page =
            fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md"))
                .unwrap();
        for required in [
            "## Prebuilt archives",
            "https://github.com/ricemath/ricemath-steam/releases",
            "ricemath-steam-capi-<version>-<target>",
            ".tar.gz",
            ".zip",
            "sha256sum -c SHA256SUMS.txt",
        ]
        .into_iter()
        .chain(TARGETS)
        {
            assert!(page.contains(required), "missing {required}");
        }
    }
}
