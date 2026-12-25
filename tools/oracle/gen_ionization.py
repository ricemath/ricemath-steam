#!/usr/bin/env python3
"""Independent reference values for IAPWS R11-24 (ionization constant of H2O).

Written from the equations (2), (3), (4) and Table 1 of the release in docs/sources/
(iapws-r11-24-ionization-constant-release.pdf), with mpmath at 50 digits. It shares no code
with the crate. Writes tests/data/ionization_reference.tsv:
  kind, T/K, rho/(g cm^-3), pKw
where kind is "check" for the rows of Table 2 of the release (its printed digits) and
"grid" for 200 generated points.

Run: python3 tools/oracle/gen_ionization.py
"""

import os

import mpmath as mp

mp.mp.dps = 50

# Table 1 of the release, signs as printed in the release (p. 4).
ALPHA0 = mp.mpf("-0.702132")
ALPHA1 = mp.mpf("8681.05")
ALPHA2 = mp.mpf("-24145.1")
BETA0 = mp.mpf("0.813876")
BETA1 = mp.mpf("-51.4471")
BETA2 = mp.mpf("-0.469920")
N = 6
MW = mp.mpf("18.015268")

# Table 2 of the release (p. 5): T/K, rho/(g cm^-3), pKw as printed.
TABLE2 = [
    ("300", "1.0", "13.906672"),
    ("600", "0.07", "20.161651"),
    ("600", "0.7", "11.147093"),
    ("800", "0.2", "14.487671"),
    ("800", "1.2", "6.4058649"),
    ("1270", "0.0", "35.081557"),
]


def pkg(t):
    """Equation (4): ideal-gas pKw(T)."""
    return (mp.mpf("0.61415") + mp.mpf("48251.33") / t - mp.mpf("67707.93") / t**2
            + mp.mpf("10102100") / t**3)


def pkw(t, rho):
    """Equations (2) and (3): pKw at temperature t (K) and density rho (g/cm^3)."""
    t = mp.mpf(t)
    rho = mp.mpf(rho)
    z = rho * mp.exp(ALPHA0 + ALPHA1 / t + ALPHA2 / t**2 * rho ** (mp.mpf(2) / 3))
    bracket = mp.log10(1 + z) - z / (z + 1) * rho * (BETA0 + BETA1 / t + BETA2 * rho)
    return -2 * N * bracket + pkg(t) + 2 * mp.log10(MW / 1000)


def grid_points():
    """200 deterministic points: 20 temperatures x 10 densities inside the range."""
    temps = [273.15 + k * (1000.0 / 19.0) for k in range(20)]
    dens = [0.0, 0.05, 0.1, 0.25, 0.4, 0.6, 0.8, 1.0, 1.2, 1.69]
    out = []
    for t in temps:
        for r in dens:
            out.append((t, r))
    return out


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    out_path = os.path.join(here, "..", "..", "tests", "data", "ionization_reference.tsv")
    lines = ["# kind\tT_K\trho_g_cm3\tpKw_printed_or_mpmath_50_digits"]
    for t, r, v in TABLE2:
        lines.append("check\t%s\t%s\t%s" % (t, r, v))
    for t, r in grid_points():
        val = pkw(mp.mpf(repr(t)), mp.mpf(repr(r)))
        lines.append("grid\t%r\t%r\t%s" % (t, r, mp.nstr(val, 30)))
    with open(out_path, "w", encoding="utf-8") as fh:
        fh.write("\n".join(lines) + "\n")
    print("wrote %d rows to %s" % (len(lines) - 1, os.path.normpath(out_path)))


if __name__ == "__main__":
    main()
