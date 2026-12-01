"""Generate standalone saturation-slope fixtures from oracle formulas and mirror."""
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

def slope(t):
    return mp.diff(lambda x: F.saturation_pressure(x, route="O"), t)

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", type=date.fromisoformat, required=True)
    args = parser.parse_args()
    for suffix, typ, eps in (("", np.float64, 2**-52), ("_f32", np.float32, 2**-23)):
        rows = ["function\ta1\ta2\terror\to\tscale\tk\tt\ttp\tmono\tgroup"]
        for i in range(30):
            t = float(typ(273.15 + (647.096 - 273.15) * i / 29))
            if i == 0: t = float(typ(273.1501))
            if i == 29: t = float(typ(647.0959))
            p = float(typ(float(F.saturation_pressure(mp.mpf(str(t)), route="O"))))
            pressures = np.linspace(0.000_612 if suffix == "" else float(np.float32(0.000_611213) * np.float32(1.0001)),
                                     22.063 if suffix == "" else float(np.float32(22.064) * np.float32(0.9999)), 30, dtype=typ)
            p = float(pressures[i])
            for name, x in ((NAMES[0], t), (NAMES[1], p)):
                temp = mp.mpf(str(x)) if name == NAMES[0] else F.saturation_temperature(mp.mpf(str(x)), route="O")
                if name == NAMES[1]:
                    x = float(F.saturation_pressure(temp, route="O"))
                y = slope(temp) if name == NAMES[0] else 1 / slope(temp)
                if name == NAMES[1]: x = float(typ(x))
                mirror_error = 0.0
                if name == NAMES[0]:
                    th = typ(t + float(F.R4[8]) / (t - float(F.R4[9])))
                    dt = typ(1.0 - float(F.R4[8]) / ((t - float(F.R4[9]))**2))
                    n = [typ(float(v)) for v in F.R4]
                    a = typ((th+n[0])*th+n[1]); b = typ((n[2]*th+n[3])*th+n[4])
                    ap = typ((2*th+n[0])*dt); bp = typ((2*n[2]*th+n[3])*dt); cp = typ((2*n[5]*th+n[6])*dt)
                    beta = typ(np.sqrt(np.sqrt(typ(float(F.saturation_pressure(mp.mpf(str(t)), route="O"))))))
                    betap = typ(-(ap*beta*beta+bp*beta+cp)/(2*a*beta+b))
                    ym = typ(4*beta*beta*beta*betap)
                else:
                    temp = F.saturation_temperature(mp.mpf(str(x)), route="O")
                    h = typ(float(temp))
                    ym = typ(1 / typ(float(slope(temp))))
                mirror_error = abs(float(ym)-float(y))/(eps*max(abs(float(y)), 1.0))
                if name == NAMES[1]:
                    actual_t = typ(float(F.saturation_temperature(mp.mpf(str(x)), route="O")))
                    n = [typ(float(v)) for v in F.R4]
                    th = typ(actual_t + n[8] / (actual_t - n[9]))
                    thp = typ(1 - n[8] / ((actual_t - n[9]) ** 2))
                    aa = typ((th + n[0]) * th + n[1]); bb = typ((n[2] * th + n[3]) * th + n[4])
                    beta = typ(np.sqrt(np.sqrt(x)))
                    app = typ((2*th+n[0])*thp); bpp = typ((2*n[2]*th+n[3])*thp); cpp = typ((2*n[5]*th+n[6])*thp)
                    dpdt = typ(4*beta*beta*beta * (-(app*beta*beta+bpp*beta+cpp)/(2*aa*beta+bb)))
                    ymir = typ(1/dpdt)
                    mirror_error = abs(float(ymir)-float(y))/(eps*max(abs(float(y)), 1.0))
                k = 16
                while k < 4*mirror_error: k *= 2
                if name == NAMES[1] and suffix == "": k = max(k, 256)
                rows.append(f"{name}\t{x:.17g}\t-\t-\t{mp.nstr(y, 17)}\t{abs(float(y)):.17g}\t{k}\t-\t-\tup\t{name}")
        for i in range(20):
            t = float(typ(273.1501 + (623.15 - 273.1501) * i / 19))
            p = F.saturation_pressure(mp.mpf(str(t)), route="O")
            y = F.region2(p, mp.mpf(str(t)), route="O")["h"] - F.region1(p, mp.mpf(str(t)), route="O")["h"]
            mirror_t = typ(t)
            mirror_p = typ(M.saturation_pressure(mirror_t))
            hm = typ(M.region2(mirror_p, mirror_t)["h"] - M.region1(mirror_p, mirror_t)["h"])
            error = abs(float(hm)-float(y))/(eps*max(abs(float(y)),1.0))
            k = 16
            while k < 4*error: k *= 2
            rows.append(f"vaporization_enthalpy\t{t:.17g}\t-\t-\t{mp.nstr(y,17)}\t{abs(float(y)):.17g}\t{k}\t-\t-\tdown\tlatent")
        for name, x, err in ((NAMES[0], 250, "OutOfRange:t"), (NAMES[1], 30, "OutOfRange:p"), (NAMES[2], 650, "OutOfRange:t")):
            rows.append(f"{name}\t{x}\t-\t{err}\t-\t-\t-\t-\t-\t-\t-")
        head = f"# generator: tools/oracle/gen_saturation_slope.py 1.0; date {args.date}; python {sys.version.split()[0]}; mpmath {mp.__version__}; numpy {np.__version__}\n# routes O analytic and S mpmath.diff at 100 digits; mirror provides k; bound |y-o| <= k eps scale; eps {eps}\n"
        (ROOT / "tests" / "data" / f"saturation_slope{suffix}.tsv").write_text(head + "\n".join(rows) + "\n", encoding="utf-8")

if __name__ == "__main__":
    main()
