#!/bin/sh
# Builds cobol/tests/four.cob against the C library and checks the four
# functions against tests/data (read in place). Run from anywhere.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
lib="$root/target/release"
[ -f "$lib/libricemath_steam_capi.a" ] || cargo build --release --offline -p ricemath-steam-capi
out=$(mktemp -d)
cobc -x -I "$root/cobol/copy" -o "$out/four" "$root/cobol/tests/four.cob" "$lib/libricemath_steam_capi.a" -lm -ldl -lpthread
run() { "$out/four" "$@" || { echo "args: $*" >&2; return 1; }; }
bits() { # decimal value of the f64 bits of plain_api row $1 index $2
  hex=$(awk -F'\t' -v k="bits $1 f64 $2" '$1==k{print $2}' "$root/tests/data/plain_api.txt")
  [ -n "$hex" ] || { echo "missing bits $1 $2" >&2; exit 1; }
  printf '%u' "0x$hex"
}
enc() { python3 -I -c 'import struct,sys;print(*[struct.unpack("<Q",struct.pack("<d",float(x)))[0] for x in sys.argv[1:]])' "$@"; }
runv() { f=$1; shift; m=$1; e=$2; shift 2; run "$f" $(enc "$@" 0 0 0 | cut -d' ' -f1-3) "$m" "$e"; }
runv DIEL B "$(bits dielectric::dielectric_constant 0)" 300 1000
runv DIEL B "$(bits dielectric::dielectric_constant 1)" 500 800
runv DIEL B "$(bits dielectric::dielectric_constant 2)" 700 100
runv REFR B "$(bits refractive::refractive_index 0)" 300 1000 0.589
runv REFR B "$(bits refractive::refractive_index 1)" 500 800 0.5
runv REFR B "$(bits refractive::refractive_index 2)" 700 100 0.8
tsv() { # function name, file, mode letter prefix
  awk -F'\t' -v f="$1" '$1==f{print $2,$3,($4=="-"?"D":"E"),$5}' "$2" |
    while read -r a b m o; do runv "$3" "$m" "$o" "$a" "$b"; done
}
tsv thermal_conductivity_rho_t "$root/tests/data/conductivity_critical.tsv" RHOT
tsv region2_metastable.v "$root/tests/data/region2_metastable.tsv" META
runv DIEL E 0 -1 1000
runv REFR E 0 300 1000 -1
runv RHOT E 0 -1 600
runv META E 0 1 -5
echo "COBOL four functions ok"
