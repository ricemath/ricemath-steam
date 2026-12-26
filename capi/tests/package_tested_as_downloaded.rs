//! Repository checks: release-ci.yml tests the crate from the unpacked package in each job.
#![cfg(test)]

use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(rel))
        .unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The text of one job: from its header line to the next job header or the end.
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let start = text
        .find(&head)
        .unwrap_or_else(|| panic!("job {name} missing"));
    let rest = &text[start + 1..];
    let end = rest
        .match_indices("\n  ")
        .map(|(i, _)| i)
        .find(|&i| {
            let tail = &rest[i + 3..];
            !tail.starts_with(' ')
                && !tail.starts_with('\n')
                && tail.contains(':')
                && tail.lines().next().is_some_and(|l| l.ends_with(':'))
        })
        .unwrap_or(rest.len());
    &rest[..end]
}

fn common(text: &str, name: &str) {
    assert!(
        text.contains("cargo package --no-verify --allow-dirty --locked --config \"$CORE_PATCH\""),
        "{name}: package"
    );
    assert!(
        text.contains("vendor/generated/num-core"),
        "{name}: core copy"
    );
    assert!(
        text.contains("exactly one .crate file"),
        "{name}: one crate file"
    );
    assert!(text.contains("only for this test"), "{name}: copy note");
}

fn check(text: &str) {
    assert!(text.contains(
        "CORE_PATCH: 'patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"'"
    ));
    let native = job(text, "native");
    common(native, "native");
    assert!(native.contains("cygpath -u"), "native: Windows folder");
    assert!(native.contains("cargo test --release --config \"$CORE_PATCH\""));
    assert!(native.contains("--workspace --exclude \"$LIB_CRATE\""));
    let musl = job(text, "musl");
    common(musl, "musl");
    assert!(
        musl.contains("${CARGO_TARGET_DIR:-target}/package"),
        "musl: package folder"
    );
    assert!(musl.contains("cargo test --release --config \"$CORE_PATCH\""));
    assert!(musl.contains("--workspace --exclude \"$LIB_CRATE\""));
    let emulated = job(text, "emulated");
    common(emulated, "emulated");
    assert!(emulated.contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml"));
    assert!(emulated.contains("cross test --release --target ${{ matrix.target }}"));
}

#[test]
fn release_ci_tests_the_unpacked_package_in_all_three_jobs() {
    check(&read(".github/workflows/release-ci.yml"));
}

#[test]
fn the_template_copy_has_the_same_package_test() {
    check(&read("docs/sources/ci-template/release-ci.yml"));
}

#[test]
fn cross_config_has_a_table_for_each_target_and_native_runners_for_two() {
    let workflow = read(".github/workflows/release-ci.yml");
    let emulated = job(&workflow, "emulated");
    let targets: Vec<&str> = emulated
        .lines()
        .skip_while(|l| !l.contains("target:"))
        .skip(1)
        .map_while(|l| l.trim().strip_prefix("- "))
        .collect();
    assert_eq!(targets.len(), 5, "{targets:?}");
    let config = read(".github/cross.toml");
    for target in &targets {
        let header = format!("[target.{target}]");
        let at = config
            .find(&header)
            .unwrap_or_else(|| panic!("{target} missing"));
        let body = config[at + header.len()..].split('[').next().unwrap_or("");
        let native = body.contains("runner = \"native\"");
        let wants = target.starts_with("s390x") || target.starts_with("powerpc64le");
        assert_eq!(native, wants, "{target}");
    }
}
