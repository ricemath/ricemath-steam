#!/usr/bin/env bash
# Build the COBOL examples against the release C library and run them.
# Usage: tools/cobol_check.sh   (needs cobc)
set -euo pipefail
cd "$(dirname "$0")/.."
lib=target/release/libricemath_steam_capi.a
[ -f "$lib" ] || cargo build --offline --locked --release -p ricemath-steam-capi
out=target/cobol
mkdir -p "$out"
cobc -x -I cobol/copy -o "$out/uncertain" cobol/examples/uncertain.cob "$lib" -lm -ldl -lpthread
"$out/uncertain" tests/data/uncertain_reference.tsv
sh cobol/tests/run_four.sh
sh cobol/tests/run_missing.sh
cobc -x -I cobol/copy -o "$out/uncertain_half" cobol/examples/uncertain_half.cob "$lib" -lm -ldl -lpthread
"$out/uncertain_half" tests/data/uncertain_reference.tsv
cobc -x -I cobol/copy -o "$out/uncertain_rest" cobol/examples/uncertain_rest.cob "$lib" -lm -ldl -lpthread
"$out/uncertain_rest" tests/data/uncertain_reference.tsv
