#!/bin/sh
# Builds cobol/tests/missing.cob against the C library and checks the 23
# functions that had no COBOL test against tests/data and tests/fixtures
# (read in place) at the bound |y - o| <= k eps scale of the Rust tests.
# Every 4th row of each key is run, and one invalid input per function.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
lib="$root/target/release"
[ -f "$lib/libricemath_steam_capi.a" ] || cargo build --release --offline -p ricemath-steam-capi
out=$(mktemp -d)
cobc -x -I "$root/cobol/copy" -o "$out/missing" "$root/cobol/tests/missing.cob" "$lib/libricemath_steam_capi.a" -lm -ldl -lpthread
fx="$root/tests/fixtures/values.tsv"
d="$root/tests/data"
# rows: FUNC A1 A2 MODE IDX EXPECTED SCALE K (numbers as decimal text)
rows() {
  # values-like files: name[.field] a1 a2 error o scale k
  awk -F'\t' '
    BEGIN { split("p t rho v u h s cp cv w", f, " "); for (i = 1; i <= 10; i++) ix[f[i]] = i
      split("b23_pressure B23P b23_temperature B23T viscosity VISC thermal_conductivity_background TCB region_of REGOF saturation_pressure_slope PSLO saturation_temperature_slope TSLO vaporization_enthalpy VAPH state_pt SPT state_ph SPH state_ps SPS saturated_liquid SATL saturated_vapor SATV region3_pt R3PT region5_ph R5PH region5_ps R5PS", m, " ")
      for (i = 1; i < 40; i += 2) code[m[i]] = m[i + 1] }
    /^#/ || $1 == "function" { next }
    { n = split($1, nm, "."); if (!(nm[1] in code)) next
      idx = (n == 2) ? ix[nm[2]] : 1
      if ($4 != "-" && $4 != "") next
      if ($5 == "-" || $5 == "") next
      key = $1; c[key]++
      if (c[key] % 4 != 1) next
      a2 = ($3 == "-") ? "0" : $3
      sc = $6
      if (code[nm[1]] ~ /^(PSLO|TSLO|VAPH)$/) { sc = ($5 < 0 ? -$5 : $5); if (sc < 1) sc = 1 }
      print code[nm[1]], $2, a2, "T", idx, $5, sc, $7 }' "$@"
}
satr3() { # name.field t error o scale k
  awk -F'\t' '
    /^#/ || $1 == "function" { next }
    { n = split($1, nm, "."); if (n != 2 || $3 != "-") next
      split("p t rho v u h s cp cv w", f, " "); for (i = 1; i <= 10; i++) ix[f[i]] = i
      code = (nm[1] == "saturated_liquid_region3") ? "SL3" : "SV3"
      c[$1]++; if (c[$1] % 4 != 1) next
      print code, $2, "0", "T", ix[nm[2]], $4, $5, $6 }' "$1"
}
coef() { # name p t error (o scale k) x3
  awk -F'\t' -v code="$1" '
    /^#/ || $1 == "function" || $4 != "-" { next }
    { c++; if (c % 2 != 1) next
      for (j = 0; j < 3; j++) print code, $2, $3, "T", j + 1, $(5 + 3 * j), $(6 + 3 * j), $(7 + 3 * j) }' "$2"
}
wet() { # name lines: p,x,(x,val,k,scale)... or p,x,code
  awk -F'\t' '
    /^#/ || $1 == "function" { next }
    { m = split($2, cs, ";")
      for (i = 1; i <= m; i++) { k = split(cs[i], c, ","); if (k < 6) continue
        if ($1 == "wet_properties_px") { for (j = 0; j < 4; j++) print "WPX", c[1], c[2], "T", j + 1, c[3 + 4 * j + 1], c[3 + 4 * j + 3], c[3 + 4 * j + 2] }
        else print ($1 == "quality_ph" ? "QPH" : "QPS"), c[1], c[3], "T", 1, c[4], c[6], c[5] } }' "$1"
}
{
  rows "$fx" "$d/region3_pt.tsv" "$d/state_ph.tsv" "$d/region5_inverse.tsv" "$d/saturation_slope.tsv"
  satr3 "$d/saturation_region3.tsv"
  coef TCPT "$d/thermal_coefficients.tsv"
  coef R5TC "$d/region5_coefficients.tsv"
  wet "$d/wet_steam.tsv"
} > "$out/rows.txt"
python3 -I - "$out/rows.txt" > "$out/args.txt" <<'PY'
import struct, sys
def bits(x): return struct.unpack("<Q", struct.pack("<d", float(x)))[0]
for line in open(sys.argv[1]):
    f = line.split()
    print(f[0], bits(f[1]), bits(f[2]), f[3], f[4], bits(f[5]), bits(f[6]), f[7])
PY
n=$(wc -l < "$out/args.txt")
[ "$n" -gt 200 ] || { echo "too few reference rows: $n" >&2; exit 1; }
fail=0
while read -r a; do
  # shellcheck disable=SC2086
  "$out/missing" $a > "$out/res.txt" || { cat "$out/res.txt"; echo "args: $a" >&2; fail=1; }
done < "$out/args.txt"
enc() { python3 -I -c 'import struct,sys;print(*[struct.unpack("<Q",struct.pack("<d",float(x)))[0] for x in sys.argv[1:]])' "$@"; }
bad() { f=$1; shift; "$out/missing" "$f" $(enc "$@" 0 | cut -d' ' -f1-2) E 1 0 0 0 || fail=1; }
bad B23P -1 1; bad B23T -1 1; bad VISC -1 400; bad TCB -1 400; bad PSLO -1 1; bad TSLO -1 1
bad VAPH -1 1; bad QPH -1 100; bad QPS -1 1; bad REGOF -1 300; bad SPT -1 300; bad SPH -1 100
bad SPS -1 1; bad SATL -1 1; bad SATV -1 1; bad SL3 -1 1; bad SV3 -1 1; bad R3PT -1 600
bad R5PH -1 100; bad R5PS -1 1; bad TCPT -1 300; bad R5TC -1 1500; bad WPX -1 0.5
[ "$fail" = 0 ] || { echo "COBOL missing functions: FAIL" >&2; exit 1; }
echo "COBOL missing functions ok ($n checks)"
