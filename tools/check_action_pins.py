"""Gate check of GitHub workflow action pins (standard library only).

Run as: python3 -I tools/check_action_pins.py

Reads every .github/workflows/*.yml and *.yaml file and fails when:
- a file pins pypa/gh-action-pypi-publish to commit aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b,
  which does not exist in that repository (the real v1.14.3 tag is
  7245906fb61fa33a13554f9d5fb856fe61758086);
- a `uses: owner/repo@<ref>` line has a ref that looks like a commit (only hex digits,
  7 or more) but is not exactly 40 lowercase hex characters.

The gate makes no network call. The --self-test option checks the bad pin, a short sha
and a correct file without touching the repository.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BAD_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PIN = "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
USES = re.compile(r"^\s*-?\s*uses:\s*([^\s#]+)")
HEX_LIKE = re.compile(r"^[0-9a-fA-F]{7,}$")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
SEMVER_ACTION = "obi1kenobi/cargo-semver-checks-action@ca1782ea2c032f531b2c3fc696c447fa4962536d"


def problems_in(name: str, text: str) -> list[str]:
    """Return one 'name:line: message' string per bad pin line of one file's text."""
    found: list[str] = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PIN in line:
            found.append(
                f"{name}:{number}: pins {BAD_PIN}, a commit that does not exist; "
                f"use {GOOD_PIN} # v1.14.3"
            )
            continue
        match = USES.match(line)
        if not match or "@" not in match.group(1):
            continue
        ref = match.group(1).split("@", 1)[1]
        if HEX_LIKE.match(ref) and not FULL_SHA.match(ref):
            found.append(
                f"{name}:{number}: action ref {ref!r} is not a 40-character "
                "lowercase hex commit sha"
            )
    return found


def release_semver_problem(text: str) -> str | None:
    """Check the crate release job for a pinned compatibility check before publishing."""
    lines = text.splitlines()
    start = next((i for i, line in enumerate(lines) if line == "  publish-crate:"), None)
    if start is None:
        return None
    end = next(
        (i for i in range(start + 1, len(lines)) if re.match(r"^  [A-Za-z0-9_-]+:\s*$", lines[i])),
        len(lines),
    )
    job = "\n".join(lines[start:end])
    action = re.search(r"uses:\s*([^\s#]*cargo-semver-checks-action[^\s#]*)", job)
    package = "package: ricemath-steam" in job
    publish = job.find("cargo publish")
    semver = job.find("cargo-semver-checks-action")
    if (
        action is None
        or action.group(1) != SEMVER_ACTION
        or not package
        or semver < 0
        or publish < 0
        or semver > publish
    ):
        return "publish-crate: missing pinned cargo-semver-checks-action with package: ricemath-steam before cargo publish"
    return None


def workflow_files() -> list[pathlib.Path]:
    """Return the workflow files of this repository, sorted by name."""
    folder = ROOT / ".github" / "workflows"
    if not folder.is_dir():
        return []
    return sorted(p for p in folder.iterdir() if p.suffix in (".yml", ".yaml"))


def self_test() -> str | None:
    """Return None when the three self-test cases hold, otherwise a message."""
    bad = "steps:\n  - uses: " + BAD_PIN + " # v1.14.3\n"
    short = "steps:\n  - uses: actions/checkout@7245906\n"
    good = (
        "steps:\n"
        "  - uses: actions/checkout@7245906fb61fa33a13554f9d5fb856fe61758086 # v4\n"
        "  - uses: " + GOOD_PIN + " # v1.14.3\n"
        "  - uses: actions/setup-python@v5\n"
    )
    bad_found = problems_in("bad.yml", bad)
    if len(bad_found) != 1 or ":2:" not in bad_found[0]:
        return "self-test: the bad pin was not reported on line 2"
    if len(problems_in("short.yml", short)) != 1:
        return "self-test: the short sha was not reported"
    if problems_in("good.yml", good):
        return "self-test: the correct file was reported"
    release_good = (
        "jobs:\n  publish-crate:\n    steps:\n"
        f"      - uses: {SEMVER_ACTION} # v2.10\n"
        "        with:\n          package: ricemath-steam\n"
        "      - run: cargo publish --locked\n"
    )
    release_bad = release_good.replace(
        f"      - uses: {SEMVER_ACTION} # v2.10\n        with:\n          package: ricemath-steam\n", ""
    )
    if release_semver_problem(release_good):
        return "self-test: valid publish-crate semver step was rejected"
    problem = release_semver_problem(release_bad)
    if problem is None or "publish-crate" not in problem:
        return "self-test: missing semver step did not name publish-crate"
    return None


def main(argv: list[str]) -> int:
    """Run the self-test or check the repository's workflow files; return the exit code."""
    if "--self-test" in argv:
        error = self_test()
        if error:
            print(f"check_action_pins: {error}", file=sys.stderr)
            return 1
        print("check_action_pins: self-test ok")
        return 0
    problems: list[str] = []
    files = workflow_files()
    for path in files:
        text = path.read_text(encoding="utf-8")
        problems.extend(problems_in(str(path.relative_to(ROOT)), text))
        if path.name == "release.yml":
            problem = release_semver_problem(text)
            if problem:
                problems.append(f"{path.relative_to(ROOT)}: {problem}")
    for problem in problems:
        print(f"check_action_pins: {problem}", file=sys.stderr)
    if problems:
        return 1
    print(f"check_action_pins: {len(files)} workflow file(s) ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
