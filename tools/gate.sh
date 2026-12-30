#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
# Tool folders this gate used to add in later steps, once, before any build.
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$PATH:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export CARGO_NET_OFFLINE=true
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed target
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r target; do
    if [ "$target" = "$1" ]; then return 0; fi
  done <<< "$installed"
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in aarch64-linux-gnu-gcc qemu-aarch64 c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"

_gate_path=${BASH_SOURCE[0]:-$0}
cd -- "${_gate_path%/*}/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
J="-j 2"
step() { printf '\n== %s\n' "$*"; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "vendored ricemath-core matches its SNAPSHOT"
python3 tools/check_core_snapshot.py
python3 tools/check_core_snapshot.py --self-test

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
shopt -s nullglob
for workflow in .github/workflows/*.yml; do
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses: ]]; then
      if [[ ! "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[[:alnum:]_.-]+/[[:alnum:]_.-]+(/[[:alnum:]_./-]+)?@[[:xdigit:]]{40}[[:space:]]+#[[:space:]]+[^[:space:]].*$ ]]; then
        fail "workflow action must use a full commit hash and tag comment: $workflow: $line"
      fi
    fi
  done < "$workflow"
done
shopt -u nullglob

step "no retired macOS runners in workflows (macos-13, macos-14)"
if grep -n -E 'macos-1[34]([^0-9]|$)' .github/workflows/*.yml; then
  fail "workflow names a retired macOS runner (macos-13 or macos-14); use macos-15-intel or macos-15"
fi

step "wheels publish job: trigger, environment, id-token, version check"
python3 -I - <<'GATEPY'
import re
import sys
from pathlib import Path


def fail(message):
    sys.stderr.write(f"gate: ERROR: {message}\n")
    raise SystemExit(1)


def main():
    lines = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8").splitlines()
    if "on:" not in lines:
        fail("wheels.yml has no on: trigger")
    on_index = lines.index("on:")
    trigger = []
    for line in lines[on_index + 1:]:
        if line and not line.startswith(" "):
            break
        trigger.append(line)
    trigger_text = "\n".join(trigger)
    if 'tags: ["py-v*"]' not in trigger_text:
        fail("wheels.yml must trigger on tags py-v*")
    if re.search(r'"v\*"', trigger_text):
        fail("wheels.yml still has a v* tag trigger")
    if "workflow_dispatch" not in trigger_text:
        fail("wheels.yml must keep workflow_dispatch")
    jobs = {}
    current = None
    in_jobs = False
    for line in lines:
        if line == "jobs:":
            in_jobs = True
            continue
        if not in_jobs:
            continue
        match = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)
        if match:
            current = match.group(1)
            jobs[current] = []
        elif current is not None:
            jobs[current].append(line)
    if "publish" not in jobs:
        fail("wheels.yml has no publish job")
    # A job whose artifacts are all named extra- is not published: publish need not wait for it.
    build_jobs = []
    extra_jobs = []
    for name, body in jobs.items():
        artifacts = re.findall(r"^          name: ((?:wheels|extra)-.+?)\s*$", "\n".join(body), re.M)
        if name == "publish":
            continue
        if artifacts and all(a.startswith("extra-") for a in artifacts):
            extra_jobs.append(name)
        else:
            build_jobs.append(name)
    for needed in ("sdist", "freethreaded"):
        if needed not in extra_jobs:
            fail(f"wheels.yml has no job {needed} with extra- artifacts")
    if not build_jobs:
        fail("wheels.yml has no build job")
    publish = "\n".join(jobs["publish"])
    needs = re.search(r"^    needs:\s*(.+)$", publish, re.M)
    if not needs or not all(name in needs.group(1) for name in build_jobs):
        fail("publish job does not need the build jobs")
    if "startsWith(github.ref, 'refs/tags/py-v')" not in publish:
        fail("publish job is not limited to refs/tags/py-v")
    if "runs-on: ubuntu-24.04" not in publish:
        fail("publish job does not run on ubuntu-24.04")
    if not re.search(r"^      name: pypi\s*$", publish, re.M):
        fail("publish job environment is not pypi")
    if "url: https://pypi.org/p/pyrmathsteam" not in publish:
        fail("publish job environment url does not name pyrmathsteam")
    if "pypa/gh-action-pypi-publish@" not in publish or "packages-dir: dist" not in publish:
        fail("publish job does not publish with pypa/gh-action-pypi-publish from dist")
    if "python/pyproject.toml" not in publish or 'tag#py-v' not in publish:
        fail("publish job has no version check against the tag")
    if "pyrmathsteam-" not in publish:
        fail("publish job does not check the dist file names")
    if "wheels-*" not in publish or "extra-" in publish:
        fail("publish job must take only wheels-* artifacts")
    if "id-token: write" not in publish:
        fail("publish job lacks id-token: write")
    for name, body in jobs.items():
        if name != "publish" and "id-token" in "\n".join(body):
            fail(f"job {name} has id-token; only publish may")


main()
GATEPY

step "no job copies two files to one path under python/ from before-script-linux"
python3 -I tools/check_workflow_copy_paths.py --self-test
python3 -I tools/check_workflow_copy_paths.py

step "Python package version equals the crate version"
python3 -I - <<'VERSIONPY'
import sys
import tomllib
from pathlib import Path


def main():
    crate = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    python = tomllib.loads(Path("python/pyproject.toml").read_text(encoding="utf-8"))["project"]["version"]
    if python != crate:
        sys.stderr.write(f"gate: ERROR: python/pyproject.toml version {python} differs from Cargo.toml version {crate}\n")
        raise SystemExit(1)


main()
VERSIONPY

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import sys
from pathlib import Path

OWNER_KEYS = ("orcid", "doi", "date-released")


def fail(message):
    sys.stderr.write(f"gate: ERROR: {message}\n")
    raise SystemExit(1)


def unquote(value):
    text = value.strip()
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "\"'":
        return text[1:-1]
    return text


def parse_citation(text):
    top = {}
    owners = []
    for raw in text.splitlines():
        stripped = raw.strip()
        if not stripped or stripped.startswith("#"):
            continue
        if ":" not in stripped:
            continue
        key, value = stripped.split(":", 1)
        key = key.strip()
        if key in OWNER_KEYS:
            owners.append((key, unquote(value)))
        if raw[:1] not in (" ", "\t") and key not in top:
            top[key] = unquote(value)
    return top, owners


def main():
    root = Path(".")
    citation_path = root / "CITATION.cff"
    zenodo_path = root / ".zenodo.json"
    if not citation_path.is_file():
        fail("CITATION.cff is missing")
    if not zenodo_path.is_file():
        fail(".zenodo.json is missing")
    top, owners = parse_citation(citation_path.read_text(encoding="utf-8"))
    if top.get("cff-version") != "1.2.0":
        fail("CITATION.cff cff-version is not 1.2.0")
    title = top.get("title", "")
    if not title:
        fail("CITATION.cff title is missing")
    if top.get("license") != "MIT OR Apache-2.0":
        fail('CITATION.cff license is not "MIT OR Apache-2.0"')
    for key, value in owners:
        if value != "":
            fail(f"CITATION.cff {key} is not empty")
    try:
        zenodo = json.loads(zenodo_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        fail(f".zenodo.json is not JSON: {exc}")
    if not isinstance(zenodo, dict):
        fail(".zenodo.json is not a JSON object")
    if zenodo.get("title") != title:
        fail(".zenodo.json title does not equal the CITATION.cff title")
    if zenodo.get("license") != "MIT OR Apache-2.0":
        fail(".zenodo.json license is not MIT OR Apache-2.0")
    for key in ("doi", "publication_date"):
        if zenodo.get(key) != "":
            fail(f".zenodo.json {key} is not empty")
    creators = zenodo.get("creators")
    if not isinstance(creators, list) or not creators:
        fail(".zenodo.json creators is missing")
    for index, creator in enumerate(creators):
        if not isinstance(creator, dict) or creator.get("orcid") != "":
            fail(f".zenodo.json creators[{index}] orcid is not empty")


if __name__ == "__main__":
    main()
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
import subprocess
import sys
import tarfile
import tempfile

FIXED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/", "benches/")
# Paths outside FOLDERS that the crate or a test reads; a name that ends in "/" is a folder.
EXTRA = ("docs/guide/bulk-data.md",)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    sys.stderr.write(f"gate: ERROR: crates.io package: {message}\n")
    raise SystemExit(1)


def allowed(path):
    if path in FIXED or path.startswith(FOLDERS):
        return True
    return any(path == e or (e.endswith("/") and path.startswith(e)) for e in EXTRA)


def main():
    command = ["cargo", "package", "--list", "--allow-dirty", "--offline"]
    try:
        done = subprocess.run(command, capture_output=True, text=True, check=False)
    except OSError as exc:
        fail(f"cargo package --list did not run: {exc}")
    if done.returncode != 0:
        fail(f"cargo package --list failed (exit {done.returncode}): {done.stderr.strip()}")
    paths = [line.strip() for line in done.stdout.splitlines() if line.strip()]
    for path in paths:
        if not allowed(path):
            fail(f"path not allowed in the package: {path}")
    for path in REQUIRED:
        if path not in paths:
            fail(f"required path missing from the package: {path}")
    handle, archive = tempfile.mkstemp(suffix=".tar.gz")
    os.close(handle)
    try:
        with tarfile.open(archive, "w:gz") as tar:
            for path in paths:
                if os.path.isfile(path):
                    tar.add(path)
        size = os.path.getsize(archive)
    finally:
        os.remove(archive)
    if size > LIMIT:
        fail(f"archive is {size} bytes, more than {LIMIT}")
    print(f"crates.io package: {len(paths)} files, archive {size} bytes")


if __name__ == "__main__":
    main()
PY

step "crates.io package: unpack it in an empty folder and run its tests there (no python3, node, git)"
# The core crate 0.1.3 is not on crates.io yet and cargo ignores [patch.crates-io] of a packaged manifest:
# the --config patch and the copy of vendor/generated/num-core into the unpacked folder are for this test only.
PATCH_CFG='patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
PKG_REPO=$PWD
cargo package --no-verify --allow-dirty --offline --config "$PATCH_CFG" || fail "cargo package failed"
shopt -s nullglob
PKG_FILES=("$PKG_REPO"/target/package/ricemath-steam-*.crate)
shopt -u nullglob
[ "${#PKG_FILES[@]}" -eq 1 ] || fail "expected exactly one .crate file of ricemath-steam, found ${#PKG_FILES[@]}"
PKG_TMP=$(mktemp -d)
PKG_BIN=$(mktemp -d)
tar -xzf "${PKG_FILES[0]}" -C "$PKG_TMP"
PKG_DIR=("$PKG_TMP"/ricemath-steam-*)
[ "${#PKG_DIR[@]}" -eq 1 ] || fail "the package did not unpack to one folder"
mkdir -p "${PKG_DIR[0]}/vendor/generated"
cp -r "$PKG_REPO/vendor/generated/num-core" "${PKG_DIR[0]}/vendor/generated/num-core"
for tool in cargo rustc cc gcc ld as ar; do
  tool_path=$(command -v "$tool") || continue
  ln -s "$tool_path" "$PKG_BIN/$tool"
done
CARGO_BIN=$(command -v cargo)
(
  cd "${PKG_DIR[0]}"
  PATH="$PKG_BIN" CARGO_TARGET_DIR="$PKG_REPO/target/package-test" \
    "$CARGO_BIN" test --offline --config "$PATCH_CFG" 2>&1 | tee "$PKG_TMP/test.log"
  exit "${PIPESTATUS[0]}"
) || fail "tests in the unpacked package failed"
PKG_RUN=$(grep -E '^test result: ok\. [0-9]+ passed' "$PKG_TMP/test.log" | awk '{n += $4} END {print n + 0}')
[ "$PKG_RUN" -gt 0 ] || fail "no test ran in the unpacked package"
echo "package tests: $PKG_RUN passed"

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
step "third-party notices: NOTICE has the licence texts of the compiled crates"
python3 -I tools/third_party_notices.py --check
cmp NOTICE go/NOTICE
grep -q "NOTICE" wasm/build-npm.sh || fail "wasm/build-npm.sh does not copy NOTICE into the npm package"
grep -q "NOTICE" .github/workflows/c-release.yml || fail "c-release.yml does not copy NOTICE into the C archive"

python3 -I tools/check_fixtures.py

step "fixture headers name oracle versions that PROVENANCE.md states (SVERIF F7)"
for fixture in tests/fixtures/values.tsv tests/fixtures/values_f32.tsv; do
  header=$(head -n 1 "$fixture")
  [[ "$header" =~ mpmath\ ([0-9.]+)\;\ numpy\ ([0-9.]+) ]] || fail "$fixture: header names no mpmath and numpy version"
  grep -q "with mpmath ${BASH_REMATCH[1]}" PROVENANCE.md || fail "$fixture: PROVENANCE.md does not state mpmath ${BASH_REMATCH[1]}"
  grep -q "and numpy ${BASH_REMATCH[2]}" PROVENANCE.md || fail "$fixture: PROVENANCE.md does not state numpy ${BASH_REMATCH[2]}"
  grep -q "${fixture##*/}" PROVENANCE.md || fail "$fixture: PROVENANCE.md does not name this file"
done

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "bulk table: every fitting function is in it, each has a citation or a listed gap (standard-library check)"
python3 -I tools/check_bulk.py

step "bulk documents: facts, Sources lines, guide links equal the code (standard-library check)"
python3 -I tools/check_bulk_docs.py

step "bibliography register: entries, methods, gaps, generated files (standard-library check)"
python3 -I tools/bibliography.py --check

step "user pages: function sections, plain words, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "user text: no plan rows, task names or internal words on user pages (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "workflow action pins name existing commits (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm workflow publishes only from a tag in environment npm (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "each public function has its rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
# File guards that stay: no C files, no JavaScript files, excel/tools/addin.mjs, excel/manifest.xml.
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi

step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "library builds with the minimum Rust version of Cargo.toml (rust-version)"
MSRV=$(sed -n 's/^rust-version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)
[ -n "$MSRV" ] || fail "Cargo.toml states no rust-version"
if rustup toolchain list | awk '{print $1}' | grep -Eq "^${MSRV//./\\.}(\\.[0-9]+)?-"; then
  RUSTUP_TOOLCHAIN="$MSRV" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
  printf 'minimum Rust version check ran with toolchain %s\n' "$MSRV"
elif [ "${CI:-}" = "true" ]; then
  fail "Rust toolchain $MSRV (rust-version of Cargo.toml) is not installed; CI requires it"
else
  printf 'minimum Rust version check was NOT run: Rust toolchain %s is not installed\n' "$MSRV"
fi

step "cargo test"
cargo test --offline --locked $J --workspace

step "Ada: every uncertainty form of the C header has an Ada overload or a reason"
cargo test --offline --locked $J --test ada_uncertain_coverage

step "Ada: AUnit tests of the library, clean build and run from the repository root (ada/)"
require_tool gprbuild
GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
export GPR_PROJECT_PATH
aunit_found=0
IFS=: read -r -a ada_gpr_dirs <<< "$GPR_PROJECT_PATH"
for ada_gpr_dir in "${ada_gpr_dirs[@]}"; do
  if [ -n "$ada_gpr_dir" ] && [ -f "$ada_gpr_dir/aunit.gpr" ]; then aunit_found=1; fi
done
if [ "$aunit_found" -ne 1 ]; then fail "required Ada library AUnit (aunit.gpr) is not found in GPR_PROJECT_PATH=$GPR_PROJECT_PATH"; fi
rm -rf target/ada-obj
gprbuild -P ada/tests/ricemath_steam_tests.gpr -XRICEMATH_ADA_OBJ="$PWD/target/ada-obj" -j2 -q
ada_status=0
target/ada-obj/tests/test_runner > target/ada-run.txt 2>&1 || ada_status=$?
cat target/ada-run.txt
if [ "$ada_status" -ne 0 ]; then fail "Ada tests failed with exit status $ada_status"; fi
echo "Ada tests: run and passed, exit status 0"

step "Fortran: gfortran build of fortran/, plain example unchanged, uncertain tests against the release C library"
require_tool gfortran
cargo build --offline --locked $J --release -p ricemath-steam-capi
bash tools/fortran_check.sh

step "COBOL: cobc build, plain tests unchanged, uncertain example against the release C library"
require_tool cobc
cargo build --offline --locked $J --release -p ricemath-steam-capi
bash tools/cobol_check.sh

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo clippy and test --features simd (AVX2 kernels)"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd

step "ARM64 NEON: clippy and batch tests under QEMU"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --lib -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-steam-capi
mkdir -p target/capi

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_steam_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-steam-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_steam_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_steam_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_steam_capi -lm -o target/capi/example-shared
awk '/^<!-- expected output of capi\/examples\/example.c -->$/ {m=1; next} m==1 && /^```text$/ {m=2; next} m==2 && /^```$/ {exit} m==2 {print}' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example | diff -u target/capi/example.expected -
LD_LIBRARY_PATH=target/release target/capi/example-shared | diff -u target/capi/example.expected -

step "Java: javac -Xlint:all -Werror, plain-program tests, javadoc -Xdoclint:all (java/)"
for tool in java javac javadoc; do
  require_tool "$tool"
done
mkdir -p target/java/main target/java/test target/java/doc
javac --release 22 -Xlint:all -Werror -d target/java/main java/src/main/java/com/ricemath/steam/*.java
javac --release 22 -Xlint:all -Werror -cp target/java/main -d target/java/test java/src/test/java/com/ricemath/steam/*.java
for t in PairsTest CoverageTest ErrorTest ThreadTest ReplayTest AdditionsTest LoaderTest UncertainTest UncertainOverloadsTest PlainCallsTest UncertainReferenceTest BulkTest BulkStatsTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.steam.lib=target/release/libricemath_steam_capi.so \
    -cp target/java/main:target/java/test "com.ricemath.steam.$t"
done
javadoc -Xdoclint:all -Xwerror -quiet -d target/java/doc java/src/main/java/com/ricemath/steam/*.java

step "C#: dotnet build with no package source, dotnet format, console tests (csharp/)"
require_tool dotnet
for proj in csharp/src/RiceMath.Steam.csproj csharp/tests/RiceMath.Steam.Tests.csproj; do
  dotnet build "$proj" -c Release -p:RestoreSources=/nonexistent-package-source -nologo -v q
  dotnet format "$proj" --verify-no-changes --no-restore
done
RICEMATH_STEAM_LIB="$PWD/target/release/libricemath_steam_capi.so" \
  dotnet run --no-build -c Release --project csharp/tests/RiceMath.Steam.Tests.csproj

step "C#: dotnet pack with the C library, replay from the local package only (csharp/)"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) nuget_rid=linux-x64 ;;
  Linux-aarch64) nuget_rid=linux-arm64 ;;
  *) fail "no NuGet runtime identifier for $(uname -s)-$(uname -m)" ;;
esac
nuget_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
rm -rf target/nuget target/nuget-stage target/nuget-packages
mkdir -p "target/nuget-stage/runtimes/$nuget_rid/native" target/nuget
cp target/release/libricemath_steam_capi.so "target/nuget-stage/runtimes/$nuget_rid/native/"
dotnet pack csharp/src/RiceMath.Steam.csproj -c Release -p:RestoreSources=/nonexistent-package-source \
  -p:NativeStage="$PWD/target/nuget-stage" -o target/nuget -nologo -v q
python3 -I - "$nuget_version" "$nuget_rid" <<'GATEPY'
import re
import sys
import zipfile
from pathlib import Path

version, rid = sys.argv[1], sys.argv[2]
cargo = re.search(r'^version = "([^"]+)"', Path("Cargo.toml").read_text(encoding="utf-8"), re.M).group(1)
if version != cargo:
    sys.exit("gate: ERROR: version mismatch")
package = Path(f"target/nuget/RiceMath.Steam.{cargo}.nupkg")
if not package.is_file():
    sys.exit(f"gate: ERROR: {package} was not made; the package version differs from Cargo.toml")
with zipfile.ZipFile(package) as z:
    names = z.namelist()
    spec = z.read("RiceMath.Steam.nuspec").decode("utf-8")
for field in ("<id>RiceMath.Steam</id>", f"<version>{cargo}</version>",
              '<license type="expression">MIT OR Apache-2.0</license>',
              "<readme>README.md</readme>", "<projectUrl>https://ricemath.com/</projectUrl>"):
    if field not in spec:
        sys.exit(f"gate: ERROR: nuspec lacks {field}")
if not re.search(r'<repository [^>]*url="[^"]+"', spec):
    sys.exit("gate: ERROR: nuspec has no repository url")
if "<dependency " in spec:
    sys.exit("gate: ERROR: the package must have no dependency")
for needed in ("README.md", "lib/net10.0/RiceMath.Steam.dll", "lib/net10.0/RiceMath.Steam.xml"):
    if needed not in names:
        sys.exit(f"gate: ERROR: package lacks {needed}")
if not any(n.startswith(f"runtimes/{rid}/native/") and not n.endswith("/") for n in names):
    sys.exit(f"gate: ERROR: package has no C library for {rid}")
GATEPY
env -u RICEMATH_STEAM_LIB -u LD_LIBRARY_PATH dotnet run -c Release \
  --project csharp/package-test/RiceMath.Steam.PackageTests.csproj \
  -p:SteamPackageVersion="$nuget_version" -p:RestoreSources="$PWD/target/nuget" \
  -p:RestorePackagesPath="$PWD/target/nuget-packages" -nologo -v q

step "nuget.yml: only a v* tag publishes, pinned actions, no reusable workflow of another repository"
grep -q "tags: \['v\*'\]" .github/workflows/nuget.yml || fail "nuget.yml must trigger on v* tags"
if grep -E 'environment:|secrets\.|NUGET_API_KEY|nuget push|id-token|contents: write' .github/workflows/nuget.yml; then
  fail "nuget.yml must have no publish job, no secret and no permission above contents: read"
fi
grep -q "name: nuget-package" .github/workflows/nuget.yml || fail "nuget.yml must upload the artifact nuget-package"
grep -q "bash csharp/pack.sh" .github/workflows/nuget.yml || fail "nuget.yml must replay the package on each platform"
if grep -E 'uses:[[:space:]]+[^[:space:]]+@' .github/workflows/nuget.yml | grep -vE '@[0-9a-f]{40}( |$)'; then
  fail "nuget.yml: each action needs a full commit id"
fi

step "C#: csharp/pack.sh builds the package, checks it and replays the fixtures from it"
bash csharp/pack.sh
if grep -E 'uses:[[:space:]]+[^[:space:]]+/[^[:space:]]*\.ya?ml@' .github/workflows/nuget.yml; then
  fail "nuget.yml uses a workflow of another repository"
fi
if grep -E 'uses:[[:space:]]+ricemath/' .github/workflows/nuget.yml; then
  fail "nuget.yml uses an action of ricemath/"
fi

step "maven.yml: only a v* tag publishes, no reusable workflow of another repository"
grep -q "tags: \['v\*'\]" .github/workflows/maven.yml || fail "maven.yml must trigger on v* tags"
grep -q "environment: maven-central" .github/workflows/maven.yml || fail "maven.yml publish needs the environment maven-central"
grep -q "startsWith(github.ref, 'refs/tags/v')" .github/workflows/maven.yml || fail "maven.yml publish must test for a v* tag"
if grep -E 'uses:[[:space:]]+[^[:space:]]+/[^[:space:]]*\.ya?ml@' .github/workflows/maven.yml; then
  fail "maven.yml uses a workflow of another repository"
fi

step "Java: jar with the C library, replay from the jar, pom.xml check (java/)"
python3 -I - <<'GATEPY'
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

cargo = re.search(r'^version = "([^"]+)"', Path("Cargo.toml").read_text(encoding="utf-8"), re.M)
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
try:
    root = ET.parse("java/pom.xml").getroot()
except ET.ParseError as error:
    sys.exit(f"gate: ERROR: java/pom.xml is not well formed: {error}")
for field in ("groupId", "artifactId", "version", "name", "description", "url"):
    if root.find(f"m:{field}", ns) is None or not (root.find(f"m:{field}", ns).text or "").strip():
        sys.exit(f"gate: ERROR: java/pom.xml has no {field}")
if root.find("m:groupId", ns).text != "com.ricemath" or root.find("m:artifactId", ns).text != "ricemath-steam":
    sys.exit("gate: ERROR: java/pom.xml has the wrong coordinates")
if root.find("m:version", ns).text != cargo.group(1):
    sys.exit("gate: ERROR: java/pom.xml version differs from Cargo.toml")
if len(root.findall("m:licenses/m:license", ns)) < 2:
    sys.exit("gate: ERROR: java/pom.xml needs both licences")
for path in ("m:developers/m:developer", "m:scm/m:url"):
    if root.find(path, ns) is None:
        sys.exit(f"gate: ERROR: java/pom.xml has no {path}")
if root.find("m:dependencies", ns) is not None:
    sys.exit("gate: ERROR: java/pom.xml must have no dependency")
text = Path("java/pom.xml").read_text(encoding="utf-8")
if "maven-source-plugin" not in text or "maven-javadoc-plugin" not in text:
    sys.exit("gate: ERROR: java/pom.xml needs the source and javadoc jars")
GATEPY
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) jar_key=linux-x86_64; jar_file=libricemath_steam_capi.so ;;
  Linux-aarch64) jar_key=linux-aarch64; jar_file=libricemath_steam_capi.so ;;
  *) fail "no jar platform for $(uname -s)-$(uname -m)" ;;
esac
rm -rf target/jar
mkdir -p "target/jar/stage/native/$jar_key"
cp "target/release/$jar_file" "target/jar/stage/native/$jar_key/"
jar --create --file target/jar/ricemath-steam.jar -C target/java/main . -C target/jar/stage native
for t in LoaderTest ReplayTest; do
  env -u RICEMATH_STEAM_LIB -u LD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED \
    -cp "target/jar/ricemath-steam.jar:target/java/test" "com.ricemath.steam.$t"
done

step "Go: every uncertainty form of the C header exists in go/ (coverage test)"
cargo test --offline --locked --test go_uncertain_coverage

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for copy in go/testdata/fixtures/*; do
  name=${copy##*/}
  cmp -s "$copy" "tests/fixtures/$name" || fail "$copy differs from tests/fixtures/$name"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar HEAD go | tar -xf - -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/steam
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
mkdir -p target/wasm
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-steam-wasm
cp target/wasm32-unknown-unknown/release/ricemath_steam_wasm.wasm target/wasm/steam.wasm
node wasm/tests/check-types.mjs target/wasm/steam.wasm
node wasm/tests/new_functions.mjs target/wasm/steam.wasm
node wasm/tests/whole_state.mjs target/wasm/steam.wasm
node wasm/tests/bulk.mjs target/wasm/steam.wasm
node wasm/tests/bulk_stats.mjs target/wasm/steam.wasm
node wasm/tests/pairs.mjs target/wasm/steam.wasm
RICEMATH_STEAM_WASM=target/wasm/steam.wasm node --test wasm/tests/uncertain.mjs
cargo run --offline --locked $J --quiet -p ricemath-steam-wasm --example fixture_results > target/wasm/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-steam-wasm --example fixture_results -- --new > target/wasm/fixture_results_new.tsv
node wasm/tests/replay.mjs target/wasm/steam.wasm target/wasm/fixture_results_new.tsv
node --test wasm/tests/readme.mjs
if command -v npm >/dev/null 2>&1; then
  step "WebAssembly: npm package contains root licence files"
  RUSTUP_TOOLCHAIN=stable bash wasm/build-npm.sh --offline --locked
  mkdir -p target/wasm/npm-package
  (cd wasm/js && npm_config_cache="$PWD/../../target/npm-cache" npm pack --silent --pack-destination ../../target/wasm/npm-package >/dev/null)
  python3 -I - target/wasm/npm-package <<'NPM_LICENSES'
import sys
import tarfile
from pathlib import Path

archives = list(Path(sys.argv[1]).glob("*.tgz"))
if len(archives) != 1:
    raise SystemExit(f"expected one npm archive, found {archives}")
with tarfile.open(archives[0], "r:gz") as package:
    files = {Path(name).name: package.extractfile(name).read() for name in package.getnames() if Path(name).name in {"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}}
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if files.get(name) != Path(name).read_bytes():
        raise SystemExit(f"npm package has missing or stale {name}")
NPM_LICENSES
else
  echo "SKIPPED: npm is not installed"
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/steam.wasm > target/wasm/example.out
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ {m=1; next} m==1 && /^```text$/ {m=2; next} m==2 && /^```$/ {exit} m==2 {print}' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.out

step "Python: package lint and formatting"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: ctypes package tests against the release C library"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-steam-wasm --example fixture_results > target/python/fixture_results.tsv
RICEMATH_STEAM_RESULTS="$PWD/target/python/fixture_results.tsv" PYTHONPATH=python python3 -m pytest -q python/tests

step "bulk documents: the guide examples (statistics in the call) run and print what the guide shows"
RICEMATH_STEAM_LIB="$PWD/target/release/libricemath_steam_capi.so" PYTHONPATH=python python3 tools/check_bulk_docs.py --examples

step "first-steps notebook: the file is the generator output and each stored output agrees with the package"
python3 -I tools/gen_notebook.py --self-test
python3 -I tools/check_notebook.py --self-test
RICEMATH_STEAM_LIB="$PWD/target/release/libricemath_steam_capi.so" PYTHONPATH=python python3 -I -c 'import os, runpy, sys; sys.path.insert(0, os.environ["PYTHONPATH"]); sys.argv = ["tools/gen_notebook.py", "--check"]; runpy.run_path("tools/gen_notebook.py", run_name="__main__")'
RICEMATH_STEAM_LIB="$PWD/target/release/libricemath_steam_capi.so" PYTHONPATH=python python3 tools/check_notebook.py

step "Python: pyo3 module tests (python/pyo3)"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3-dev --all-targets -- -D warnings
cargo test --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3-dev

step "Python: maturin wheel build, install in a fresh venv, compiled module and replay"
if command -v maturin >/dev/null 2>&1; then
  cp LICENSE-MIT LICENSE-APACHE NOTICE python/
  cmp LICENSE-MIT python/LICENSE-MIT
  cmp LICENSE-APACHE python/LICENSE-APACHE
  cmp NOTICE python/NOTICE
  MATURIN=maturin bash tools/python/build_sdist.sh target/sdist
  cmp LICENSE-MIT python/LICENSE-MIT
  cmp LICENSE-APACHE python/LICENSE-APACHE
  cmp NOTICE python/NOTICE
  python3 -I -c 'import glob, tarfile
archives = glob.glob("target/sdist/pyrmathsteam-*.tar.gz")
assert len(archives) == 1, archives
names = tarfile.open(archives[0]).getnames()
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    hits = [n for n in names if n.count("/") == 1 and n.split("/")[1] == name]
    assert len(hits) == 1, (name, hits)
'
  cargo build --offline --locked $J --release -p ricemath-steam-capi
  mkdir -p python/pyrmathsteam/_lib target/wheels
  cp target/release/libricemath_steam_capi.so python/pyrmathsteam/_lib/
  find target/wheels -maxdepth 1 -name 'pyrmathsteam-*.whl' -delete
  (cd python && maturin build --release --offline $J --target-dir ../target/pyo3-wheel --out ../target/wheels -i python3)
  wheels=$(find target/wheels -maxdepth 1 -name 'pyrmathsteam-0.1.2-cp311-abi3-*.whl')
  [ "$(printf '%s\n' "$wheels" | grep -c .)" -eq 1 ] || fail "expected exactly one pyrmathsteam-0.1.2-cp311-abi3-*.whl, found: $wheels"
  case "$wheels" in *-any.whl) fail "wheel is pure (-any): $wheels" ;; esac
  python3 - "$wheels" <<'WHEEL_LICENSES'
import sys
import zipfile
from pathlib import Path

with zipfile.ZipFile(sys.argv[1]) as wheel:
    files = {Path(name).name: wheel.read(name) for name in wheel.namelist() if Path(name).name in {"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}}
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if files.get(name) != Path(name).read_bytes():
        raise SystemExit(f"wheel has missing or stale {name}")
WHEEL_LICENSES
  listing=$(python3 -m zipfile -l "$wheels")
  for member in pyrmathsteam/_lib/ pyrmathsteam/_native_pyo3.abi3.so pyrmathsteam/_functions.py pyrmathsteam/_native.py; do
    grep -qF "$member" <<< "$listing" || fail "wheel has no $member: $wheels"
  done
  python3 -m venv --clear --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install --no-deps --no-index --force-reinstall "$wheels"
  mkdir -p target/wheel-run
  (cd target/wheel-run && env -u RICEMATH_STEAM_LIB -u PYTHONPATH PYRMATHSTEAM_WHEEL=1 RICEMATH_STEAM_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
    ../wheel-venv/bin/python -m pytest -q -p no:cacheprovider "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py")
  (cd target/wheel-run && env -u RICEMATH_STEAM_LIB -u PYTHONPATH ../wheel-venv/bin/python -c \
    'import pathlib, pyrmathsteam, pyrmathsteam._native as n, pyrmathsteam._native_pyo3 as m; p = pathlib.Path(n.find()); assert p == n.wheel_path(), p; assert pyrmathsteam.region1 is m.region1; print("loaded", m.__file__, p)')
else
  echo "SKIPPED: maturin is not installed"
fi

step "Python: source package holds the Rust sources and no built library; keep.rs matches the headers"
python3 -I tools/gen_keep.py --check
rm -rf target/sdist-out 2>/dev/null || true
mkdir -p target/sdist-out
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
if ! MATURIN=maturin bash tools/python/build_sdist.sh target/sdist-out; then
  fail "maturin source distribution failed"
fi
cmp LICENSE-MIT python/LICENSE-MIT
cmp LICENSE-APACHE python/LICENSE-APACHE
cmp NOTICE python/NOTICE
python3 -I - target/sdist-out <<'GATEPY'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("pyrmathsteam-*.tar.gz"))
if len(archives) != 1:
    sys.stderr.write(f"gate: ERROR: expected one source package, found {archives}\n")
    raise SystemExit(1)
with tarfile.open(archives[0]) as tar:
    names = tar.getnames()
prefix = names[0].split("/")[0] + "/"
wanted = ("Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/Cargo.toml", "capi/src/lib.rs",
          "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
          "python/pyo3/src/keep.rs", "LICENSE-MIT", "LICENSE-APACHE")
for want in wanted:
    if prefix + want not in names:
        sys.stderr.write(f"gate: ERROR: source package has no {want}\n")
        raise SystemExit(1)
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad:
    sys.stderr.write(f"gate: ERROR: source package holds built files: {bad}\n")
    raise SystemExit(1)
GATEPY
step "Python: tools/python/build_sdist.sh builds with the licence copies in python/, and puts them back; no workflow runs maturin sdist directly"
python3 -I - "$PWD" <<'SDISTSCRIPT'
import os, pathlib, shutil, subprocess, sys, tarfile, tempfile

root = pathlib.Path(sys.argv[1])
names = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
python_dir = root / "python"
work = pathlib.Path(tempfile.mkdtemp(prefix="gate-sdist-"))
existed = {n: (python_dir / n).exists() for n in names}

def fake(name, body):
    path = work / name
    path.write_text(body, encoding="utf-8")
    return f"python3 -I {path}"

# A fake maturin: it fails when a licence copy is still in python/ (the cwd of the build), and
# otherwise writes an archive with the three licence files at its root, one time each.
ok = fake("fake_ok.py", f'''import pathlib, sys, tarfile
root = pathlib.Path({str(root)!r})
names = {names!r}
if any(pathlib.Path(n).exists() for n in names):
    sys.stderr.write("licence copy still in python/ during the build\\n")
    raise SystemExit(3)
if sys.argv[1:3] != ["sdist", "--out"]:
    raise SystemExit(4)
out = pathlib.Path(sys.argv[3])
out.mkdir(parents=True, exist_ok=True)
with tarfile.open(out / "pyrmathsteam-0.0.0.tar.gz", "w:gz") as tar:
    for n in names:
        tar.add(root / n, arcname="pyrmathsteam-0.0.0/" + n)
''')
failing = fake("fake_fail.py", "raise SystemExit(1)\n")

def run(maturin, out):
    env = dict(os.environ, MATURIN=maturin)
    return subprocess.run(["bash", str(root / "tools/python/build_sdist.sh"), str(out)],
                          env=env, capture_output=True, text=True)

def same_as_root():
    return all((python_dir / n).exists() and (python_dir / n).read_bytes() == (root / n).read_bytes()
               for n in names)

problems = []
try:
    for n in names:
        shutil.copyfile(root / n, python_dir / n)
    done = run(ok, work / "out")
    if done.returncode != 0:
        problems.append(f"script with copies failed: {done.stderr}")
    archive = work / "out" / "pyrmathsteam-0.0.0.tar.gz"
    if archive.exists():
        with tarfile.open(archive) as tar:
            listed = tar.getnames()
        for n in names:
            hits = [m for m in listed if m.count("/") == 1 and m.split("/")[1] == n]
            if len(hits) != 1:
                problems.append(f"archive has {hits} for {n}, want one")
    else:
        problems.append("script wrote no archive")
    if not same_as_root():
        problems.append("licence copies are not back in python/ after a build")

    for n in names:
        shutil.copyfile(root / n, python_dir / n)
    failed = run(failing, work / "out2")
    if failed.returncode == 0:
        problems.append("script exited 0 after a failed maturin")
    if not same_as_root():
        problems.append("licence copies are not back in python/ after a failed build")
finally:
    for n in names:
        if not existed[n]:
            (python_dir / n).unlink(missing_ok=True)
    shutil.rmtree(work, ignore_errors=True)

offenders = []
for wf in sorted((root / ".github/workflows").glob("*.yml")):
    for number, line in enumerate(wf.read_text(encoding="utf-8").splitlines(), 1):
        if "maturin sdist" in line and "build_sdist.sh" not in line:
            offenders.append(f"{wf.name}:{number}")
if offenders:
    problems.append(f"workflow runs maturin sdist directly: {offenders}")
if problems:
    for p in problems:
        sys.stderr.write(f"gate: ERROR: {p}\n")
    raise SystemExit(1)
SDISTSCRIPT
if command -v maturin >/dev/null 2>&1; then
  step "Python: install the source package with no built C library, then the replay"
  bash tools/python/sdist_install_check.sh target/sdist-out "$PWD/target/python/fixture_results.tsv"
fi
step "Python: pyo3 module checks with the free-threaded feature"
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3-dev --no-default-features --features free-threaded

step "Perl: perl -c and podchecker (perl/)"
for f in $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort); do
  perl -Iperl/lib -c "$f"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  rc=0
  out=$(podchecker -warnings -warnings "$f" 2>&1) || rc=$?
  if [ "$rc" -ne 0 ] || printf '%s\n' "$out" | grep -q '^\*\*\* \(ERROR\|WARNING\)'; then
    printf '%s\n' "$out"
    exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl_bad=$(grep -rnE '##[[:space:]]*no[[:space:]]+critic' perl | grep -vE '## no critic \([A-Za-z]+::[A-Za-z:]+\) -- ' || true)
if [ -n "$perl_bad" ]; then
  printf '%s\n' "$perl_bad"
  echo "a no critic line needs a named policy and ' -- reason'"
  exit 1
fi
find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort | xargs perlcritic --profile perl/.perlcriticrc

step "Perl: perltidy -st shows no change"
for f in $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-steam-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-steam-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_STEAM_LIB="$PWD/target/release/libricemath_steam_capi.so" RICEMATH_STEAM_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball smoke test outside the repository"
PERL_SRC="$PWD/perl"
PERL_LIB="$PWD/target/release/libricemath_steam_capi.so"
PERL_BUILD=$(mktemp -d)
PERL_UNPACK=$(mktemp -d)
cp -R "$PERL_SRC/." "$PERL_BUILD/"
(cd "$PERL_BUILD" && perl Makefile.PL && make distcheck && make distmeta && make dist)
tar -xzf "$PERL_BUILD/Math-RiceMath-Steam-v0.1.2.tar.gz" -C "$PERL_UNPACK"
(cd "$PERL_UNPACK/Math-RiceMath-Steam-v0.1.2" && perl Makefile.PL && RICEMATH_STEAM_LIB="$PERL_LIB" make test)
rm -rf "$PERL_BUILD" "$PERL_UNPACK"

step "R: header copy matches capi, package builds, testthat replay"
cmp capi/include/ricemath_steam.h r/src/ricemath_steam.h
cmp capi/include/ricemath_steam_uncertain.h r/src/ricemath_steam_uncertain.h
cmp capi/include/ricemath_steam_bulk.h r/src/ricemath_steam_bulk.h
cargo build --offline --locked $J --release -p ricemath-steam-capi
mkdir -p target/r/lib
cargo run --offline --locked $J --quiet -p ricemath-steam-wasm --example fixture_results > target/r/fixture_results.tsv
R_LIBDIR="$PWD/target/release"
R_BUILD=$(mktemp -d)
cp -R r/. "$R_BUILD/"
rm -f "$R_BUILD"/src/*.o "$R_BUILD"/src/*.so
RICEMATH_STEAM_LIB_DIR="$R_LIBDIR" R CMD INSTALL --no-test-load --library="$PWD/target/r/lib" "$R_BUILD"
rm -rf "$R_BUILD"
LD_LIBRARY_PATH="$R_LIBDIR" RICEMATH_STEAM_RESULTS="$PWD/target/r/fixture_results.tsv" \
  Rscript -e '.libPaths(c(file.path(getwd(), "target/r/lib"), .libPaths())); library(testthat); library(ricemathsteam); res <- as.data.frame(test_dir("r/tests/testthat", package = "ricemathsteam", load_package = "installed", stop_on_failure = FALSE)); if (sum(res$failed) > 0 || any(res$error)) quit(status = 1)'
LD_LIBRARY_PATH="$R_LIBDIR" Rscript -e '.libPaths(c(file.path(getwd(), "target/r/lib"), .libPaths())); source("r/examples/example.R")' | diff -u r/examples/example.expected -

MATLAB_T0=$SECONDS
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
BAD_STYLE=$(grep -rn 'mh:ignore_style' matlab --include='*.m' | grep -v -e 'mh:ignore_style -- [^ ]' || true)
BAD_JUSTIFY=$(grep -rn 'pragma Justify' matlab --include='*.m' | grep -v -E 'Justify\([a-z_]+, *"[^"]*", *"[^"]+"\)' || true)
if [ -n "$BAD_STYLE$BAD_JUSTIFY" ]; then echo "lint exception without a reason: $BAD_STYLE $BAD_JUSTIFY"; exit 1; fi
for mh in mh_style mh_lint; do
  "$mh" matlab
done
mh_metric --ci matlab

step "MATLAB: MEX gateway C lint"
MX_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $(mkoctfile -p OCTINCLUDEDIR)"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MX_INC -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MX_INC
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I"$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-steam-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_steam_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_steam_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-steam-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_STEAM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
echo "MATLAB steps: $((SECONDS - MATLAB_T0)) s"

EXCEL_T0=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ ! -f excel/tools/addin.mjs ]; then echo "SKIPPED: excel/tools/addin.mjs is not present"
else node excel/tools/addin.mjs functions-json --check; fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required Node module @types/node is missing"
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
EXCEL_BAD=$(grep -rn 'eslint-disable' excel --include='*.ts' --include='*.js' --include='*.mjs' | grep -vE '// eslint-disable-next-line [@A-Za-z0-9_/-]+ -- [^[:space:]]' || true)
if [ -n "$EXCEL_BAD" ]; then
  printf '%s\n' "$EXCEL_BAD"
  echo "eslint-disable needs a named rule and ' -- reason'"
  exit 1
fi
require_tool eslint
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required Node module typescript-eslint is missing"
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
require_tool prettier
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ ! -f excel/manifest.xml ]; then echo "SKIPPED: excel/manifest.xml is not present"
else node excel/tools/addin.mjs check-manifest; fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_STEAM_WASM="$PWD/target/wasm/steam.wasm" RICEMATH_STEAM_RESULTS="$PWD/target/wasm/fixture_results_new.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ ! -f excel/tools/addin.mjs ]; then echo "SKIPPED: excel/tools/addin.mjs is not present"
else node excel/tools/addin.mjs build target/excel/dist; fi
echo "Excel steps: $((SECONDS - EXCEL_T0)) s"

XLL_T0=$SECONDS
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
nice -n 10 cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-steam-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_NATIVE_OUTPUT=$(nice -n 10 cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-steam-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$XLL_NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_steam_capi.a"
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_steam.xll
"$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_SYSTEM=$("$XLL_CC" -print-sysroot)
XLL_SYSTEM="${XLL_SYSTEM:-/usr}/$("$XLL_CC" -dumpmachine)/include"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYSTEM"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
nice -n 10 cargo run --offline --locked $J --quiet -p ricemath-steam-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_steam.xll target/xll/fixture_results.tsv tests/fixtures
echo "XLL steps: $((SECONDS - XLL_T0)) s"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
