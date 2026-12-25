#!/usr/bin/env bash
# Install the Python source package into a new virtual environment with no built C library,
# then run the replay test on it. Usage: sdist_install_check.sh <folder with .tar.gz> <results file>
set -euo pipefail
dir="${1:?folder with the .tar.gz}"
results="${2:?results file}"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
results="$(cd "$(dirname "$results")" && pwd)/$(basename "$results")"
archive="$(find "$dir" -maxdepth 1 -name 'pyrmathsteam-*.tar.gz' | sort | head -n 1)"
[ -n "$archive" ] || { echo "sdist check: no .tar.gz in $dir" >&2; exit 1; }
archive="$(cd "$(dirname "$archive")" && pwd)/$(basename "$archive")"
work="$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")"
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
unset RICEMATH_STEAM_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --no-deps --no-build-isolation "$archive"
else
  mkdir "$work/src"
  tar -xzf "$archive" -C "$work/src"
  (cd "$work"/src/pyrmathsteam-*/ && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --no-deps --no-index "$work"/wheels/pyrmathsteam-*.whl
fi
mkdir "$work/run"
cd "$work/run"
package="$("$py" -c 'import importlib.util as u, pathlib; print(pathlib.Path(u.find_spec("pyrmathsteam").origin).parent)')"
if [ -e "$package/_lib" ]; then
  echo "sdist check: _lib/ exists in the install: $package/_lib" >&2
  exit 1
fi
"$py" -c '
import pathlib
import pyrmathsteam._native as n
import pyrmathsteam._native_pyo3 as m
found = pathlib.Path(n.find()).resolve()
assert found == pathlib.Path(m.__file__).resolve(), (found, m.__file__)
print("loaded", found)
'
RICEMATH_STEAM_RESULTS="$results" "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
