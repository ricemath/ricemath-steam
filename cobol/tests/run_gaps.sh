#!/bin/sh
# Given reference data, build and replay the added COBOL CALL forms.
set -eu
cd "$(dirname "$0")/../.."
lib=target/release/libricemath_steam_capi.a
[ -f "$lib" ] || nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-steam-capi
mkdir -p target/cobol
for name in gaps bulk; do
    cobc -x -Wall -I cobol/copy -o "target/cobol/$name" "cobol/tests/$name.cob" "$lib" -lm -ldl -lpthread
done
python3 -I cobol/tests/replay_gaps.py
