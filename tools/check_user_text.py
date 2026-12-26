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

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry is a folder and the reason it is not
# shown to a user. The check skips these folders only.
WORK_NOTES = {
    "docs/worker-notes": "run notes of the factory; no page links to them",
}

PATTERNS = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE), "internal words 'plan row'"),
    (re.compile(r"\bSTEAM-[A-Z0-9]+(?:-[A-Z0-9]+){3,}"), "task name"),
    (
        re.compile(r"\b(?:Row|task) `?STEAM-[A-Z0-9-]+"),
        "task name after 'Row' or 'task'",
    ),
]

SPEC_KEYS = re.compile(r"^(\s*)(source|via|read|locator|note):")


def check_line(path: str, lineno: int, text: str, out: list[str]) -> None:
    """Record one problem for each pattern that matches the line."""
    for pattern, why in PATTERNS:
        if pattern.search(text):
            out.append(f"{path}:{lineno}: {why}: {text.strip()}")


def scan_markdown(path: Path, out: list[str]) -> None:
    """Check the prose lines of a Markdown file; skip fenced code blocks."""
    fenced = False
    rel = repo_relative(path)
    with path.open(encoding="utf-8") as handle:
        for lineno, text in enumerate(handle, 1):
            if text.lstrip().startswith("```"):
                fenced = not fenced
                continue
            if not fenced:
                check_line(rel, lineno, text, out)


def scan_rust(path: Path, out: list[str]) -> None:
    """Check the doc comments of a Rust file."""
    rel = repo_relative(path)
    with path.open(encoding="utf-8") as handle:
        for lineno, text in enumerate(handle, 1):
            if text.lstrip().startswith(("//!", "///")):
                check_line(rel, lineno, text, out)


def scan_spec(path: Path, out: list[str]) -> None:
    """Check the citation fields of a spec file, including their continuation lines."""
    rel = repo_relative(path)
    lines = path.read_text(encoding="utf-8").splitlines()
    for index, text in enumerate(lines):
        match = SPEC_KEYS.match(text)
        if not match:
            continue
        indent = len(match.group(1))
        check_line(rel, index + 1, text, out)
        # Continuation lines: more indented than the key line.
        for follow in range(index + 1, len(lines)):
            line = lines[follow]
            if not line.strip():
                continue
            if (len(line) - len(line.lstrip())) <= indent:
                break
            check_line(rel, follow + 1, line, out)


def files_in(folder: Path, suffix: str) -> list[Path]:
    """Return the files under a folder with a suffix, skipping build output."""
    found: list[Path] = []
    if not folder.is_dir():
        return found
    for path in sorted(folder.rglob(f"*{suffix}")):
        if "target" in path.parts or ".git" in path.parts:
            continue
        if path.is_file():
            found.append(path)
    return found


def repo_relative(path: Path) -> str:
    """Return the path relative to the repository root, with forward slashes."""
    return path.resolve().relative_to(ROOT).as_posix()


def markdown_targets(root: Path) -> list[Path]:
    """Return the Markdown files that a user can read."""
    targets = [root / "README.md", root / "CHANGELOG.md"]
    targets += [
        root / name / "README.md"
        for name in sorted(p.name for p in root.iterdir() if p.is_dir())
        if (root / name / "README.md").is_file()
    ]
    docs = root / "docs"
    if docs.is_dir():
        targets += sorted(p for p in docs.glob("*.md") if p.is_file())
    for sub in ("pages", "guide", "validation"):
        targets.extend(files_in(docs / sub, ".md"))
    return [path for path in targets if path.is_file()]


def skipped(line: str) -> bool:
    """Return True when a problem line lies in a work-notes folder."""
    return any(line.startswith(folder + "/") for folder in WORK_NOTES)


def collect(root: Path) -> list[str]:
    """Scan every user-facing file and return the problem lines."""
    out: list[str] = []
    for path in markdown_targets(root):
        scan_markdown(path, out)
    for path in files_in(root / "spec", ".yaml"):
        scan_spec(path, out)
    for path in files_in(root / "src", ".rs"):
        scan_rust(path, out)
    return [line for line in out if not skipped(line)]


def self_test() -> int:
    """Check the patterns on known good and bad lines."""
    failures: list[str] = []

    def expect(text: str, *, should_fail: bool) -> None:
        out: list[str] = []
        check_line("self-test", 1, text, out)
        if bool(out) != should_fail:
            failures.append(f"expected fail={should_fail} on: {text.strip()}")

    expect("the plan row names it", should_fail=True)
    expect("see the plan rows of the table", should_fail=True)
    expect("Row `STEAM-PROPERTY-BY-NAME-RS` is here", should_fail=True)
    expect("task STEAM-SVERIF-FIX-1-SATURATION-LOWER-END", should_fail=True)
    expect("name STEAM-A-B-C-D in the text", should_fail=True)
    expect("the COBOL name RM-STEAM-ERROR-DETAIL is kept", should_fail=False)
    expect("RM-STEAM-STATE with copybook RMSTATE", should_fail=False)
    expect("The specification is in spec/state_ph.yaml.", should_fail=False)
    if failures:
        for failure in failures:
            print("self-test FAILED: " + failure)
        return 1
    print("self-test passed: 8 cases")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, then the scan of the repository."""
    if "--self-test" in argv:
        return self_test()
    if self_test() != 0:
        return 1
    problems = collect(ROOT)
    for problem in problems:
        print(problem)
    if problems:
        print(f"check_user_text: {len(problems)} line(s) with internal words")
        return 1
    print("check_user_text: user text is clean")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
