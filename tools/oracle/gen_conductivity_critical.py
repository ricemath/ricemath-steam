"""Generate the conductivity fixtures with the critical enhancement (IAPWS R15-11, Eq. 15 to 26).

Independent of the crate: IF97 states come from formulas.py (route O, mpmath), the derivative
(d rho / d p) at constant temperature comes from mpmath.diff, not from cp, cv and w.
"""

from __future__ import annotations

import argparse
import importlib
import struct
import sys
from datetime import date
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp

if TYPE_CHECKING:
    from mpmath.ctx_mp_python import _mpf

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))
F = importlib.import_module("formulas")
mp.mp.dps = 60
M = mp.mpf

# Constants of the release (Table 3, Eq. 6, Table 6, Eq. 26), read directly from the release.
LAM, QD_INV, NU, GAMMA, XI0, GAM0, TR = (
    M("177.8514"),
    M("0.40"),
    M("0.630"),
    M("1.239"),
    M("0.13"),
    M("0.06"),
    M("1.5"),
)
RGAS = M("0.46151805")
A = (
    (
        "6.53786807199516",
        "-5.61149954923348",
        "3.39624167361325",
        "-2.27492629730878",
        "10.2631854662709",
        "1.97815050331519",
    ),
    (
        "6.52717759281799",
        "-6.30816983387575",
        "8.08379285492595",
        "-9.82240510197603",
        "12.1358413791395",
        "-5.54349664571295",
    ),
    (
        "5.35500529896124",
        "-3.96415689925446",
        "8.91990208918795",
        "-12.0338729505790",
        "9.19494865194302",
        "-2.16866274479712",
    ),
    (
        "1.55225959906681",
        "0.464621290821181",
        "8.93237374861479",
        "-11.0321960061126",
        "6.16780999933360",
        "-0.965458722086812",
    ),
    (
        "1.11999926419994",
        "0.595748562571649",
        "9.88952565078920",
        "-10.3255051147040",
        "4.66861294457414",
        "-0.503243546373828",
    ),
)
BOUNDS = ("0.310559006", "0.776397516", "1.242236025", "1.863354037")
CLAMP = M(10) ** 13


def zeta_ref(d: _mpf) -> _mpf:
    """Eq. 25: dimensionless zeta at the reference temperature."""
    j = sum(1 for b in BOUNDS if d > M(b))
    return mp.fdiv(1, sum(M(a) * mp.power(d, i) for i, a in enumerate(A[j])))


def clamp(v: _mpf) -> _mpf:
    """Footnote 2 of the release."""
    return CLAMP if (v < 0 or v > CLAMP) else v


def lam(rho: _mpf, t: _mpf, props: dict, dpdrho_inv: _mpf) -> _mpf:
    """Eq. 15 in W/(m K); dpdrho_inv is (d rho / d p) at t in kg/(m^3 MPa)."""
    d, tb = mp.fdiv(rho, 322), t / M("647.096")
    zeta = clamp(dpdrho_inv * M("22.064") / 322)
    dchi = max(M(0), d * (zeta - zeta_ref(d) * TR / tb))
    xi = XI0 * (dchi / GAM0) ** (NU / GAMMA)
    y = xi / QD_INV
    kappa = props["cp"] / props["cv"]
    if y < M("1.2e-7"):
        z = M(0)
    else:
        z = (
            2
            / (mp.pi * y)
            * (
                ((1 - 1 / kappa) * mp.atan(y) + y / kappa)
                - (1 - mp.exp(-1 / (1 / y + y**2 / (3 * d**2))))
            )
        )
    mu = F.viscosity(rho, t, route="O") * 10**6
    l2 = LAM * d * (clamp(props["cp"]) / RGAS) * tb / mu * z / 1000
    return F.thermal_conductivity_background(rho, t, route="O") + l2


def row_pt(region: int, p: float, t: float) -> str:
    """One (p, t) row for region 1 or 2."""
    fn = F.region1 if region == 1 else F.region2
    pm, tm = M(repr(p)), M(repr(t))
    props = fn(pm, tm, route="O")
    drho = mp.diff(lambda x: fn(x, tm, route="O")["rho"], pm)
    return (
        f"thermal_conductivity\t{p!r}\t{t!r}\t-\t"
        f"{mp.nstr(lam(props['rho'], tm, props, drho), 17)}\t1e-8"
    )


def row_rt(rho: float, t: float) -> str:
    """One (rho, t) row for region 3."""
    rm, tm = M(repr(rho)), M(repr(t))
    props = F.region3(rm, tm, route="O")
    dpdrho = mp.diff(lambda r: F.region3(r, tm, route="O")["p"], rm)
    return (
        f"thermal_conductivity_rho_t\t{rho!r}\t{t!r}\t-\t"
        f"{mp.nstr(lam(rm, tm, props, 1 / dpdrho), 17)}\t1e-8"
    )


RT_INPUTS = (
    (222.0, 647.35),
    (322.0, 647.35),
    (400.0, 700.0),
    (150.0, 700.0),
    (500.0, 650.0),
    (600.0, 630.0),
)


def f32(x: float) -> float:
    """Return the float32 value nearest to x, as a double that holds it exactly."""
    return struct.unpack("<f", struct.pack("<f", x))[0]


def rows_for(*, round32: bool) -> list[str]:
    """All data rows; with round32, the (rho, t) rows take float32 inputs (Float test)."""
    rows = ["function\ta1\ta2\terror\to\trel"]
    for p, t in (
        (0.1, 300.0),
        (20.0, 400.0),
        (50.0, 620.0),
        (80.0, 500.0),
        (10.0, 323.15),
        (25.0, 273.15),
    ):
        rows.append(row_pt(1, p, t))
    for p, t in (
        (0.3, 650.0),
        (50.0, 800.0),
        (1.0, 500.0),
        (0.01, 400.0),
        (10.0, 900.0),
        (30.0, 1000.0),
    ):
        rows.append(row_pt(2, p, t))
    for rho, t in RT_INPUTS:
        if round32:
            rows.append(row_rt(f32(rho), f32(t)))
        else:
            rows.append(row_rt(rho, t))
    rows += [
        "thermal_conductivity\t-1\t300\tInvalidInput:p\t-\t-",
        "thermal_conductivity\t0.1\t200\tOutOfRange:t\t-\t-",
        "thermal_conductivity\t200\t300\tOutOfRange:p\t-\t-",
        "thermal_conductivity_rho_t\t-1\t650\tInvalidInput:rho\t-\t-",
    ]
    if round32:
        # Owner decision 2026-12-23: the f32 file carries rel 1e-5 on every value row.
        rows = [r.replace("\t1e-8", "\t1e-5") if r.endswith("\t1e-8") else r for r in rows]
    return rows


def main() -> None:
    """Write the fixture files: f64 inputs, and f32 inputs for the Float test."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", type=date.fromisoformat, required=True)
    args = parser.parse_args()
    generator = (
        f"# generator: tools/oracle/gen_conductivity_critical.py 1.0; date {args.date}; "
        f"python {sys.version.split()[0]}; mpmath {mp.__version__}\n"
    )
    route = (
        f"# route O: mpmath at {mp.mp.dps} digits, formulas.py states, "
        "mpmath.diff for (d rho / d p); "
        "bound |y-o| <= rel |o|\n"
    )
    (ROOT / "tests" / "data" / "conductivity_critical.tsv").write_text(
        generator + route + "\n".join(rows_for(round32=False)) + "\n", encoding="utf-8"
    )
    f32_note = (
        "# rho and t of the thermal_conductivity_rho_t rows rounded to float32 and written "
        "exactly;\n"
        "# o is computed at those inputs (near the critical point the input itself moves "
        "the value)\n"
    )
    (ROOT / "tests" / "data" / "conductivity_critical_f32.tsv").write_text(
        generator + route + f32_note + "\n".join(rows_for(round32=True)) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    main()
