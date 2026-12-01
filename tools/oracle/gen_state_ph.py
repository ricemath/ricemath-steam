"""Generate inverse-state data from independent equations and a float mirror.

Run with the oracle Python: python -I tools/oracle/gen_state_ph.py --date YYYY-MM-DD.
"""
from __future__ import annotations

import argparse
import importlib
import math
import platform
import sys
from pathlib import Path

import mpmath
import numpy as np
from mpmath import mp, mpf

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
F = importlib.import_module("formulas")
M = importlib.import_module("mirror")
ROOT = HERE.parent.parent


def bounds(p: float) -> tuple[float, float]:
    """Return the liquid end and vapor start from the independent equations."""
    if p <= float(F.saturation_pressure(mpf("623.15"), route="O")):
        ts = float(F.saturation_temperature(mpf(p), route="O"))
        return ts, ts
    return 623.15, float(F.b23_temperature(mpf(p), route="O"))


def mirrored(p: float, x: float, fld: str, region: int, ends: tuple[float, float]) -> dict:
    """Bisect the float forward equations to adjacent floats, independently of Rust."""
    fn = getattr(M, f"region{region}")
    lo, hi = (273.15, ends[0]) if region == 1 else (ends[1], 1073.15)
    for _ in range(200):
        mid = lo + (hi - lo) * 0.5
        if mid <= lo or mid >= hi:
            break
        if fn(np.float64(p), np.float64(mid))[fld] <= x:
            lo = mid
        else:
            hi = mid
    return {"t": lo, **fn(np.float64(p), np.float64(lo))}


def table(typ: type) -> list[list]:
    """Build oracle rows, calibrating tolerances only against the float mirror."""
    rows, worst = [], {}
    mp.dps = 60
    for pressure in [0.001, 0.1, 1, 10, 16.5, 20, 50, 100]:
        p = float(typ(pressure))
        ends = bounds(p)
        for region in [1, 2]:
            lo, hi = (273.15, ends[0]) if region == 1 else (ends[1], 1073.15)
            fn = getattr(F, f"region{region}")
            for i in range(6):
                seed = float(typ(lo + (hi - lo) * (i + 0.5) / 6))
                source = fn(mpf(p), mpf(seed), route="O")
                for fld in ["h", "s"]:
                    name = "state_ph" if fld == "h" else "state_ps"
                    x = float(typ(float(source[fld])))
                    root = mp.findroot(lambda t, f=fn, q=fld, a=x, b=p:
                                       f(mpf(b), t, route="O")[q] - mpf(a),
                                       (mpf(seed) - mpf("0.01"), mpf(seed) + mpf("0.01")))
                    oracle = {"t": root, **fn(mpf(p), root, route="O")}
                    mirror = mirrored(p, x, fld, region, ends)
                    for field in ["t", "v", fld]:
                        key = f"{name}.{field}"
                        o = float(oracle[field])
                        scale = max(abs(o), 0.461526 * float(root) if field == "h"
                                    else 0.461526 if field == "s" else 0)
                        err = abs(float(typ(mirror[field])) - o) / (np.finfo(typ).eps * scale)
                        worst[key] = max(worst.get(key, 0), err)
                        group = f"{name}-{region}-{p}" if field == "t" else "-"
                        rows.append([key, p, x, "-", o, scale, 0, "-", "-",
                                     "up" if field == "t" else "-", group])
        for fld in ["h", "s"]:
            name = "state_ph" if fld == "h" else "state_ps"
            left = F.region1(mpf(p), mpf(ends[0]), route="O")[fld]
            right = F.region2(mpf(p), mpf(ends[1]), route="O")[fld]
            rows.extend([name, p, x, f"OutOfRange:{fld}", 0, 0, 16, "-", "-", "-", "-"]
                        for x in [float(typ(float((left + right) / 2))), -1e6, 1e6])
    rows.extend(input_errors())
    for row in rows:
        if row[3] == "-":
            row[6] = 2 ** math.ceil(math.log2(max(16, 4 * worst[row[0]])))
    return rows


def input_errors() -> list[list]:
    """Build invalid-input rows, including signature-order precedence."""
    rows = []
    for name, fld in [("state_ph", "h"), ("state_ps", "s")]:
        for p in [math.nan, math.inf, -math.inf, -1.0, 0.0, 101.0]:
            error = "OutOfRange:p" if p == 101 else "InvalidInput:p"
            rows.append([name, p, math.nan, error, 0, 0, 16, "-", "-", "-", "-"])
        rows.extend([name, 1.0, x, f"InvalidInput:{fld}", 0, 0, 16, "-", "-", "-", "-"]
                    for x in [math.nan, math.inf, -math.inf])
    return rows


def main() -> None:
    """Write both tables with explicit provenance and tolerance rules."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    out = ROOT / "tests" / "data"
    out.mkdir(exist_ok=True)
    for typ, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        rows = table(typ)
        header = [
            (f"# generator: tools/oracle/gen_state_ph.py 1.0; date {args.date}; "
             f"python {platform.python_version()}; mpmath {mpmath.__version__}; "
             f"numpy {np.__version__}"),
            f"# type: {typ.__name__}; rounded inputs; p MPa, h kJ/kg, s kJ/(kg K), t K, v m^3/kg",
            "# route O: mpmath root at 60 digits at rounded inputs; independent forward equations",
            "# bound: |y-o| <= k eps scale; eps = 2^-52 or 2^-23; scale = |o|, h >= R T, s >= R",
            "# k: power of two >= 16 and >= 4 times maximum scaled float-mirror error per key",
            "# route T: no printed inverse values; Rust round trips at release verification states",
            "# route P: mono up in each group; error: InvalidInput:argument or OutOfRange:argument",
            "function\ta1\ta2\terror\to\tscale\tk\tt\ttp\tmono\tgroup",
        ]
        text = "\n".join(header + ["\t".join(map(str, row)) for row in rows]) + "\n"
        (out / f"state_ph{suffix}.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
