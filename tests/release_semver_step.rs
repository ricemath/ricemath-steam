//! Regression checks for the crates.io release compatibility step.
#![cfg(test)]

use std::fs;
use std::path::PathBuf;

const ACTION: &str = "obi1kenobi/cargo-semver-checks-action";

fn release_semver_problem(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.iter().position(|line| *line == "  publish-crate:")?;
    let end = lines[start + 1..]
        .iter()
        .position(|line| {
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':')
        })
        .map_or(lines.len(), |offset| start + 1 + offset);
    let job = lines[start..end].join("\n");
    let action_line = job.lines().find(|line| line.contains(ACTION));
    let valid_action = action_line.is_some_and(|line| {
        let Some((_, reference)) = line.split_once("uses:") else {
            return false;
        };
        let reference = reference.split('#').next().unwrap_or("").trim();
        let Some((name, sha)) = reference.split_once('@') else {
            return false;
        };
        name == ACTION && sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
    });
    let action_index = job.find(ACTION);
    let action_step_is_valid = action_index.is_some_and(|action| {
        let step_start = job[..action].rfind("      - ").unwrap_or(0);
        let step_end = job[action..]
            .find("\n      - ")
            .map_or(job.len(), |offset| action + offset);
        let step = &job[step_start..step_end];
        step.contains("package: ricemath-steam")
            && step.contains("if: steps.exists.outputs.found == 'false'")
    });
    let auth_index = job.find("Get a short-lived crates.io token");
    let parts_index = job.find("Parts list");
    let publish_index = job.find("cargo publish");
    if !valid_action
        || !action_step_is_valid
        || auth_index
            .zip(action_index)
            .is_none_or(|(auth, action)| auth > action)
        || action_index
            .zip(parts_index)
            .is_none_or(|(action, parts)| action > parts)
        || publish_index.is_none()
        || action_index
            .zip(publish_index)
            .is_none_or(|(action, publish)| action > publish)
    {
        return Some(
            "publish-crate: missing pinned cargo-semver-checks-action with package: ricemath-steam before cargo publish"
                .to_string(),
        );
    }
    None
}

#[test]
fn release_workflow_checks_crate_compatibility_before_publishing() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/release.yml");
    if !path.is_file() {
        eprintln!("SKIP: .github/workflows/release.yml is absent from the unpacked package");
        return;
    }
    let text = fs::read_to_string(path).expect("release workflow text");
    assert_eq!(release_semver_problem(&text), None);
}

#[test]
fn missing_compatibility_step_fails_and_names_the_job() {
    let workflow = "jobs:\n  publish-crate:\n    steps:\n      - run: cargo publish --locked\n";
    let problem = release_semver_problem(workflow).expect("missing step must fail");
    assert!(problem.contains("publish-crate"), "{problem}");
}
