"""Generate saturated liquid and vapor data above 623.15 K; run with oracle Python and --date."""

from __future__ import annotations

import argparse
import importlib
import math
import platform
import sys
from functools import partial
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
G = importlib.import_module("gen_fixtures")
F, M, mp, mpf = G.F, G.M, G.mp, G.mpf
analytic = partial(F.region3, route="O")
T_HI = 647.0
TEMPS = (623.15, 625, 630, 635, 640, 643, 645, 646, 646.5, T_HI)
FIELDS = ("rho", "v", "h", "s")


def gap(rho: float, t: float) -> float:
    """Mirror pressure of region 3 minus the saturation pressure."""
    tt = np.float64(t)
    return float(M.region3(np.float64(rho), tt)["p"] - M.saturation_pressure(tt))


def bracket(*, liquid: bool, t: float) -> tuple[float, float]:
    """Scan like the Rust code; return the density below zero and the one at or above zero."""
    if liquid:
        hi = 765.0
        while hi - 2.0 >= 322.0:
            if gap(hi - 2.0, t) < 0:
                return hi - 2.0, hi
            hi -= 2.0
    else:
        lo = 40.0
        while lo < 322.0:
            if gap(lo + 1.0, t) >= 0:
                return lo, lo + 1.0
            lo += 1.0
    msg = "no saturation root"
    raise ArithmeticError(msg)


def residual(r: object, t: object, ps: object) -> object:
    """Analytic region 3 pressure minus the saturation pressure."""
    return analytic(r, t)["p"] - ps


def mirrored(*, liquid: bool, t: float) -> dict:
    """Mirror the bisection to adjacent f64 values, returning the lower end."""
    lo, hi = bracket(liquid=liquid, t=t)
    for _ in range(200):
        mid = lo + (hi - lo) * 0.5
        if mid <= lo or mid >= hi:
            break
        if gap(mid, t) < 0:
            lo = mid
        else:
            hi = mid
    return {"rho": lo} | M.region3(np.float64(lo), np.float64(t))


def table(typ: type) -> list[list]:
    """Build O/S checked rows; tolerances come from the float mirror only."""
    rows, worst = [], {}
    for name, liquid in (
        ("saturated_liquid_region3", True),
        ("saturated_vapor_region3", False),
    ):
        for temp in TEMPS:
            t = float(typ(temp))
            lo, hi = bracket(liquid=liquid, t=t)
            ts = mpf(t)
            ps = F.saturation_pressure(ts, route="O")

            fun = partial(residual, t=ts, ps=ps)
            root = mp.findroot(
                fun,
                (mpf(lo), mpf(hi)),
                solver="bisect",
                maxsteps=250,
            )
            second = mp.findroot(
                fun,
                (root * mpf("0.9999999"), root * mpf("1.0000001")),
            )
            assert abs(root - second) <= mpf("1e-30") * abs(root)
            oracle = {"rho": root} | analytic(root, ts)
            mirror = mirrored(liquid=liquid, t=t)
            for field in FIELDS:
                o = float(oracle[field])
                scale = max(
                    abs(o),
                    0.461526 * t if field == "h" else 0.461526 if field == "s" else 0,
                )
                err = abs(float(typ(mirror[field])) - o) / (np.finfo(typ).eps * scale)
                worst[field] = max(worst.get(field, 0), err)
                rows.append([f"{name}.{field}", t, "-", o, scale, field])
        for raw in (math.nan, 0, 623.0, 647.05):
            x = float(typ(raw))
            bad = "InvalidInput:t" if not math.isfinite(x) or x <= 0 else "OutOfRange:t"
            rows.append([name, x, bad, 0, 0, "-"])
    for row in rows:
        k = (
            16
            if row[2] != "-"
            else 2 ** math.ceil(math.log2(max(16, 4 * worst[row[5]])))
        )
        row[5] = k
    return rows


def main() -> None:
    """Write both tables with generator provenance."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    out = HERE.parent.parent / "tests" / "data"
    for typ, suffix in ((np.float64, ""), (np.float32, "_f32")):
        with mp.workdps(60):
            rows = table(typ)
        header = [
            (
                f"# generator: tools/oracle/gen_saturation_region3.py 1.0; date {args.date}; "
                f"python {platform.python_version()}; mpmath {G.mpmath.__version__}; "
                f"numpy {np.__version__}"
            ),
            f"# type: {typ.__name__}; rounded inputs; t K, rho kg/m^3, v m^3/kg; T_hi = {T_HI} K",
            "# route O: 60-digit root of region3 p = saturation pressure on each branch",
            "# route S: findroot from the other side, 1e-30 relative",
            "# bound: |y-o| <= k eps scale; eps = 2^-52 or 2^-23; scale = |o|, h >= R T, s >= R",
            "# k: power of two >= 16 and >= 4 times worst mirror error per field",
            "# route T and P: in the Rust test",
            "function\tt\terror\to\tscale\tk",
        ]
        body = [
            "\t".join(str(x) for x in (r[0], r[1], r[2], r[3], r[4], r[5]))
            for r in rows
        ]
        (out / f"saturation_region3{suffix}.tsv").write_text(
            "\n".join([*header, *body]) + "\n",
            encoding="utf-8",
        )


if __name__ == "__main__":
    main()
