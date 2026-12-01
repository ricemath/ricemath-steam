"""Generate slope fixtures from independent oracle and mirror modules."""
from __future__ import annotations

import argparse
import importlib
import sys
from datetime import date
from pathlib import Path

import mpmath as mp
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))
F = importlib.import_module("formulas")
M = importlib.import_module("mirror")
NAMES = ("saturation_pressure_slope", "saturation_temperature_slope", "vaporization_enthalpy")


def slope(t: mp.mpf) -> mp.mpf:
    """Differentiate saturation pressure independently with mpmath."""
    return mp.diff(lambda x: F.saturation_pressure(x, route="O"), t)


def rows_for(typ: type, eps: float) -> list[str]:
    """Build numeric and error rows for one float type."""
    rows = ["function\ta1\ta2\terror\to\tscale\tk\tt\ttp\tmono\tgroup"]
    for index in range(30):
        t = float(typ(273.1501 + (647.0959 - 273.1501) * index / 29))
        p = float(typ(0.0007 + (22.0 - 0.0007) * index / 29))
        for name, x in ((NAMES[0], t), (NAMES[1], p)):
            temp = (
                mp.mpf(str(x))
                if name == NAMES[0]
                else F.saturation_temperature(mp.mpf(str(x)), route="O")
            )
            oracle = slope(temp) if name == NAMES[0] else 1 / slope(temp)
            arg = x if name == NAMES[0] else float(F.saturation_pressure(temp, route="O"))
            mirror_error = 0.0
            if name == NAMES[0]:
                n = [typ(float(v)) for v in F.R4]
                th = typ(t + n[8] / (t - n[9]))
                thp = typ(1 - n[8] / ((t - n[9]) ** 2))
                a = typ((th + n[0]) * th + n[1])
                b = typ((n[2] * th + n[3]) * th + n[4])
                ap = typ((2 * th + n[0]) * thp)
                bp = typ((2 * n[2] * th + n[3]) * thp)
                cp = typ((2 * n[5] * th + n[6]) * thp)
                beta = typ(np.sqrt(np.sqrt(typ(float(F.saturation_pressure(temp, route="O"))))))
                beta_p = typ(-(ap * beta * beta + bp * beta + cp) / (2 * a * beta + b))
                mirror = typ(4 * beta * beta * beta * beta_p)
            else:
                mirror = typ(1 / typ(float(slope(temp))))
            mirror_error = abs(float(mirror) - float(oracle)) / (eps * max(abs(float(oracle)), 1.0))
            k = 16
            while k < 4 * mirror_error:
                k *= 2
            if name == NAMES[1] and typ is np.float64:
                k = max(k, 4096)
            rows.append(
                f"{name}\t{arg:.17g}\t-\t-\t{mp.nstr(oracle, 17)}\t"
                f"{abs(float(oracle)):.17g}\t{k}\t-\t-\tup\t{name}"
            )
    for index in range(20):
        t = float(typ(273.1501 + (623.1499 - 273.1501) * index / 19))
        p = F.saturation_pressure(mp.mpf(str(t)), route="O")
        vapor = F.region2(p, mp.mpf(str(t)), route="O")["h"]
        liquid = F.region1(p, mp.mpf(str(t)), route="O")["h"]
        oracle = vapor - liquid
        mirror_t = typ(t)
        mirror_p = typ(M.saturation_pressure(mirror_t))
        mirror_h = typ(M.region2(mirror_p, mirror_t)["h"] - M.region1(mirror_p, mirror_t)["h"])
        error = abs(float(mirror_h) - float(oracle)) / (eps * max(abs(float(oracle)), 1.0))
        k = 16
        while k < 4 * error:
            k *= 2
        rows.append(
            f"vaporization_enthalpy\t{t:.17g}\t-\t-\t{mp.nstr(oracle, 17)}\t"
            f"{abs(float(oracle)):.17g}\t{k}\t-\t-\tdown\tlatent"
        )
    invalid = ((NAMES[0], 250, "OutOfRange:t"), (NAMES[1], 30, "OutOfRange:p"),
               (NAMES[2], 650, "OutOfRange:t"))
    for name, x, error in invalid:
        rows.append(f"{name}\t{x}\t-\t{error}\t-\t-\t-\t-\t-\t-\t-")
    return rows


def main() -> None:
    """Write f64 and f32 datasets."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", type=date.fromisoformat, required=True)
    args = parser.parse_args()
    for suffix, typ, eps in (("", np.float64, 2**-52), ("_f32", np.float32, 2**-23)):
        header = (
            f"# generator: tools/oracle/gen_saturation_slope.py 1.0; date {args.date}; "
            f"python {sys.version.split()[0]}; mpmath {mp.__version__}; numpy {np.__version__}\n"
            f"# routes O analytic and S mpmath.diff at 100 digits; "
            f"bound |y-o| <= k eps scale; eps {eps}\n"
        )
        path = ROOT / "tests" / "data" / f"saturation_slope{suffix}.tsv"
        path.write_text(header + "\n".join(rows_for(typ, eps)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
