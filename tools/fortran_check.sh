#!/usr/bin/env bash
# Build the Fortran binding against the release C library and run the Fortran test programs.
# Usage: tools/fortran_check.sh [program.f90 ...]   (default: the error and uncertain tests; replay.f90 needs its own fixtures)
set -euo pipefail
cd "$(dirname "$0")/.."
out=target/fortran
mkdir -p "$out"
lib=target/release/libricemath_steam_capi.a
[ -f "$lib" ] || cargo build --offline --locked --release -p ricemath-steam-capi
if [ "$#" -gt 0 ]; then progs=("$@"); else progs=(fortran/test/errors.f90 fortran/test/uncertain.f90 fortran/test/uncertain_more.f90 fortran/test/pages.f90 fortran/test/bulk.f90 fortran/test/bulk_stats.f90 fortran/test/pairs.f90); fi
gfortran -J "$out" -c fortran/src/ricemath_steam.f90 -o "$out/ricemath_steam.o"
for prog in "${progs[@]}" fortran/examples/steam_example.f90; do
  name=$(basename "$prog" .f90)
  gfortran -Wall -J "$out" -I "$out" -o "$out/$name" "$prog" "$out/ricemath_steam.o" "$lib" -lm -ldl -lpthread
  "$out/$name"
done
