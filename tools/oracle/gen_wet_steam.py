"""Generate compact wet-steam rows from independent 60-digit equations and numpy mirror."""
from __future__ import annotations

import argparse
import importlib
import math
import platform
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
G = importlib.import_module("gen_fixtures")
F, M = G.F, G.M
mpmath = G.load("mpmath")
mp, mpf = mpmath.mp, mpmath.mpf


def table(typ: type) -> list[str]:
    """Bundle four mixture fields and two inverse results for each pressure and quality."""
    rows, worst = [], [0.0] * 6
    for pressure in (0.001, 0.1, 1, 5, 10, 16):
        p = float(typ(pressure))
        t = F.saturation_temperature(mpf(p), route="O")
        liquid, vapor = (F.region1(mpf(p), t, route="O"), F.region2(mpf(p), t, route="O"))
        mt = M.saturation_temperature(np.float64(p))
        ml, mv = M.region1(np.float64(p), mt), M.region2(np.float64(p), mt)
        for seed in (0, 0.25, 0.5, 0.9, 1):
            x, cells = float(typ(seed)), []
            for i, field in enumerate(("v", "u", "h", "s", "h", "s")):
                lo, hi = liquid[field], vapor[field]
                oracle = lo + mpf(x) * (hi - lo)
                mirror = ml[field] + x * (mv[field] - ml[field])
                argument = x
                if i >= 4:
                    argument = typ(float(oracle))
                    # Move endpoint inputs inward, independent of the Rust implementation.
                    while argument < ml[field]:
                        argument = np.nextafter(argument, typ(math.inf))
                    while argument > mv[field]:
                        argument = np.nextafter(argument, typ(-math.inf))
                    argument = float(argument)
                    oracle = (mpf(argument) - lo) / (hi - lo)
                    mirror = (argument - ml[field]) / (mv[field] - ml[field])
                o = float(oracle)
                scale = max(abs(o), 1 if i >= 4 else
                            0.461526 * float(t) if field in ("u", "h") else
                            0.461526 if field == "s" else 0)
                worst[i] = max(worst[i], abs(float(typ(mirror)) - o) / (np.finfo(typ).eps * scale))
                cells.append([argument, o, 0, scale])
            rows.append([p, x, cells])
    for _, _, cells in rows:
        for i, cell in enumerate(cells):
            cell[2] = 2 ** math.ceil(math.log2(max(16, 4 * worst[i])))
    return encode(rows)


def encode(rows: list) -> list[str]:
    """Group numeric cases by function and append generated error expectations."""
    result = []
    for name, start, end in (("wet_properties_px", 0, 4), ("quality_ph", 4, 5),
                             ("quality_ps", 5, 6)):
        cases = [",".join(map(str, [p, x, *[v for c in cells[start:end] for v in c]]))
                 for p, x, cells in rows]
        argument = {"wet_properties_px": "x", "quality_ph": "h", "quality_ps": "s"}[name]
        for p in (math.nan, math.inf, -1, 0, 1e-4, 20):
            code = "OutOfRange:p" if p in (1e-4, 20) else "InvalidInput:p"
            cases.append(f"{p},nan,{code}")
        for y in (math.nan, math.inf, -math.inf, -0.1, 1e6):
            code = "InvalidInput" if not math.isfinite(y) else "OutOfRange"
            cases.append(f"1,{y},{code}:{argument}")
        if name == "wet_properties_px":
            cases.append("1,1.1,OutOfRange:x")
        result.append(name + "\t" + ";".join(cases))
    return result


def main() -> None:
    """Write both input types with measured bounds and generator provenance."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for typ, suffix in ((np.float64, ""), (np.float32, "_f32")):
        with mp.workdps(60):
            rows = table(typ)
        header = [
            (f"# gen_wet_steam.py 1.0; {args.date}; Python {platform.python_version()}; "
             f"mpmath {mpmath.__version__}; numpy {np.__version__}; type {typ.__name__}"),
            "# Function rows; semicolon cases: p MPa,x, then argument,oracle,k,scale per field",
            "# Error cases: p,argument,ErrorKind:name; pressure checked first",
            "# O: 60 digits at rounded inputs; mirror: numpy f64 then round to type",
            "# bound k eps scale; k pow2 >= 16, >= 4 mirror error; quality scale >= 1",
            "# u,h scale >= R T; s >= R; endpoint inverse inputs moved inward by ULPs",
        ]
        (G.ROOT / "tests" / "data" / f"wet_steam{suffix}.tsv").write_text(
            "\n".join(header + rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
