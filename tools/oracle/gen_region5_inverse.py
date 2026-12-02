"""Generate region 5 inverse data: oracle roots, independent float mirror, and errors."""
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

sys.path.insert(0, str(Path(__file__).resolve().parent))
G = importlib.import_module("gen_fixtures")

F, M = G.F, G.M


def mirrored(p: float, x: float, fld: str) -> dict:
    """Bisect the numpy forward equation to adjacent f64 temperatures."""
    lo, hi = 1073.15, 2273.15
    for _ in range(200):
        mid = lo + (hi - lo) * 0.5
        if mid <= lo or mid >= hi:
            return {"t": lo, **M.region5(np.float64(p), np.float64(lo))}
        if M.region5(np.float64(p), np.float64(mid))[fld] <= x:
            lo = mid
        else:
            hi = mid
    msg = "mirror did not converge"
    raise G.GeneratorError(msg)


def check_roots(root: mpf, other: mpf) -> None:
    """Reject disagreement between the independent inversion routes."""
    if abs(root - other) > mpf("1e-30") * abs(root):
        msg = "oracle root routes disagree"
        raise G.GeneratorError(msg)


def table(typ: type) -> list[list]:
    """Build rounded-input oracle rows and measured tolerance factors."""
    rows, worst = [], {}
    mp.dps = 60
    for pressure in [0.001, 0.5, 5, 30, 50]:
        p = float(typ(pressure))
        for seed in [1073.15, 1200, 1500, 2000, 2273.15]:
            for fld in ["h", "s"]:
                name = f"region5_p{fld}"
                x = typ(float(F.region5(mpf(p), mpf(seed), route="O")[fld]))
                low, high = [M.region5(np.float64(p), np.float64(t))[fld]
                             for t in [1073.15, 2273.15]]
                if x < low:
                    x = np.nextafter(x, typ(math.inf))
                if x > high:
                    x = np.nextafter(x, typ(-math.inf))
                x = float(x)
                if not low <= x <= high:
                    msg = "rounded input outside mirror bounds"
                    raise G.GeneratorError(msg)
                root = mp.findroot(lambda t, a=p, b=x, q=fld:
                                   F.region5(mpf(a), t, route="O")[q] - mpf(b),
                                   (mpf(1073), mpf(1200)))
                other = mp.findroot(lambda t, a=p, b=x, q=fld:
                                    F.region5(mpf(a), t, route="S")[q] - mpf(b),
                                    (mpf(2274), mpf(2000)))
                check_roots(root, other)
                oracle = {"t": root, **F.region5(mpf(p), root, route="O")}
                mirror = mirrored(p, x, fld)
                for field in ["t", "v", fld]:
                    key, o = f"{name}.{field}", float(oracle[field])
                    scale = max(abs(o), 0.461526 * float(root) if field == "h"
                                else 0.461526 if field == "s" else 0)
                    err = abs(float(typ(mirror[field])) - o) / (np.finfo(typ).eps * scale)
                    worst[key] = max(worst.get(key, 0), err)
                    rows.append([key, p, x, "-", o, scale, 0, "-", "-",
                                 "up" if field == "t" else "-", f"{name}-{p}"])
    rows.extend(input_errors())
    for row in rows:
        if row[3] == "-":
            row[6] = 2 ** math.ceil(math.log2(max(16, 4 * worst[row[0]])))
    return rows


def input_errors() -> list[list]:
    """Build invalid inputs, range failures, and pressure-first errors."""
    rows = []
    for fld in ["h", "s"]:
        name = f"region5_p{fld}"
        for p in [math.nan, math.inf, -math.inf, -1, 0, 51]:
            code = "OutOfRange:p" if p == 51 else "InvalidInput:p"
            rows.append([name, p, math.nan, code, 0, 0, 16, "-", "-", "-", "-"])
        for x in [math.nan, math.inf, -math.inf, -1e6, 1e6]:
            code = f"InvalidInput:{fld}" if not math.isfinite(x) else f"OutOfRange:{fld}"
            rows.append([name, 1, x, code, 0, 0, 16, "-", "-", "-", "-"])
    return rows


def main() -> None:
    """Write both types with provenance and explicit rounding and bound rules."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for typ, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        rows = table(typ)
        header = [
            (f"# generator: tools/oracle/gen_region5_inverse.py 1.0; date {args.date}; "
             f"python {platform.python_version()}; mpmath {mpmath.__version__}; "
             f"numpy {np.__version__}"),
            f"# type: {typ.__name__}; p MPa, h kJ/kg, s kJ/(kg K), t K, v m^3/kg",
            "# inputs rounded to type; endpoint properties moved one ULP inward if outside bounds",
            "# O: 60-digit analytic Gibbs root; S: numeric derivatives, root from opposite end",
            "# stop if roots differ by > 1e-30 relative; independent of Rust",
            "# bound: |y-o| <= k eps scale; scale = |o|, h >= R T, s >= R",
            "# k: power of two >= 16 and >= 4 times worst scaled mirror error per key",
            "# T: release-state round trips; P: increasing temperature in each group",
            "\t".join(G.COLUMNS),
        ]
        text = "\n".join(header + ["\t".join(map(str, row)) for row in rows]) + "\n"
        (G.ROOT / "tests" / "data" / f"region5_inverse{suffix}.tsv").write_text(
            text, encoding="utf-8")


if __name__ == "__main__":
    main()
