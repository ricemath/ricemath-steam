"""Generate states for the pair functions of src/state_pairs.rs from the independent model.

Run with the oracle Python: python -I tools/oracle/gen_state_pairs.py --date YYYY-MM-DD.
Each row is a state from the forward equations of formulas.py (route O, 60 digits): the
single-phase states of regions 1, 2 and 5 from (p, t), and the wet states from the
saturation functions with quality x. The Rust test builds the input pair from the row and
asks the pair function for the state. Region 3 is not covered (the crate has no (p, t) state there).
"""
from __future__ import annotations

import argparse
import importlib
import platform
import sys
from pathlib import Path

import mpmath
from mpmath import mp, mpf

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
F = importlib.import_module("formulas")
ROOT = HERE.parent.parent


def psat(t: float) -> mpf:
    """Saturation pressure from the independent equations."""
    return F.saturation_pressure(mpf(t), route="O")


def digits(x: mpf) -> str:
    """Seventeen significant digits."""
    return mpmath.nstr(x, 17, min_fixed=1, max_fixed=0)


def single_rows() -> list[list]:
    """States of regions 1, 2 and 5."""
    rows = []
    cold = [273.5, 274, 275, 276, 277, 278, 280, 290, 300, 320]
    for t in [*cold, 350, 400, 450, 500, 550, 600, 623.0]:
        rows.extend(
            ("single", 1, p, t, F.region1(mpf(p), mpf(t), route="O"))
            for p in [0.5, 2, 5, 10, 16.6, 20, 30, 50, 75, 100]
            if p > float(psat(t)) * 1.0001
        )
    for t in [300, 350, 400, 450, 500, 560, 623.0, 640, 700, 800, 860, 900, 1000, 1070]:
        for p in [0.0007, 0.001, 0.01, 0.1, 0.5, 1, 2, 5, 10, 16, 20, 30, 50, 90]:
            if t <= 623.15 and p >= float(psat(t)) * 0.9999:
                continue
            border = float(F.b23_pressure(mpf(t), route="O"))
            if 623.15 < t <= 863.15 and p >= border * 0.999:
                continue
            rows.append(("single", 2, p, t, F.region2(mpf(p), mpf(t), route="O")))
    for t in [1074, 1100, 1300, 1500, 1800, 2000, 2200]:
        rows.extend(
            ("single", 5, p, t, F.region5(mpf(p), mpf(t), route="O"))
            for p in [0.01, 0.1, 1, 10, 30, 50]
        )
    return rows


def wet_rows() -> list[list]:
    """Wet states at saturation temperatures, with quality x."""
    rows = []
    for t in [273.16, 275, 280, 300, 330, 360, 400, 450, 500, 550, 600, 620]:
        p = psat(t)
        liquid = F.region1(p, mpf(t), route="O")
        vapor = F.region2(p, mpf(t), route="O")
        for x in ["0", "0.05", "0.3", "0.5", "0.8", "0.99", "1"]:
            props = {k: liquid[k] + mpf(x) * (vapor[k] - liquid[k]) for k in ["v", "u", "h", "s"]}
            props["v"] = liquid["v"] + mpf(x) * (vapor["v"] - liquid["v"])
            rows.append(("wet", x, p, t, props))
    return rows


def main() -> None:
    """Write tests/data/state_pairs.tsv with the provenance header."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.dps = 60
    lines = [
        (
            f"# generator: tools/oracle/gen_state_pairs.py 1.0; date {args.date}; "
            f"python {platform.python_version()}; mpmath {mpmath.__version__}"
        ),
        "# route O: forward equations of formulas.py at 60 digits",
        "# units: p MPa, t K, v m^3/kg, u and h kJ/kg, s kJ/(kg K)",
        "# wet rows: column region is the quality x; the state mixes saturated liquid and vapor",
        "kind\tregion\tp\tt\tv\tu\th\ts",
    ]
    for kind, region, p, t, props in single_rows() + wet_rows():
        vals = [digits(mpf(p)), digits(mpf(t))] + [digits(props[k]) for k in ["v", "u", "h", "s"]]
        lines.append("\t".join([kind, str(region), *vals]))
    out = ROOT / "tests" / "data"
    out.mkdir(exist_ok=True)
    (out / "state_pairs.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
