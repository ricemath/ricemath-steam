//! Checks of the release workflows: each `LIB_` name is defined, each job that calls `cpanm`,
//! `pytest`, `javac`, `java` or `mvn` installs it first, and the tag step of `cpan.yml` accepts
//! the tags that match the tarball. The unpacked crate has no `.github/` folder: then the tests
//! print a message and pass.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "outside_program/mod.rs"]
mod tool_present;
use tool_present::tool_present;

fn workflows_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.parent().expect(".github folder").is_dir() {
        assert!(dir.is_dir(), "the .github folder must contain workflows");
        Some(dir)
    } else {
        eprintln!("SKIP: no .github/workflows folder here");
        None
    }
}

fn workflow_files(dir: &Path) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = fs::read_dir(dir)
        .expect("workflow folder")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "yml"))
        .map(|p| {
            let name = p.file_name().expect("name").to_string_lossy().into_owned();
            (name, fs::read_to_string(&p).expect("workflow text"))
        })
        .collect();
    files.sort();
    files
}

fn lib_names_in(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = line;
    while let Some(at) = rest.find("LIB_") {
        let tail = &rest[at..];
        let len = tail
            .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
            .unwrap_or(tail.len());
        let before = rest[..at].chars().next_back();
        let used = matches!(before, Some('$' | '{' | '.' | ':'));
        if used {
            found.push(tail[..len].to_string());
        }
        rest = &tail[len.max(1)..];
    }
    found
}

/// Names that are used as `$LIB_X`, `${LIB_X}`, `env.LIB_X` or `$env:LIB_X` and not defined.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut missing = Vec::new();
    for line in text.lines() {
        for name in lib_names_in(line) {
            let defined = text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{name}:")));
            if !defined && !missing.contains(&name) {
                missing.push(name);
            }
        }
    }
    missing
}

/// The jobs of a workflow: (name, text), split at the keys with two spaces of indent.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn runs_program(line: &str, program: &str) -> bool {
    let t = line.trim_start();
    if t.starts_with('#') || t.starts_with("name:") || t.starts_with("- name:") {
        return false;
    }
    t.split(|c: char| c.is_whitespace() || c == ';' || c == '(' || c == '"' || c == '$')
        .any(|w| w == program)
}

/// Problems of one job: a program that no earlier line installs.
fn job_problems(job: &str) -> Vec<String> {
    let lines: Vec<&str> = job.lines().collect();
    let mut problems = Vec::new();
    if let Some(i) = lines.iter().position(|l| runs_program(l, "cpanm")) {
        let before = lines[..i].join("\n");
        if !before.contains("install -y cpanminus") {
            problems.push("cpanm is not installed".to_string());
        }
        if !before.contains("PERL5LIB=") || !before.contains("GITHUB_ENV") {
            problems.push("cpanm has no PERL5LIB in GITHUB_ENV".to_string());
        }
    }
    let pytest = lines.iter().position(|l| {
        !l.contains("pip install") && (l.contains("-m pytest") || runs_program(l, "pytest"))
    });
    if let Some(i) = pytest {
        if !lines[..i]
            .iter()
            .any(|l| l.contains("pip install") && l.contains("pytest"))
        {
            problems.push("pytest is not installed".to_string());
        }
    }
    let java = lines.iter().position(|line| {
        ["javac", "java", "mvn"]
            .iter()
            .any(|program| runs_program(line, program))
    });
    if let Some(i) = java {
        if !lines[..i].iter().any(|l| l.contains("actions/setup-java@")) {
            problems.push("java is used with no earlier setup-java step".to_string());
        }
    }
    problems
}

#[test]
fn every_lib_name_is_defined() {
    let Some(dir) = workflows_dir() else { return };
    for (name, text) in workflow_files(&dir) {
        let missing = undefined_lib_names(&text);
        assert!(missing.is_empty(), "{name}: undefined {missing:?}");
    }
}

#[test]
fn undefined_lib_name_fails_and_is_named() {
    let text = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_B".to_string()]);
}

#[test]
fn every_job_installs_the_programs_it_calls() {
    let Some(dir) = workflows_dir() else { return };
    for (name, text) in workflow_files(&dir) {
        for (job, body) in jobs(&text) {
            let problems = job_problems(&body);
            assert!(problems.is_empty(), "{name} job {job}: {problems:?}");
        }
    }
}

#[test]
fn a_job_without_its_install_step_is_found() {
    let bad = "    steps:\n      - run: cpanm --notest X\n      - run: python -m pytest\n      - run: javac A.java\n";
    assert_eq!(job_problems(bad).len(), 4);
}

#[test]
fn installation_after_use_is_rejected() {
    let bad = "    steps:\n      - run: cpanm --notest X\n      - run: sudo apt-get install -y cpanminus\n      - run: echo PERL5LIB=x >> $GITHUB_ENV\n      - run: python -m pytest\n      - run: python -m pip install pytest\n      - run: javac A.java\n      - uses: actions/setup-java@pin\n";
    let problems = job_problems(bad);
    assert_eq!(problems.len(), 4, "{problems:?}");
    assert!(problems.iter().any(|p| p.contains("earlier setup-java")));
}

/// The `run:` text of the step `name` in the workflow text.
fn step_run(text: &str, name: &str) -> String {
    let mut lines = text.lines();
    let head = format!("- name: {name}");
    lines
        .by_ref()
        .find(|l| l.trim_start().starts_with(&head))
        .expect("step");
    let mut out = String::new();
    let mut inside = false;
    for l in lines {
        if inside {
            if let Some(rest) = l.strip_prefix("          ") {
                out.push_str(rest);
                out.push('\n');
            } else if !l.trim().is_empty() {
                break;
            }
        } else if l.trim() == "run: |" {
            inside = true;
        }
    }
    out
}

fn tag_step_passes(tag: &str) -> bool {
    let text = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/cpan.yml"),
    )
    .expect("cpan.yml");
    let script = step_run(&text, "Verify the tag version and check MetaCPAN");
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("cpan-tag-{tag}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("dist")).expect("dist");
    fs::create_dir_all(dir.join("bin")).expect("bin");
    fs::write(dir.join("dist/Math-RiceMath-Steam-v0.2.0.tar.gz"), "").expect("tarball");
    fs::write(dir.join("bin/curl"), "#!/bin/sh\necho 404\n").expect("curl stub");
    Command::new("chmod")
        .arg("+x")
        .arg(dir.join("bin/curl"))
        .status()
        .expect("chmod");
    fs::write(dir.join("env"), "").expect("env file");
    let path = format!(
        "{}:{}",
        dir.join("bin").display(),
        std::env::var("PATH").unwrap_or_default()
    );
    Command::new("bash")
        .arg("-ec")
        .arg(&script)
        .current_dir(&dir)
        .env("TAG", tag)
        .env("PATH", path)
        .env("GITHUB_ENV", dir.join("env"))
        .output()
        .expect("bash runs")
        .status
        .success()
}

#[test]
fn tag_step_accepts_matching_tags_and_rejects_others() {
    if workflows_dir().is_none() || !tool_present("bash", "--version") {
        return;
    }
    assert!(tag_step_passes("v0.2.0"));
    assert!(tag_step_passes("perl-v0.2.0"));
    assert!(!tag_step_passes("v0.2.1"));
}
