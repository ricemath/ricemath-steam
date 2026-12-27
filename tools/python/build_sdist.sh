#!/usr/bin/env bash
# Build the Python source package into OUT_FOLDER. The licence files are copied into python/
# for the wheel jobs, and maturin refuses them in a source package ("already added"), so this
# script moves them out of python/ for the build and puts them back on EXIT, also after a failure.
# Usage: build_sdist.sh OUT_FOLDER   (MATURIN=... overrides the maturin command)
set -euo pipefail
out="${1:?output folder}"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
out="$(mkdir -p "$out" && cd "$out" && pwd)"
stash="$(mktemp -d "${TMPDIR:-/tmp}/build-sdist.XXXXXX")"
names=(LICENSE-MIT LICENSE-APACHE NOTICE)

restore() {
  for name in "${names[@]}"; do
    if [ -e "$stash/$name" ]; then
      mv -f "$stash/$name" "$root/python/$name"
    fi
  done
  rmdir "$stash" 2>/dev/null || true
}
trap restore EXIT

for name in "${names[@]}"; do
  if [ -e "$root/python/$name" ]; then
    mv "$root/python/$name" "$stash/$name"
  fi
done

cd "$root/python"
${MATURIN:-maturin} sdist --out "$out"
