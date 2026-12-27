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
            "cp capi/include/*.h \"$package/include/\"",
            "for header in capi/include/*.h; do",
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

    #[test]
    fn matrix_has_ten_entries_with_levels_fma_off_replay_and_count() {
        // Given the workflow, when read, then 10 entries, flags, replay and the count of 10 exist.
        let text = workflow();
        let matrix = text
            .split("        include:\n")
            .nth(1)
            .unwrap()
            .split("    runs-on:")
            .next()
            .unwrap();
        let entries: Vec<&str> = matrix.split("          - target: ").skip(1).collect();
        assert_eq!(entries.len(), 10);
        let wanted = [
            ("x86_64-unknown-linux-gnu", "baseline"),
            ("aarch64-unknown-linux-gnu", "baseline"),
            ("x86_64-apple-darwin", "baseline"),
            ("aarch64-apple-darwin", "baseline"),
            ("x86_64-pc-windows-msvc", "baseline"),
            ("aarch64-pc-windows-msvc", "baseline"),
            ("x86_64-unknown-linux-gnu", "x86-64-v3"),
            ("x86_64-unknown-linux-gnu", "x86-64-v4"),
            ("x86_64-pc-windows-msvc", "x86-64-v3"),
            ("x86_64-pc-windows-msvc", "x86-64-v4"),
        ];
        for (target, level) in wanted {
            let want = format!("{target}\n");
            let level_line = format!("level: {level}\n");
            assert!(
                entries
                    .iter()
                    .any(|e| e.starts_with(&want) && e.contains(&level_line)),
                "missing {target} {level}"
            );
        }
        assert!(matrix.contains("os: windows-11-arm\n"));
        for required in [
            "-C target-cpu={0} -C target-feature=-fma",
            "-arch=$arch -host_arch=$arch",
            "Microsoft.VisualStudio.Component.VC.Tools.ARM64",
            "--example fixture_results",
            "tests/test_replay.py",
            "RICEMATH_STEAM_RESULTS",
            "tests/c-archives/cpu.rs",
            "built and not run",
            "test \"${#archives[@]}\" -eq 10",
            "name: c-archive-${{ matrix.target }}-${{ matrix.level }}",
        ] {
            assert!(text.contains(required), "missing {required}");
        }
        assert!(!text.contains("target-cpu=native"));
        assert!(!text.contains("-eq 5"));
    }

    fn public_headers() -> Vec<String> {
        let mut names: Vec<String> =
            fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../capi/include"))
                .expect("capi/include exists")
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .filter(|name| {
                    Path::new(name)
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("h"))
                })
                .collect();
        names.sort();
        names
    }

    fn missing_from_archive(public: &[String], archive: &[String]) -> Vec<String> {
        public
            .iter()
            .filter(|name| !archive.contains(name))
            .cloned()
            .collect()
    }

    #[test]
    fn archive_lists_every_public_header() {
        // Given capi/include and the archive step, when compared, then no public header is left out.
        let text = workflow();
        let public = public_headers();
        assert!(public.len() >= 3);
        assert!(public.iter().any(|name| name == "ricemath_steam_bulk.h"));
        assert!(text.contains("cp capi/include/*.h \"$package/include/\""));
        assert!(text.contains("for header in capi/include/*.h; do"));
        assert!(text.contains(r#"grep -Fq "include/$(basename "$header")" listing.txt"#));
        // A stopped archive check: the archive list equal to the public list has no gap.
        assert_eq!(missing_from_archive(&public, &public), Vec::<String>::new());
        // A header left out of the archive list is reported.
        let short: Vec<String> = public.iter().skip(1).cloned().collect();
        assert_eq!(
            missing_from_archive(&public, &short),
            vec![public[0].clone()]
        );
    }

    #[test]
    fn headers_compile_alone_and_together_in_c99_and_cxx11() {
        // Given the static library step, when read, then each header is compiled alone and together.
        let text = workflow();
        for required in [
            "target/header-check",
            "cc -std=c99 -Wall -Wextra -Werror -pedantic",
            "c++ -std=c++11 -Wall -Wextra -Werror -pedantic",
            "all_headers.c",
            "all_headers.cpp",
        ] {
            assert!(text.contains(required), "missing {required}");
        }
    }

    #[test]
    fn archive_table_lists_normal_archive_first() {
        // Given the C page, when read, then the table has every level and baseline comes first.
        let page =
            fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md"))
                .unwrap();
        let first_baseline = page.find("| `baseline`").expect("baseline row");
        for level in ["x86-64-v3", "x86-64-v4"] {
            assert!(first_baseline < page.find(&format!("| `{level}`")).expect(level));
        }
        assert!(page.contains("aarch64-pc-windows-msvc"));
        assert!(page.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    }
}
