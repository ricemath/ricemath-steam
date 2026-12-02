"""Generate thermal coefficients with analytic, numerical, and numpy routes."""
import argparse
import importlib
import math
import platform
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
F = importlib.import_module("formulas")
M = importlib.import_module("mirror")
mpmath = importlib.import_module("mpmath")
mp, mpf = mpmath.mp, mpmath.mpf


def region(p: float, t: float) -> int:
    """Select the region using independent boundary equations at rounded inputs."""
    if t <= 623.15:
        return 1 if p >= F.saturation_pressure(mpf(t), route="O") else 2
    if t <= 863.15 and p >= F.b23_pressure(mpf(t), route="O"):
        return 3
    return 2 if t < 1073.15 else 5


def coefficients(p: float, t: float, r: int, *, mirror: bool) -> tuple:
    """Evaluate analytic derivatives or their independent numpy arithmetic mirror."""
    if mirror:
        p, t = np.float64(p), np.float64(t)
    else:
        p, t = mpf(p), mpf(t)
    pi = p / (np.float64("16.53") if mirror else mpf("16.53")) if r == 1 else p
    tau = (1386 if r == 1 else 540) / t
    series = M.series if mirror else F.analytic
    if r == 1:
        x, y = (7.1, 1.222) if mirror else (mpf("7.1"), mpf("1.222"))
        d = series(F.R1, x - pi, tau - y)
        gp, gpp, gtt, gpt = -d[1], d[2], d[4], -d[5]
    else:
        d = series(F.R2_RES, pi, tau - (0.5 if mirror else mpf("0.5")))
        ideal = M.ideal_sums(F.R2_IDEAL, tau) if mirror else F.ideal(F.R2_IDEAL, tau)
        gp, gpp, gtt, gpt = 1 / pi + d[1], d[2] - 1 / (pi * pi), ideal[2] + d[4], d[5]
    gas = np.float64(F.R) if mirror else mpf(F.R)
    alpha, kappa = (1 - tau * gpt / gp) / t, -(pi * gpp / gp) / p
    v, cp = (gas * t) * (pi * gp) / (p * 1000), -(gas * ((tau * tau) * gtt))
    return alpha, kappa, 1000 * v * (t * alpha - 1) / cp



def table(typ: type) -> list[list]:
    """Build rounded-input rows and power-of-two bounds from mirror errors only."""
    rows, worst = [], [0.0] * 3
    grids = [([0.1, 3, 20, 80, 100], [273.15, 277, 300, 450, 623.15]),
             ([0.001, 1, 10, 30], [400, 500, 700, 1000])]
    for wanted, (pressures, temperatures) in enumerate(grids, 1):
        for pressure in pressures:
            for temperature in temperatures:
                p, t = float(typ(pressure)), float(typ(temperature))
                if region(p, t) != wanted:
                    continue
                oracle = coefficients(p, t, wanted, mirror=False)
                with mp.workdps(100):
                    # Differentiate v and h independently of the coefficient formulas.
                    fn = getattr(F, f"region{wanted}")
                    a, b = mpf(p), mpf(t)
                    v = fn(a, b, route="O")["v"]
                    vt = mp.diff(lambda x, fn=fn, a=a: fn(a, x, route="O")["v"], b)
                    vp = mp.diff(lambda x, fn=fn, b=b: fn(x, b, route="O")["v"], a)
                    ht = mp.diff(lambda x, fn=fn, a=a: fn(a, x, route="O")["h"], b)
                    hp = mp.diff(lambda x, fn=fn, b=b: fn(x, b, route="O")["h"], a)
                    other = vt / v, -vp / v, -hp / ht
                    for a, b in zip(oracle, other, strict=True):
                        if abs(a - b) > mpf("1e-30") * abs(a):
                            msg = f"O/S disagreement at {p}, {t}: {a}, {b}"
                            raise ArithmeticError(msg)
                mirrored = coefficients(p, t, wanted, mirror=True)
                fields = []
                for i, (reference, y) in enumerate(zip(oracle, mirrored, strict=True)):
                    o = float(reference)
                    scale = abs(o)
                    error = abs(float(typ(y)) - o) / (np.finfo(typ).eps * scale)
                    worst[i] = max(worst[i], float(error))
                    fields.extend([o, scale, 0])
                rows.append(["thermal_coefficients_pt", p, t, "-", *fields])
    for row in rows:
        for i, error in enumerate(worst):
            row[6 + 3 * i] = 2 ** math.ceil(math.log2(max(16, 4 * error)))
    errors = [(math.nan, math.nan, "InvalidInput:p"), (0, 300, "InvalidInput:p"),
              (101, 300, "OutOfRange:p"), (25, 650, "OutOfRange:p"),
              (1, 1500, "OutOfRange:t"), (1, math.nan, "InvalidInput:t"),
              (1, 0, "InvalidInput:t"), (1, 250, "OutOfRange:t"),
              (60, 1500, "OutOfRange:p")]
    rows.extend(["thermal_coefficients_pt", p, t, error, *([0] * 9)] for p, t, error in errors)
    return rows


def main() -> None:
    """Write versioned tables with reproducible dates and bound definitions."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for typ, suffix in ((np.float64, ""), (np.float32, "_f32")):
        header = [
            (f"# generator: tools/oracle/gen_thermal_coefficients.py 1.0; date {args.date}; "
             f"python {platform.python_version()}; mpmath {mpmath.__version__}; "
             f"numpy {np.__version__}"),
            (f"# {typ.__name__}; rounded inputs; function p(MPa) t(K) error "
             "(oracle scale k) for alpha(1/K), kappa(1/MPa), mu(K/MPa); tab separated"),
            "# O: 60-digit analytic; S: 100-digit diff(v,h), relative agreement <= 1e-30",
            "# |y-o| <= k eps scale; scale=|o|; k=pow2 >= max(16,4*worst numpy mirror error)",
        ]
        with mp.workdps(60):
            text = "\n".join(header + ["\t".join(map(str, row)) for row in table(typ)]) + "\n"
        (HERE.parent.parent / "tests" / "data" / f"thermal_coefficients{suffix}.tsv").write_text(
            text, encoding="utf-8")


if __name__ == "__main__":
    main()
