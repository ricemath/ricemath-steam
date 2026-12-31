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
# Given a C measured struct, CALL BY VALUE falls back to BY CONTENT,
# which passes a pointer instead of the C struct ABI. Prove the reason.
cat > target/cobol/measured_abi.cob <<'COBOL'
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MEASURED-ABI.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 MEASURED.
          05 VAL USAGE COMP-2.
          05 STD-DEV USAGE COMP-2.
       PROCEDURE DIVISION.
           CALL STATIC "rm_steam_saturation_pressure_u"
              USING BY VALUE MEASURED
           STOP RUN.
COBOL
if cobc -fsyntax-only -fixed -Werror target/cobol/measured_abi.cob 2> target/cobol/abi-diagnostic.txt; then
    echo "unexpected measured struct BY VALUE support" >&2
    exit 1
fi
grep -q "BY CONTENT assumed" target/cobol/abi-diagnostic.txt
python3 -I - <<'PY'
import math
import struct
import subprocess
import tomllib
from pathlib import Path

root = Path.cwd()
data = root / "tests/data"
checks = 0

def bits(x):
    return str(struct.unpack("=Q", struct.pack("=d", float(x)))[0])

def run(name, a, b, index, expected, rel=1e-7, scale=None, error=False):
    global checks
    scale = max(abs(expected), 1) if scale is None else scale
    args = [name, bits(a), bits(b), "E" if error else "T", str(index),
            bits(expected), bits(scale), str(rel / math.ulp(1.0))]
    result = subprocess.run([str(root / "target/cobol/gaps"), *args],
                            capture_output=True, text=True, check=False)
    if result.returncode:
        raise SystemExit(result.stdout + result.stderr + repr(args))
    checks += 1

# Independent oracle state rows; the tolerance follows tests/state_pairs.rs.
rows = [line.split("\t") for line in (data / "state_pairs.tsv").read_text().splitlines()
        if line and not line.startswith(("#", "kind"))]
wet = [r for r in rows if r[0] == "wet" and 400 <= float(r[3]) <= 600
       and 0 < float(r[1]) < 1][::12][:3]
single = [r for r in rows if r[0] == "single" and r[1] == "2"
          and 600 <= float(r[3]) <= 900 and float(r[2]) <= 10][::8][:3]
assert len(wet) == len(single) == 3
for r in wet + single:
    p, t, v, u, h, s = map(float, r[2:])
    cases = [("state_ts", t, s), ("state_tv", t, v),
             ("state_trho", t, 1 / v), ("state_pv", p, v), ("state_hs", h, s)]
    if r[0] == "wet":
        cases += [("state_px", p, float(r[1])), ("state_tx", t, float(r[1]))]
    for name, a, b in cases:
        for index, expected, scale in [(1, p, abs(p)), (2, t, abs(t)),
                                        (4, v, abs(v)), (5, u, max(abs(u), 0.461526*t)),
                                        (6, h, max(abs(h), 0.461526*t)),
                                        (7, s, max(abs(s), 0.461526))]:
            run(name, a, b, index, expected, scale=scale)
    if r[0] == "single":
        run("pressures_ts", t, s, 1, p, rel=1e-8, scale=abs(p))

# Full ionization grid, converted from g/cm3 to kg/m3.
for line in (data / "ionization_reference.tsv").read_text().splitlines():
    row = line.split("\t")
    if row[0] == "grid":
        run("ionization_pkw", float(row[1]), float(row[2])*1000, 1,
            float(row[3]), rel=1e-12)

# Compatibility pins for pressure inputs and text/code property selection.
pins = dict(line.split("\t", 1) for line in (data / "plain_api.txt").read_text().splitlines()
            if line.startswith("bits "))
for name, inputs in [
    ("ionization_pkw_pt", [(25, 300), (25, 500), (30, 600)]),
    ("neutral_ph", [(25, 300), (25, 500), (30, 600)]),
    ("ionization_pkw_saturated_liquid", [(300, 0), (450, 0), (600, 0)]),
    ("property", [(10, 700), (3, 300), (0.1, 500)]),
    ("property_text", [(10, 700), (3, 300), (0.1, 500)]),
]:
    module = "by_name" if name.startswith("property") else "ionization"
    for i, (a, b) in enumerate(inputs):
        raw = int(pins[f"bits {module}::{name} f64 {i}"], 16)
        expected = struct.unpack("=d", struct.pack("=Q", raw))[0]
        run(name, a, b, 1, expected, rel=0)

for name in ("state_px", "state_tx", "state_ts", "state_tv", "state_trho", "state_pv",
             "state_hs", "pressures_ts", "ionization_pkw", "ionization_pkw_pt",
             "ionization_pkw_saturated_liquid", "neutral_ph", "property", "property_text"):
    run(name, -1, -1, 1, 0, error=True)
version = tomllib.loads((root / "Cargo.toml").read_text())["package"]["version"]
for i, t in enumerate((300, 450, 600)):
    raw = int(pins[f"bits region4::saturation_pressure f64 {i}"], 16)
    subprocess.run([str(root / "target/cobol/bulk"), bits(t), str(raw), version], check=True)
print(f"COBOL added functions ok ({checks} scalar/state checks, 3 bulk cases)")
PY
