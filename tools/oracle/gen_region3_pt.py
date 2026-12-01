"""Generate supercritical region 3 inverse data; run with oracle Python and --date."""
from __future__ import annotations

import argparse
import importlib
import math
import platform
import sys
from pathlib import Path
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
G = importlib.import_module("gen_fixtures")
F, M, mp, mpf = G.F, G.M, G.mp, G.mpf


def bracket(fn: Callable, p: float, t: float) -> tuple:
    """Bracket the physical root from critical density using the given equation."""
    lo = hi = np.float64(322) if fn is M.region3 else mpf(322)
    upward = fn(lo, t)["p"] < p
    for _ in range(40):
        if upward:
            hi *= 1.25
            if fn(hi, t)["p"] >= p:
                return lo, hi
            lo = hi
        else:
            lo /= 1.25
            if fn(lo, t)["p"] < p:
                return lo, hi
            hi = lo
    msg = "density bracket exhausted"
    raise ArithmeticError(msg)


def analytic(rho: object, t: object) -> dict:
    """Evaluate the independent high precision forward equations."""
    return F.region3(rho, t, route="O")


def mirrored(p: float, t: float) -> dict:
    """Mirror density bisection to adjacent f64 values, returning the lower end."""
    lo, hi = bracket(M.region3, p, np.float64(t))
    for _ in range(200):
        mid = lo + (hi - lo) * 0.5
        if mid <= lo or mid >= hi:
            return {"rho": lo} | M.region3(lo, np.float64(t))
        if M.region3(mid, np.float64(t))["p"] < p:
            lo = mid
        else:
            hi = mid
    msg = "density bisection exhausted"
    raise ArithmeticError(msg)


def error(p: float, t: float, typ: type) -> str:
    """Classify input checks in signature order, with type-rounded range bounds."""
    if not math.isfinite(p) or p <= 0:
        return "InvalidInput:p"
    if p > 100:
        return "OutOfRange:p"
    if not math.isfinite(t) or t <= 0:
        return "InvalidInput:t"
    if not float(typ(647.096)) <= t <= float(typ(863.15)):
        return "OutOfRange:t"
    if p < float(M.b23_pressure(np.float64(t))):
        return "OutOfRange:p"
    return "-"


def table(typ: type) -> list[list]:
    """Build O/S checked rows and measure tolerances against the float mirror only."""
    rows, worst = [], {}
    for temp in (647.096, 647.2, 650, 660, 700, 750, 800, 863.15):
        t = float(typ(temp))
        start = float(F.b23_pressure(mpf(t), route="O")) * 1.0001
        for i in range(5):
            p = float(typ(start + (100 - start) * i / 4))
            code = error(p, t, typ)
            if code != "-":
                rows.append(["region3_pt", p, t, code, 0, 0, 16, "-", "-", "-", "-"])
                continue
            lo, hi = bracket(analytic, mpf(p), mpf(t))
            def fn(rho: object, a: float = p, b: float = t) -> object:
                return analytic(rho, mpf(b))["p"] - mpf(a)
            root = mp.findroot(fn, (lo, hi), solver="bisect", maxsteps=250)
            second = mp.findroot(fn, (root * mpf("0.999"), root * mpf("1.001")))
            assert abs(root - second) <= mpf("1e-45") * abs(root)
            oracle = {"rho": root} | analytic(root, mpf(t))
            mirror = mirrored(p, t)
            for field in ("rho", "v", "h", "s", "cp"):
                key = f"region3_pt.{field}"
                band = (key, abs(t - 647.096) < 15)
                o = float(oracle[field])
                scale = max(abs(o), 0.461526 * t if field == "h"
                            else 0.461526 if field == "s" else 0)
                err = abs(float(typ(mirror[field])) - o) / (np.finfo(typ).eps * scale)
                worst[band] = max(worst.get(band, 0), err)
                rows.append([key, p, t, "-", o, scale, band, "-", "-",
                             "up" if field == "rho" else "-", str(t) if field == "rho" else "-"])
    for raw_p, raw_t in [(p, 700) for p in (math.nan, math.inf, -math.inf, -1, 0, 101)] + [
        (50, t) for t in (math.nan, math.inf, -math.inf, -1, 0, 647, 864)
    ] + [(1, 700), (101, math.nan), (50, 647.095), (100, 863.151)]:
        p, t = float(typ(raw_p)), float(typ(raw_t))
        rows.append(["region3_pt", p, t, error(p, t, typ), 0, 0, 16, "-", "-", "-", "-"])
    for row in rows:
        if row[3] == "-":
            row[6] = 2 ** math.ceil(math.log2(max(16, 4 * worst[row[6]])))
    return rows


def main() -> None:
    """Write tables with generator provenance and explicit validation rules."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    out = HERE.parent.parent / "tests" / "data"
    for typ, suffix in ((np.float64, ""), (np.float32, "_f32")):
        with mp.workdps(60):
            rows = table(typ)
        header = [
            (f"# generator: tools/oracle/gen_region3_pt.py 1.0; date {args.date}; "
             f"python {platform.python_version()}; mpmath {G.mpmath.__version__}; "
             f"numpy {np.__version__}"),
            f"# type: {typ.__name__}; rounded inputs; p MPa, t K, rho kg/m^3, v m^3/kg",
            "# route O: 60-digit mpmath density root; S: another findroot start, 1e-45 relative",
            "# bound: |y-o| <= k eps scale; eps = 2^-52 or 2^-23; scale = |o|, h >= R T, s >= R",
            "# k: power of two >= 16 and >= 4 times worst mirror error per key",
            "# k: separate band within 15 K of critical T",
            "# route T: Rust round trips at region3 release verification states above critical T",
            "# route P: rho increases with p in each mono group; errors checked in signature order",
            "# upper grid: points outside p <= 100 and p >= B23 are error rows",
            "function\ta1\ta2\terror\to\tscale\tk\tt\ttp\tmono\tgroup",
        ]
        (out / f"region3_pt{suffix}.tsv").write_text(
            "\n".join(header + ["\t".join(map(str, row)) for row in rows]) + "\n", encoding="utf-8",
        )


if __name__ == "__main__":
    main()
