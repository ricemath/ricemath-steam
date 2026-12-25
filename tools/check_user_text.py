#!/usr/bin/env python3
"""Check that the text a user reads has no internal words.

Fails, with file and line, on:
  - "plan row" or "plan rows";
  - a task name: "STEAM-" and at least three more words in capitals joined by "-";
  - "Row " or "task " before a word in capitals that starts with "STEAM-".

Scanned: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/*.yaml (source, via, read, locator, note),
and the doc comments (//! and ///) of src/. Code blocks in Markdown are skipped.
Not scanned: cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/, docs/sources/.

Standard library only. Run: python3 -I tools/check_user_text.py [--self-test]
"""
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))

# Work notes in docs/ that no page links to. Each entry is a file and the reason it is not
# shown to a user. The check skips these files only.
WORK_NOTES = {
    "docs/worker-notes": "run notes of the factory; no page links to them",
}

PATTERNS = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE), "internal words 'plan row'"),
    (re.compile(r"\bSTEAM-[A-Z0-9]+(?:-[A-Z0-9]+){3,}"), "task name"),
    (re.compile(r"\b(?:Row|task) `?STEAM-[A-Z0-9-]+"), "task name after 'Row' or 'task'"),
]

SPEC_KEYS = re.compile(r"^(\s*)(source|via|read|locator|note):")


def check_line(path, lineno, text, out):
    for pattern, why in PATTERNS:
        if pattern.search(text):
            out.append("%s:%d: %s: %s" % (path, lineno, why, text.strip()))


def scan_markdown(path, out):
    fenced = False
    with open(path, encoding="utf-8") as handle:
        for lineno, text in enumerate(handle, 1):
            if text.lstrip().startswith("```"):
                fenced = not fenced
                continue
            if not fenced:
                check_line(path, lineno, text, out)


def scan_rust(path, out):
    with open(path, encoding="utf-8") as handle:
        for lineno, text in enumerate(handle, 1):
            stripped = text.lstrip()
            if stripped.startswith("//!") or stripped.startswith("///"):
                check_line(path, lineno, text, out)


def scan_spec(path, out):
    with open(path, encoding="utf-8") as handle:
        lines = handle.read().splitlines()
    for index, text in enumerate(lines):
        match = SPEC_KEYS.match(text)
        if not match:
            continue
        indent = len(match.group(1))
        check_line(path, index + 1, text, out)
        # Continuation lines: more indented than the key line.
        for follow in range(index + 1, len(lines)):
            line = lines[follow]
            if line.strip() and (len(line) - len(line.lstrip())) > indent:
                check_line(path, follow + 1, line, out)
            elif line.strip():
                break


def files_in(folder, suffix):
    found = []
    for base, dirs, names in os.walk(folder):
        dirs[:] = [d for d in dirs if d not in ("target", ".git")]
        for name in names:
            if name.endswith(suffix):
                found.append(os.path.join(base, name))
    return sorted(found)


def repo_relative(path):
    return os.path.relpath(path, ROOT).replace(os.sep, "/")


def collect(root):
    out = []
    targets = []
    for name in ("README.md", "CHANGELOG.md"):
        targets.append(os.path.join(root, name))
    for name in sorted(os.listdir(root)):
        candidate = os.path.join(root, name, "README.md")
        if os.path.isfile(candidate):
            targets.append(candidate)
    docs = os.path.join(root, "docs")
    for name in sorted(os.listdir(docs)) if os.path.isdir(docs) else []:
        if name.endswith(".md") and os.path.isfile(os.path.join(docs, name)):
            targets.append(os.path.join(docs, name))
    for sub in ("pages", "guide", "validation"):
        targets.extend(files_in(os.path.join(docs, sub), ".md"))
    for path in targets:
        if os.path.isfile(path):
            scan_markdown(repo_relative(path), out)
    for path in files_in(os.path.join(root, "spec"), ".yaml"):
        scan_spec(repo_relative(path), out)
    for path in files_in(os.path.join(root, "src"), ".rs"):
        scan_rust(repo_relative(path), out)
    return [line for line in out if not is_skipped(line)]


def is_skipped(line):
    return any(line.startswith(folder + "/") for folder in WORK_NOTES)


def self_test():
    failures = []

    def expect(text, should_fail):
        out = []
        check_line("self-test", 1, text, out)
        if bool(out) != should_fail:
            failures.append("expected fail=%s on: %s" % (should_fail, text.strip()))

    expect("the plan row names it", True)
    expect("see the plan rows of the table", True)
    expect("Row `STEAM-PROPERTY-BY-NAME-RS` is here", True)
    expect("task STEAM-SVERIF-FIX-1-SATURATION-LOWER-END", True)
    expect("name STEAM-A-B-C-D in the text", True)
    expect("the COBOL name RM-STEAM-ERROR-DETAIL is kept", False)
    expect("RM-STEAM-STATE with copybook RMSTATE", False)
    expect("The specification is in spec/state_ph.yaml.", False)
    if failures:
        for failure in failures:
            print("self-test FAILED: " + failure)
        return 1
    print("self-test passed: 8 cases")
    return 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    if self_test() != 0:
        return 1
    problems = collect(ROOT)
    for problem in problems:
        print(problem)
    if problems:
        print("check_user_text: %d line(s) with internal words" % len(problems))
        return 1
    print("check_user_text: user text is clean")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
