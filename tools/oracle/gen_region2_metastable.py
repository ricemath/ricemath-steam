"""Generate independent metastable vapor values from IAPWS R7-97(2012).

Read directly: equations (1), (9), (16), (18), (19), tables 10 (footnote),
12, 16, 17, 18 and section 6.2 range. Attribution: International Association
for the Properties of Water and Steam. No crate code is read or called.
"""

from __future__ import annotations

import argparse
import importlib
import sys
from datetime import date
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np

if TYPE_CHECKING:
    from mpmath.ctx_mp_python import _mpf

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))
F = importlib.import_module("formulas")
M = importlib.import_module("mirror")
# Table 10 including its footnote; read: direct.
IDEAL = (
    (0, "-0.96937268393049e1"),
    (1, "0.10087275970006e2"),
    (-5, "-0.56087911283020e-2"),
    (-4, "0.71452738081455e-1"),
    (-3, "-0.40710498223928"),
    (-2, "0.14240819171444e1"),
    (-1, "-0.43839511319450e1"),
    (2, "-0.28408632460772"),
    (3, "0.21268463753307e-1"),
)
# Table 16, equation (19); read: direct.
RESIDUAL = (
    (1, 0, "-0.73362260186506e-2"),
    (1, 2, "-0.88223831943146e-1"),
    (1, 5, "-0.72334555213245e-1"),
    (1, 11, "-0.40813178534455e-2"),
    (2, 1, "0.20097803380207e-2"),
    (2, 7, "-0.53045921898642e-1"),
    (2, 16, "-0.76190409086970e-2"),
    (3, 4, "-0.63498037657313e-2"),
    (3, 16, "-0.86043093028588e-1"),
    (4, 7, "0.75321581522770e-2"),
    (4, 10, "-0.79238375446139e-2"),
    (5, 9, "-0.22888160778447e-3"),
    (5, 10, "-0.26456501482810e-2"),
)
ORACLE = F.gibbs_ideal_plus("1", "540", IDEAL, RESIDUAL, "0.5")
# Table 18 as printed; read: direct. These are source values, not hand-written fixtures.
VERIFY = (
    (1, 450, ("0.192516540", "2768.81115", "2576.29461", "6.56660377", "2.76349265", "498.408101")),
    (1, 440, ("0.186212297", "2740.15123", "2553.93894", "6.50218759", "2.98166443", "489.363295")),
    (
        1.5,
        450,
        ("0.121685206", "2721.34539", "2538.81758", "6.29170440", "3.62795578", "481.941819"),
    ),
)
FIELDS = ("v", "h", "u", "s", "cp", "w")
HALF_DIGITS = ("5e-10", "5e-6", "5e-6", "5e-9", "5e-9", "5e-7")


def mirror(p: float, t: float) -> dict:
    """Float64 Horner mirror used only to set bounds, never to generate oracle values."""
    pi, tau = np.float64(p), np.float64(540.0 / t)
    d = M.series(RESIDUAL, pi, tau - 0.5)
    ideal = tuple((0, j, n) for j, n in IDEAL)
    i0, i1, i2 = M.group_sums(ideal, tau)
    g = (np.log(pi) + i0 + d[0], 1 / pi + d[1], d[2] - 1 / (pi * pi), i1 + d[3], i2 + d[4], d[5])
    return M.from_gibbs(pi, np.float64(t), pi, tau, g)


def moisture_temperature(p: _mpf, ts: _mpf) -> _mpf:
    """Independent root solve for 95% equilibrium enthalpy, section 6.2."""
    hf = F.region1(p, ts, route="O")["h"]
    hg = F.region2(p, ts, route="O")["h"]
    target = hg - mp.mpf("0.05") * (hg - hf)
    return mp.findroot(
        lambda t: ORACLE(p, t, route="O")["h"] - target, (mp.fsub(ts, 1), mp.fsub(ts, 20))
    )


def points() -> list[tuple[float, float, dict[str, tuple[str, str]]]]:
    """Verification points and interiors spanning the pressure and moisture domain."""
    result: list[tuple[float, float, dict[str, tuple[str, str]]]] = [
        (p, t, dict(zip(FIELDS, zip(values, HALF_DIGITS, strict=True), strict=True)))
        for p, t, values in VERIFY
    ]
    for text in ("0.000611657", "0.001", "0.01", "0.1", "1", "5", "10"):
        p = mp.mpf(text)
        ts = F.saturation_temperature(p, route="O")
        lower = moisture_temperature(p, ts)
        for fraction in ("0.0001", "0.1", "0.5", "0.9", "0.9999"):
            t = lower + mp.mpf(fraction) * (ts - lower)
            result.append((float(p), float(t), {}))
    return result


def rows_for(typ: type, eps: float) -> list[str]:
    """Compare O at 60 digits to S at 100 digits and the float mirror."""
    rows = ["function\ta1\ta2\terror\to\tscale\tk\tt\ttp\tmono\tgroup"]
    for pressure, temperature, verification in points():
        p, t = float(typ(pressure)), float(typ(temperature))
        with mp.workdps(60):
            oracle = ORACLE(mp.mpf(p), mp.mpf(t), route="O")
        with mp.workdps(100):
            numeric = ORACLE(mp.mpf(p), mp.mpf(t), route="S")
        mirrored = mirror(p, t)
        for field, expected in oracle.items():
            assert abs(expected - numeric[field]) <= mp.mpf("1e-45") * abs(expected)
            scale = max(abs(float(expected)), float(mp.mpf(F.R) * t) if field in {"h", "u"} else 0)
            if field == "s":
                scale = max(scale, float(F.R))
            error = abs(float(typ(mirrored[field])) - float(expected)) / (eps * scale)
            k = 16
            while k < 4 * error:
                k *= 2
            printed, half = verification.get(field, ("-", "-"))
            if printed != "-" and typ is np.float64:
                assert abs(expected - mp.mpf(printed)) <= mp.mpf(half)
            rows.append(
                f"region2_metastable.{field}\t{p:.17g}\t{t:.17g}\t-\t"
                f"{float(expected):.17g}\t{scale:.17g}\t{k}\t{printed}\t{half}\t-\t-"
            )
    return rows


def main() -> None:
    """Write reproducible f64/f32 reference files; date must be supplied explicitly."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", type=date.fromisoformat, required=True)
    args = parser.parse_args()
    for suffix, typ, eps in (("", np.float64, 2**-52), ("_f32", np.float32, 2**-23)):
        header = (
            f"# generator: tools/oracle/gen_region2_metastable.py 1.0; date {args.date}; "
            f"python {sys.version.split()[0]}; mpmath {mp.__version__}; numpy {np.__version__}\n"
            "# O analytic 60 digits; S mpmath.diff 100 digits; T IAPWS table 18; "
            "bound |y-o| <= k eps scale, k >= 4 times float mirror error, minimum 16\n"
        )
        path = ROOT / "tests" / "data" / f"region2_metastable{suffix}.tsv"
        with mp.workdps(60):
            path.write_text(header + "\n".join(rows_for(typ, eps)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
