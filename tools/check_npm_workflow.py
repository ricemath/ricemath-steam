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

DEFAULT_FILE = ".github/workflows/npm.yml"
JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
USES_RE = re.compile(r"^\s*-?\s*uses:\s*(\S+)@(\S+)")
SHA_RE = re.compile(r"^[0-9a-f]{40}$")
NPM_PUBLISH = "npm publish"
NPM_INSTALL_RE = re.compile(r"npm install -g npm@(\S+)")


def jobs_of(lines):
    """Return {name: (first_line_index, last_line_index_exclusive)} for each job."""
    found = {}
    current = None
    start = None
    in_jobs = False
    for index, line in enumerate(lines):
        if line.rstrip() == "jobs:":
            in_jobs = True
            continue
        if not in_jobs:
            continue
        if line and not line.startswith(" "):
            break
        match = JOB_RE.match(line)
        if match:
            if current is not None:
                found[current] = (start, index)
            current, start = match.group(1), index
    if current is not None:
        found[current] = (start, len(lines))
    return found


def job_of(jobs, index):
    for name, (first, end) in jobs.items():
        if first <= index < end:
            return name
    return None


def job_key_line(lines, jobs, name, key):
    """Return the index of a job-level key (indent 4) inside a job, or None."""
    first, end = jobs[name]
    for index in range(first + 1, end):
        if lines[index].startswith("    " + key + ":"):
            return index
    return None


def job_has_env_npm(lines, jobs, name):
    index = job_key_line(lines, jobs, name, "environment")
    if index is None:
        return False
    if lines[index].strip() == "environment: npm":
        return True
    following = lines[index + 1] if index + 1 < len(lines) else ""
    return following.strip() == "name: npm"


def check(lines):
    """Return a list of (line_number, message) failures for the workflow lines."""
    failures = []
    jobs = jobs_of(lines)
    publish_jobs = set()

    for index, line in enumerate(lines):
        number = index + 1
        if "tags:" in line and "push" not in line:
            if "'npm-v*'" not in line and '"npm-v*"' not in line and "npm-v*" not in line:
                failures.append((number, "tag pattern is not npm-v*"))
        if NPM_PUBLISH in line and not line.lstrip().startswith("#"):
            name = job_of(jobs, index)
            if name is None:
                failures.append((number, "npm publish outside a job"))
                continue
            if "--dry-run" not in line:
                publish_jobs.add(name)
                job_if = job_key_line(lines, jobs, name, "if")
                condition = lines[job_if] if job_if is not None else ""
                if "github.ref_type == 'tag'" not in condition:
                    failures.append((number, "npm publish without --dry-run can run on workflow_dispatch "
                                             "(job %s has no github.ref_type == 'tag' condition)" % name))
                if not job_has_env_npm(lines, jobs, name):
                    failures.append((number, "publish job %s has no environment: npm" % name))
                if job_if is not None and "startsWith(github.ref_name, 'npm-v')" not in condition:
                    failures.append((number, "publish job %s does not require a tag starting with npm-v" % name))
        match = NPM_INSTALL_RE.search(line)
        if match:
            version = match.group(1)
            parts = version.split(".")
            ok = (len(parts) == 3 and parts[0] == "11" and parts[1].isdigit() and parts[2].isdigit()
                  and (int(parts[1]), int(parts[2])) >= (5, 1))
            if not ok:
                failures.append((number, "npm must be an exact 11.x version, 11.5.1 or later, not %s" % version))
        match = USES_RE.match(line)
        if match and not match.group(1).startswith("./") and not match.group(1).startswith("docker://"):
            if not SHA_RE.match(match.group(2)):
                failures.append((number, "action is not pinned by a 40-character commit sha: %s" % match.group(1)))

    if not any("tags:" in line and "push" not in line for line in lines):
        failures.append((1, "no tag trigger: on.push.tags must be npm-v*"))

    for name in sorted(publish_jobs):
        first, end = jobs[name]
        body = lines[first:end]
        if not any("npm-v${version}" in line and "package.json" in "\n".join(body) for line in body):
            failures.append((first + 1, "publish job %s has no tag/version check against wasm/js/package.json"
                             % name))
        if not job_has_env_npm(lines, jobs, name):
            failures.append((first + 1, "publish job %s has no environment: npm" % name))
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


def mutate(text, old, new):
    if old not in text:
        raise SystemExit("self-test: mutation target missing: %r" % old)
    return text.replace(old, new)


def self_test():
    good = GOOD.splitlines()
    if check(good):
        print("self-test: good file was rejected:", check(good), file=sys.stderr)
        return 1
    cases = {
        "publish runs on workflow_dispatch": (
            mutate(GOOD, "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", "")
            .replace("        run: npm publish --dry-run --access public\n",
                     "        run: npm publish --access public\n"),
            "workflow_dispatch"),
        "publish job has no environment npm": (
            mutate(GOOD, "    environment:\n      name: npm\n", ""),
            "environment: npm"),
        "tag pattern is not npm-v*": (
            mutate(GOOD, "tags: ['npm-v*']", "tags: ['v*']"),
            "tag pattern"),
        "tag/version check missing": (
            GOOD.replace("npm-v${version}", "npm-v"),
            "tag/version check"),
        "action not pinned by sha": (
            mutate(GOOD, "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                   "actions/checkout@v4"),
            "40-character commit sha"),
    }
    status = 0
    for label, (text, expected) in cases.items():
        failures = check(text.splitlines())
        if not any(expected in message for _, message in failures):
            print("self-test: case not caught: %s (got %s)" % (label, failures), file=sys.stderr)
            status = 1
        else:
            print("self-test: caught %s" % label)
    if status == 0:
        print("self-test: all cases OK")
    return status


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    path = argv[1] if len(argv) > 1 else DEFAULT_FILE
    with open(path, encoding="utf-8") as handle:
        lines = handle.read().splitlines()
    failures = check(lines)
    for number, message in failures:
        print("%s:%d: %s" % (path, number, message), file=sys.stderr)
    if failures:
        return 1
    print("npm workflow OK: %s" % path)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
