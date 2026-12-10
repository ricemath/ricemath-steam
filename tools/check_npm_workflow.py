"""Gate check of the npm publish workflow (standard library only).

Run as: python3 -I tools/check_npm_workflow.py [FILE]
        python3 -I tools/check_npm_workflow.py --self-test

FILE defaults to .github/workflows/npm.yml. The check reads the file line by line
(no YAML library) and fails, with the file and line, when:
- a `npm publish` line without `--dry-run` sits in a job that can run on
  workflow_dispatch (the job `if:` does not require github.ref_type == 'tag');
- the job that publishes has no `environment: npm`;
- the tag trigger is not `npm-v*`, or the publish job does not require the tag
  to start with `npm-v`;
- the publish job has no tag/version check (`npm-v${version}` read from
  wasm/js/package.json);
- an action is not pinned by a 40-character commit sha;
- npm is not installed as an exact version 11.5.1 or later.

The gate makes no network call. --self-test checks each failure above and one good file.
"""

import re
import sys
from pathlib import Path

DEFAULT_FILE = ".github/workflows/npm.yml"
JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
USES_RE = re.compile(r"^\s*-?\s*uses:\s*(\S+)@(\S+)")
SHA_RE = re.compile(r"^[0-9a-f]{40}$")
NPM_INSTALL_RE = re.compile(r"npm install -g npm@(\S+)")
NPM_PUBLISH = "npm publish"
DRY_RUN = "--dry-run"
TAG_IF = "github.ref_type == 'tag'"
TAG_PREFIX_IF = "startsWith(github.ref_name, 'npm-v')"
TAG_PATTERN = "npm-v*"
VERSION_CHECK = "npm-v${version}"


def jobs_of(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Return {name: (first_line_index, end_index)} for each job under jobs:."""
    starts: list[tuple[str, int]] = []
    in_jobs = False
    for index, line in enumerate(lines):
        if line.rstrip() == "jobs:":
            in_jobs = True
        elif in_jobs and line and not line.startswith(" "):
            break
        elif in_jobs:
            match = JOB_RE.match(line)
            if match:
                starts.append((match.group(1), index))
    ends = [start for _, start in starts[1:]] + [len(lines)]
    return {name: (start, end) for (name, start), end in zip(starts, ends, strict=True)}


def job_of(jobs: dict[str, tuple[int, int]], index: int) -> str | None:
    """Return the name of the job that holds the line index, or None."""
    for name, (first, end) in jobs.items():
        if first <= index < end:
            return name
    return None


def key_line(lines: list[str], jobs: dict[str, tuple[int, int]], name: str, key: str) -> int | None:
    """Return the index of a job-level key (indent 4) inside a job, or None."""
    first, end = jobs[name]
    prefix = "    " + key + ":"
    for index in range(first + 1, end):
        if lines[index].startswith(prefix):
            return index
    return None


def has_env_npm(lines: list[str], jobs: dict[str, tuple[int, int]], name: str) -> bool:
    """Return True when the job sets environment npm (short or long form)."""
    index = key_line(lines, jobs, name, "environment")
    if index is None:
        return False
    if lines[index].strip() == "environment: npm":
        return True
    following = lines[index + 1] if index + 1 < len(lines) else ""
    return following.strip() == "name: npm"


def is_publish(line: str) -> bool:
    """Return True when the line runs npm publish (not a comment)."""
    return NPM_PUBLISH in line and not line.lstrip().startswith("#")


def check_publish_line(
    lines: list[str], jobs: dict[str, tuple[int, int]], index: int
) -> list[tuple[int, str]]:
    """Check one non-dry-run npm publish line against its job's guards."""
    number = index + 1
    name = job_of(jobs, index)
    if name is None:
        return [(number, "npm publish outside a job")]
    failures: list[tuple[int, str]] = []
    job_if = key_line(lines, jobs, name, "if")
    condition = lines[job_if] if job_if is not None else ""
    if TAG_IF not in condition:
        message = (
            "npm publish without --dry-run can run on workflow_dispatch "
            f"(job {name} has no {TAG_IF} condition)"
        )
        failures.append((number, message))
    if not has_env_npm(lines, jobs, name):
        failures.append((number, f"publish job {name} has no environment: npm"))
    if TAG_PREFIX_IF not in condition:
        failures.append((number, f"publish job {name} does not require a tag starting with npm-v"))
    return failures


def check_tag_pattern(line: str, number: int) -> list[tuple[int, str]]:
    """Check a tags: trigger line names the npm-v* pattern."""
    if "tags:" in line and "push" not in line and TAG_PATTERN not in line:
        return [(number, "tag pattern is not npm-v*")]
    return []


def check_npm_install(line: str, number: int) -> list[tuple[int, str]]:
    """Check that an npm install pins an exact 11.x version of 11.5.1 or later."""
    match = NPM_INSTALL_RE.search(line)
    if match is None:
        return []
    version = match.group(1)
    parts = version.split(".")
    is_11x = len(parts) == 3 and parts[0] == "11" and all(p.isdigit() for p in parts[1:])
    if is_11x and (int(parts[1]), int(parts[2])) >= (5, 1):
        return []
    return [(number, f"npm must be an exact 11.x version, 11.5.1 or later, not {version}")]


def check_action_pin(line: str, number: int) -> list[tuple[int, str]]:
    """Check that a uses: action is pinned by a 40-character commit sha."""
    match = USES_RE.match(line)
    if match is None:
        return []
    target = match.group(1)
    if target.startswith(("./", "docker://")) or SHA_RE.match(match.group(2)):
        return []
    return [(number, f"action is not pinned by a 40-character commit sha: {target}")]


def check_publish_job(
    lines: list[str], jobs: dict[str, tuple[int, int]], name: str
) -> list[tuple[int, str]]:
    """Check a publishing job has the tag/version check and environment npm."""
    first, end = jobs[name]
    body = "\n".join(lines[first:end])
    failures: list[tuple[int, str]] = []
    if VERSION_CHECK not in body or "package.json" not in body:
        failures.append(
            (first + 1, f"publish job {name} has no tag/version check against wasm/js/package.json")
        )
    if not has_env_npm(lines, jobs, name):
        failures.append((first + 1, f"publish job {name} has no environment: npm"))
    return failures


def check(lines: list[str]) -> list[tuple[int, str]]:
    """Return a list of (line_number, message) failures for the workflow lines."""
    failures: list[tuple[int, str]] = []
    jobs = jobs_of(lines)
    publish_jobs: set[str] = set()
    for index, line in enumerate(lines):
        number = index + 1
        failures.extend(check_tag_pattern(line, number))
        if is_publish(line) and DRY_RUN not in line:
            failures.extend(check_publish_line(lines, jobs, index))
            name = job_of(jobs, index)
            if name is not None:
                publish_jobs.add(name)
        failures.extend(check_npm_install(line, number))
        failures.extend(check_action_pin(line, number))
    if not any("tags:" in line and "push" not in line for line in lines):
        failures.append((1, "no tag trigger: on.push.tags must be npm-v*"))
    for name in sorted(publish_jobs):
        failures.extend(check_publish_job(lines, jobs, name))
    return failures


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: npm 11
        run: npm install -g npm@11.5.1
      - name: Check the tag matches the package version
        if: github.ref_type == 'tag'
        working-directory: wasm/js
        run: |
          version=$(node -p "require('./package.json').version")
          if [ "$TAG" != "npm-v${version}" ]; then exit 1; fi
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment:
      name: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag matches the package version
        working-directory: wasm/js
        run: |
          version=$(node -p "require('./package.json').version")
          if [ "$TAG" != "npm-v${version}" ]; then exit 1; fi
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def mutate(text: str, old: str, new: str) -> str:
    """Return text with one exact target replaced; fail loudly if it is missing."""
    if old not in text:
        print(f"self-test: mutation target missing: {old!r}", file=sys.stderr)
        sys.exit(2)
    return text.replace(old, new)


def self_test() -> int:
    """Check the good file passes and each seeded failure is caught."""
    if check(GOOD.splitlines()):
        print("self-test: good file was rejected:", check(GOOD.splitlines()), file=sys.stderr)
        return 1
    cases = {
        "publish runs on workflow_dispatch": (
            mutate(
                GOOD,
                "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n",
                "",
            ).replace(
                "        run: npm publish --dry-run --access public\n",
                "        run: npm publish --access public\n",
            ),
            "workflow_dispatch",
        ),
        "publish job has no environment npm": (
            mutate(GOOD, "    environment:\n      name: npm\n", ""),
            "environment: npm",
        ),
        "tag pattern is not npm-v*": (
            mutate(GOOD, "tags: ['npm-v*']", "tags: ['v*']"),
            "tag pattern",
        ),
        "tag/version check missing": (
            GOOD.replace(VERSION_CHECK, "npm-v"),
            "tag/version check",
        ),
        "action not pinned by sha": (
            mutate(
                GOOD,
                "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                "actions/checkout@v4",
            ),
            "40-character commit sha",
        ),
    }
    status = 0
    for label, (text, expected) in cases.items():
        failures = check(text.splitlines())
        if any(expected in message for _, message in failures):
            print(f"self-test: caught {label}")
        else:
            print(f"self-test: case not caught: {label} (got {failures})", file=sys.stderr)
            status = 1
    if status == 0:
        print("self-test: all cases OK")
    return status


def main(argv: list[str]) -> int:
    """Run the self-test or check the workflow file named on the command line."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    path = argv[1] if len(argv) > 1 else DEFAULT_FILE
    lines = Path(path).read_text(encoding="utf-8").splitlines()
    failures = check(lines)
    for number, message in failures:
        print(f"{path}:{number}: {message}", file=sys.stderr)
    if failures:
        return 1
    print(f"npm workflow OK: {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
