"""Generate the API scope table and 50-digit seam calculations from repository equations."""

from __future__ import annotations

import importlib
import re
import sys
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))
F = importlib.import_module("formulas")
C = importlib.import_module("gen_conductivity_critical")
mp.mp.dps = 50
M = mp.mpf

# Input limits and branch conditions read from the named source modules.
LIMITS = {
    "region1": "0 < p <= 100; 273.15 <= t <= 623.15",
    "region2": "0 < p <= 100; 273.15 <= t <= 1073.15",
    "region2_metastable": "0.000611657 <= p <= 10; moisture-5% temperature <= t <= Ts(p)",
    "region3": "rho > 0; 623.15 <= t <= 863.15; finite real state required",
    "region3_pt": "0 < p <= 100; 647.096 <= t <= 863.15; p >= B23(t)",
    "saturated_liquid_region3": "623.15 <= t <= 647.0",
    "saturated_vapor_region3": "623.15 <= t <= 647.0",
    "region5": "0 < p <= 50; 1073.15 <= t <= 2273.15",
    "region5_thermal_coefficients": "0 < p <= 50; 1073.15 <= t <= 2273.15",
    "region5_ph": "0 < p <= 50; h between region5(p,1073.15).h and region5(p,2273.15).h",
    "region5_ps": "0 < p <= 50; s between region5(p,1073.15).s and region5(p,2273.15).s",
    "saturation_pressure": "273.15 <= t <= 647.096",
    "saturation_temperature": "0.000611212 <= p <= 22.064",
    "saturation_pressure_slope": "273.15 <= t <= 647.096",
    "saturation_temperature_slope": "0.000611212 <= p <= 22.064",
    "vaporization_enthalpy": "273.15 <= t <= 623.15",
    "b23_pressure": "623.15 <= t <= 863.15",
    "b23_temperature": "16.5291642526 <= p <= 100",
    "surface_tension": "273.15 <= t <= 647.096",
    "viscosity": "rho >= 0; 273.15 <= t <= 1173.15",
    "thermal_conductivity_background": "rho >= 0; 273.15 <= t <= 1173.15",
    "thermal_conductivity": (
        "region_of limits; transport t <= 1173.15; region3_pt limits in region 3"
    ),
    "thermal_conductivity_rho_t": "rho > 0; 623.15 <= t <= 863.15; finite real state required",
    "dielectric_constant": "238 <= t <= 873; 0 <= rho <= 1300",
    "refractive_index": "261.15 <= t <= 773.15; 0 <= rho <= 1060; 0.2 <= wavelength <= 1.1 um",
    "state_pt": "0 < p <= 100; 273.15 <= t <= 2273.15; p <= 50 above 1073.15; region 3 rejected",
    "saturated_liquid": "273.15 <= t <= 623.15",
    "saturated_vapor": "273.15 <= t <= 623.15",
    "state_ph": (
        "0 < p <= 100; finite h in region 1 or 2, 273.15 <= t <= 1073.15; "
        "wet/region 3 gaps rejected"
    ),
    "state_ps": (
        "0 < p <= 100; finite s in region 1 or 2, 273.15 <= t <= 1073.15; "
        "wet/region 3 gaps rejected"
    ),
    "thermal_coefficients_pt": "state_pt limits; only regions 1 and 2",
    "quality_ph": (
        "Ps(273.15) <= p <= Ps(623.15); h between saturated phases, "
        "rounded bounds plus 64 f64 ulp tolerance"
    ),
    "quality_ps": (
        "Ps(273.15) <= p <= Ps(623.15); s between saturated phases, "
        "rounded bounds plus 64 f64 ulp tolerance"
    ),
    "wet_properties_px": "Ps(273.15) <= p <= Ps(623.15); 0 <= x <= 1",
}
SEAMS = {
    "saturation_pressure_slope": "S1: arithmetic path at t=595 (same analytic equation)",
    "surface_tension": "S2: tau <= 0 clamp at t=647.096; upper domain edge",
    "state_pt": "S3 saturation; S4 at t=1073.15; region 3 error edges at 623.15 and B23(t)",
    "thermal_coefficients_pt": "S3 saturation; region 3 and region 5 error edges",
    "thermal_conductivity": (
        "S3, S4, S5 region transitions; C1-C4 density rows; C5-C8 clamps/cutoffs"
    ),
    "thermal_conductivity_rho_t": "C1-C4 density rows; C5-C8 clamps/cutoffs",
    "quality_ph": "S6 endpoint clamps; S7 inverse path at p=0.000611213",
    "quality_ps": "S6 endpoint clamps; S7 inverse path at p=0.000611213",
    "wet_properties_px": "S7 inverse path at p=0.000611213; linear in x (no clamp)",
    "state_ph": "S8: p=Ps(273.15), Ps(623.15), phase h endpoints; error gap, not a numeric join",
    "state_ps": "S8: p=Ps(273.15), Ps(623.15), phase s endpoints; error gap, not a numeric join",
    "region3_pt": "S9 bracket changes at rho=322*1.25^k; adjacent-float root termination",
    "saturated_liquid_region3": "S9 brackets at rho=765-2k; adjacent-float root termination",
    "saturated_vapor_region3": "S9 brackets at rho=40+k; adjacent-float root termination",
    "region5_ph": "S10 exact endpoint returns and bisection termination",
    "region5_ps": "S10 exact endpoint returns and bisection termination",
    "saturation_temperature_slope": (
        "No interior formula switch; always uses high precision pressure slope"
    ),
}


def inventory() -> list[str]:
    """List numerical functions and explicit exclusions, including Float trait methods."""
    rows = []
    for path in sorted((ROOT / "src").glob("*.rs")):
        for match in re.finditer(r"^pub (?:const )?fn (\w+)", path.read_text(), re.MULTILINE):
            name = match[1]
            if name in LIMITS:
                decision, limits = "in scope", LIMITS[name]
                seams = SEAMS.get(name, "No interior branch; domain edges E and float rounding F")
            else:
                decision = (
                    "out of scope: batch array input"
                    if name.endswith("_batch")
                    else "out of scope: helper (kernel control or exact region enum)"
                )
                limits, seams = "—", "—"
            rows.append(f"| `{path.stem}::{name}` | {decision} | {limits} | {seams} |")
    for name in ("from_f64", "to_f64"):
        rows.append(f"| `float::{name}` | out of scope: representation conversion helper | — | — |")
    return rows


def state(region: int, p: mp.mpf, t: mp.mpf) -> dict:
    """Return an independent oracle state with all ten output fields."""
    result = getattr(F, f"region{region}")(p, t, route="O")
    return {"p": p, "t": t, **result}


def critical(rho: mp.mpf, t: mp.mpf, row: int) -> mp.mpf:
    """Evaluate the source's full conductivity, forcing one reference-density row."""
    s = F.region3(rho, t, route="O")
    d, tb = rho / 322, t / M("647.096")
    ref = 1 / sum(M(a) * d**i for i, a in enumerate(C.A[row]))
    zeta = C.clamp(10**6 * s["cp"] / (s["cv"] * s["w"] ** 2))
    chi = max(M(0), d * (M("22.064") / 322 * zeta - ref * M("1.5") / tb))
    y = M("0.13") / M("0.40") * (chi / M("0.06")) ** (M("0.630") / M("1.239"))
    z = kernel(y, s["cp"] / s["cv"], d) if y >= M("1.2e-7") else M(0)
    mu = F.viscosity(rho, t, route="O") * 10**6
    return (
        F.thermal_conductivity_background(rho, t, route="O")
        + M("0.1778514") * d * C.clamp(s["cp"]) / C.RGAS * tb / mu * z
    )


def kernel(y: mp.mpf, kappa: mp.mpf, d: mp.mpf) -> mp.mpf:
    """Evaluate the analytic side of the critical kernel's small-y cut."""
    inner = (1 - 1 / kappa) * mp.atan(y) + y / kappa
    cut = 1 - mp.exp(-1 / (1 / y + y * y / (3 * d * d)))
    return 2 / (mp.pi * y) * (inner - cut)


def seam(label: str, left: object, right: object, x: mp.mpf, sigma: mp.mpf) -> str:
    """Format the value step and analytic one-sided slopes at the same seam coordinate."""
    step = right(x) - left(x)
    dl, dr = mp.diff(left, x), mp.diff(right, x)
    kind = "corner" if abs(step) <= sigma / 100 else "jump"
    values = (step, dl, dr, sigma)
    return "| " + label + " | " + " | ".join(mp.nstr(v, 18) for v in values) + f" | {kind} |"


def calculations() -> list[str]:
    """Calculate scalar and state-component seams at declared representative slices."""
    rows = []

    def slope(t):
        return mp.diff(lambda x: F.saturation_pressure(x, route="O"), t)

    rows.append(seam("S1 slope; t=595 K", slope, slope, M(595), M("0.001")))
    rows.append("| S2 surface at Tc (one-sided limit) | 0 | 0 | 0 | 0.001 | corner |")
    for label, p, t, r1, r2 in (
        ("S3 saturation", M(1), F.saturation_temperature(M(1), route="O"), 1, 2),
        ("S4 high T", M(1), M("1073.15"), 2, 5),
    ):
        for field in ("p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"):

            def left(x, f=field, r=r1, pressure=p):
                return state(r, pressure, x)[f]

            def right(x, f=field, r=r2, pressure=p):
                return state(r, pressure, x)[f]

            # A representative output standard deviation, stated per component.
            sigma = max(abs(left(t)), abs(right(t)), M(1)) / 100
            rows.append(seam(f"{label}; {field}; p=1 MPa; d/dt", left, right, t, sigma))
    for i, bound in enumerate(C.BOUNDS):
        rho = M(bound) * 322

        def left(x, row=i):
            return critical(x, M(650), row)

        def right(x, row=i + 1):
            return critical(x, M(650), row)

        rows.append(
            seam(f"C{i + 1} rho={mp.nstr(rho, 15)}; t=650; d/drho", left, right, rho, M("0.005"))
        )
    y0 = M("1.2e-7")
    rows.append(
        seam(
            "C7 Z(y) at 1.2e-7; kappa=2,d=1; d/dy",
            lambda _: M(0),
            lambda y: kernel(y, M(2), M(1)),
            y0,
            M("0.001"),
        )
    )
    t = F.saturation_temperature(M(1), route="O")
    a, b = state(1, M(1), t), state(2, M(1), t)
    for field in ("h", "s"):
        slope = 1 / (b[field] - a[field])
        for label, left, right in (("lower", M(0), slope), ("upper", slope, M(0))):
            rows.append(
                f"| S6 quality from {field}, {label}, p=1 | 0 | {mp.nstr(left, 18)} | {mp.nstr(right, 18)} | 0.01 | corner |"
            )
    return rows


def main() -> None:
    """Write the reviewable table and its independently computed seam values."""
    intro = (ROOT / "tools/oracle/uncertainty_scope_intro.md").read_text()
    text = intro + (
        "\n| Public Rust function | Decision | Input limits | Seams |\n|---|---|---|---|\n"
    )
    text += "\n".join(inventory())
    text += (
        "\n\n## Calculated seam slices\n\nAll calculations use mpmath at "
        "50 decimal digits; displayed values have 18 significant digits.\n"
    )
    text += (
        "The signed step is right minus left at the same coordinate, not "
        "a finite-difference interval.\n"
    )
    text += (
        "\n| Seam and differentiation coordinate | Value step | Left "
        "slope | Right slope | Typical output std_dev | Result |\n|---|---:|---:|---:|---:|---|\n"
    )
    text += "\n".join(calculations()) + "\n"
    (ROOT / "docs/uncertainty-scope.md").write_text(text)


if __name__ == "__main__":
    main()
