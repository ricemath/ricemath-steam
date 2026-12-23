#!/bin/sh
# Builds cobol/tests/four.cob against the C library and checks the four
# functions against tests/data (read in place). Run from anywhere.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
lib="$root/target/release"
[ -f "$lib/libricemath_steam_capi.a" ] || cargo build --release --offline -p ricemath-steam-capi
out=$(mktemp -d)
cobc -x -I "$root/cobol/copy" -o "$out/four" "$root/cobol/tests/four.cob" "$lib/libricemath_steam_capi.a" -lm -ldl -lpthread
run() { "$out/four" "$@"; }
bits() { # decimal value of the f64 bits of plain_api row $1 index $2
  hex=$(awk -F'\t' -v k="bits $1 f64 $2" '$1==k{print $2}' "$root/tests/data/plain_api.txt")
  [ -n "$hex" ] || { echo "missing bits $1 $2" >&2; exit 1; }
  printf '%u' "0x$hex"
}
run DIEL 300 1000 0 B "$(bits dielectric::dielectric_constant 0)"
run DIEL 500 800 0 B "$(bits dielectric::dielectric_constant 1)"
run DIEL 700 100 0 B "$(bits dielectric::dielectric_constant 2)"
run REFR 300 1000 0.589 B "$(bits refractive::refractive_index 0)"
run REFR 500 800 0.5 B "$(bits refractive::refractive_index 1)"
run REFR 700 100 0.8 B "$(bits refractive::refractive_index 2)"
awk -F'\t' '$1=="thermal_conductivity_rho_t"{print $2,$3,$5}' "$root/tests/data/conductivity_critical.tsv" |
  while read -r a b o; do run RHOT "$a" "$b" 0 D "$o"; done
awk -F'\t' '$1=="region2_metastable.v"{print $2,$3,$5}' "$root/tests/data/region2_metastable.tsv" |
  while read -r a b o; do run META "$a" "$b" 0 D "$o"; done
run DIEL -1 1000 0 E 0
run REFR 300 1000 -1 E 0
run RHOT -1 600 0 E 0
run META 1 -5 0 E 0
echo "COBOL four functions ok"
