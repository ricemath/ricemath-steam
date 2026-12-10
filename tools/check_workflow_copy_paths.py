"""Gate check: no job copies two files to the same path under python/ from before-script-linux.

Run as: python3 -I tools/check_workflow_copy_paths.py [FILE ...]
        python3 -I tools/check_workflow_copy_paths.py --self-test

Without FILE it reads every .github/workflows/*.yml. It reads line by line (no YAML library).
Two build steps of one job that copy to the same destination under python/ share a checkout,
and a build container cannot replace a file that another container wrote.
"""

import re
import sys
from pathlib import Path

JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP_RE = re.compile(r"^      - ")
BEFORE_RE = re.compile(r"^\s+before-script-linux:\s*(.*)$")
WORKDIR_RE = re.compile(r"^\s+working-directory:\s*(\S+)")
CP_RE = re.compile(r"\bcp\s+(?:-\S+\s+)*\S+\s+(\S+)")


def destinations(lines: list[str]) -> list[tuple[str, int, str, int]]:
    """Return [(job, step_index, path, line_no)] of cp destinations under python/."""
    found = []
    job = None
    step = -1
    workdir = ""
    in_before = False
    for number, line in enumerate(lines, 1):
        match = JOB_RE.match(line)
        if match:
            job, step, workdir, in_before = match.group(1), -1, "", False
            continue
        if STEP_RE.match(line):
            step += 1
            workdir, in_before = "", False
        match = WORKDIR_RE.match(line)
        if match:
            workdir = match.group(1)
        match = BEFORE_RE.match(line)
        if match:
            in_before = True
            text = match.group(1)
        elif in_before and line.startswith("          "):
            text = line
        else:
            in_before = in_before and not line.strip()
            continue
        for dest in CP_RE.findall(text):
            path = dest if workdir in ("", ".") else f"{workdir}/{dest}"
            if path.startswith("python/") or workdir == "python":
                full = path if path.startswith("python/") else f"python/{dest}"
                full = full.rstrip("/")
                found.append((job, step, full, number))
    return found


def check(name: str, text: str) -> list[str]:
    """Return a list of error strings for one workflow text."""
    seen = {}
    errors = []
    for job, step, path, number in destinations(text.splitlines()):
        key = (job, path)
        if key in seen and seen[key][0] != step:
            errors.append(
                f"{name}:{number}: job {job} copies to {path} in two steps "
                f"(first at line {seen[key][1]})"
            )
        seen.setdefault(key, (step, number))
    return errors


GOOD = """jobs:
  a:
    steps:
      - name: one
        with:
          working-directory: python
          before-script-linux: >-
            cp ../x/lib.so pyrmathsteam/_lib/
"""
BAD = (
    GOOD
    + """      - name: two
        with:
          working-directory: python
          before-script-linux: >-
            cp ../y/lib.so pyrmathsteam/_lib/
"""
)
OTHER_JOB = (
    GOOD
    + """  b:
    steps:
      - name: two
        with:
          working-directory: python
          before-script-linux: >-
            cp ../y/lib.so pyrmathsteam/_lib/
"""
)


def self_test() -> None:
    """Check the good and bad workflow samples."""
    assert not check("good", GOOD)
    assert check("bad", BAD)
    assert not check("other", OTHER_JOB)
    print("self-test ok")


def main(argv: list[str]) -> int:
    """Run the check on the given files, or on every workflow file."""
    if argv == ["--self-test"]:
        self_test()
        return 0
    files = [Path(a) for a in argv] or sorted(Path(".github/workflows").glob("*.yml"))
    errors = []
    for file in files:
        errors += check(str(file), file.read_text(encoding="utf-8"))
    for error in errors:
        sys.stderr.write(f"gate: ERROR: {error}\n")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
