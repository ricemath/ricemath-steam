"""Generate the API scope table and 50-digit seam calculations from repository equations."""

from __future__ import annotations

import importlib
import re
import sys
from functools import partial
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp

if TYPE_CHECKING:
    from collections.abc import Callable

    from mpmath.ctx_mp_python import _mpf

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))
F = importlib.import_module("formulas")
C = importlib.import_module("gen_conductivity_critical")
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
    "b23_temperature": "16.5291643 <= p <= 100",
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
            elif name.endswith(("_u", "_propagate")) and name.rsplit("_", 1)[0] in LIMITS:
                base = name.rsplit("_", 1)[0]
                kind = "uncertain form of" if name.endswith("_u") else "gradient form of"
                decision, limits = "in scope", f"{LIMITS[base]}; {kind} `{path.stem}::{base}`"
                seams = "Same as the plain function"
            elif path.stem == "whole_task":
                decision = (
                    "not in scope for the C forms: the result is a record; "
                    "each part has its own form for uncertain numbers"
                )
                limits, seams = "—", "—"
            elif name.endswith("_batch"):
                decision, limits, seams = "out of scope: batch array input", "—", "—"
            elif name in ("batch_kernel", "force_scalar_kernel", "region_of"):
                decision = "out of scope: helper or exact region enum"
                limits, seams = "—", "—"
            else:
                sys.exit(f"scope decision needed for {path.stem}::{name}")
            rows.append(f"| `{path.stem}::{name}` | {decision} | {limits} | {seams} |")
    rows.extend(
        f"| `uncertain::{name}` | out of scope: constructor or accessor "
        "of the uncertain number type | — | — |"
        for name in ("new", "exact", "value", "std_dev")
    )
    rows.extend(
        f"| `float::{name}` | out of scope: representation conversion helper | — | — |"
        for name in ("from_f64", "to_f64")
    )
    return rows


def c_inventory() -> list[str]:
    """Read every C function declaration and map its decision to the plain Rust API."""
    header = (ROOT / "capi/include/ricemath_steam.h").read_text()
    rows = []
    for name in re.findall(r"\b(rm_steam_\w+)\(", header):
        function = name.removeprefix("rm_steam_").removesuffix("_f32")
        if function in LIMITS:
            decision = "in scope"
            detail = LIMITS[function] + "; " + SEAMS.get(function, "E, F; no interior formula seam")
        else:
            decision = "out of scope: exact enum, batch array, or metadata helper"
            detail = "No uncertainty propagation"
        rows.append(f"| `{name}` | {decision} | {detail} |")
    return rows


def state(region: int, p: _mpf, t: _mpf) -> dict:
    """Return an independent oracle state with all ten output fields."""
    if region == 3:
        rho = mp.findroot(
            lambda r: F.region3(r, t, route="O")["p"] - p, M(650) if t < M("647.096") else M(200)
        )
        result = F.region3(rho, t, route="O")
        result["rho"] = rho
    else:
        result = getattr(F, f"region{region}")(p, t, route="O")
    return {"p": p, "t": t, **result}


def critical(rho: _mpf, t: _mpf, row: int) -> _mpf:
    """Evaluate the source's full conductivity, forcing one reference-density row."""
    return conductivity(F.region3(rho, t, route="O"), t, row)


def conductivity(s: dict, t: _mpf, row: int) -> _mpf:
    """Apply the source critical formula to an independent thermodynamic state."""
    rho = s["rho"] if "rho" in s else 1 / s["v"]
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


def kernel(y: _mpf, kappa: _mpf, d: _mpf) -> _mpf:
    """Evaluate the analytic side of the critical kernel's small-y cut."""
    inner = (1 - mp.fdiv(1, kappa)) * mp.atan(y) + mp.fdiv(y, kappa)
    cut = 1 - mp.exp(-1 / (mp.fdiv(1, y) + mp.fdiv(mp.fmul(y, y), mp.fmul(mp.fmul(3, d), d))))
    return 2 / (mp.pi * y) * (inner - cut)


def seam(
    label: str, left: Callable[[_mpf], _mpf], right: Callable[[_mpf], _mpf], x: _mpf, sigma: _mpf
) -> str:
    """Format the value step and analytic one-sided slopes at the same seam coordinate."""
    step = right(x) - left(x)
    dl, dr = mp.diff(left, x), mp.diff(right, x)
    kind = "corner" if abs(step) <= mp.fdiv(sigma, 100) else "jump"
    values = (step, dl, dr, sigma)
    return "| " + label + " | " + " | ".join(str(mp.nstr(v, 18)) for v in values) + f" | {kind} |"


def pressure_slope(t: _mpf) -> _mpf:
    """Differentiate the saturation equation at 50 digits."""
    return mp.diff(lambda x: F.saturation_pressure(x, route="O"), t)


def property_at(t: _mpf, *, region: int, p: _mpf, field: str) -> _mpf:
    """Extract a state component, coefficient, or conductivity at fixed pressure."""
    s = state(region, p, t)
    if field == "lambda":
        if region == 5:
            return F.thermal_conductivity_background(s["rho"], t, route="O")
        row = sum(s["rho"] / 322 > M(b) for b in C.BOUNDS)
        return conductivity(s, t, row)
    if field in ("alpha", "kappa", "mu"):
        alpha = mp.diff(lambda x: 1 / state(region, p, x)["rho"], t) * s["rho"]
        kappa = -mp.diff(lambda x: 1 / state(region, x, t)["rho"], p) * s["rho"]
        return {"alpha": alpha, "kappa": kappa, "mu": 1000 / s["rho"] * (t * alpha - 1) / s["cp"]}[
            field
        ]
    return s[field]


def phase_seams() -> list[str]:
    """Calculate all state fields and coefficient joins at representative slices."""
    rows = []
    cases = (
        ("S3 saturation", M(1), F.saturation_temperature(M(1), route="O"), 1, 2),
        ("S4 high T", M(1), M("1073.15"), 2, 5),
    )
    for label, p, t, r1, r2 in cases:
        fields = ("p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w", "lambda")
        if r1 == 1:
            fields += ("alpha", "kappa", "mu")
        for field in fields:
            left = partial(property_at, region=r1, p=p, field=field)
            right = partial(property_at, region=r2, p=p, field=field)
            sigma = (
                M("0.005") if field == "lambda" else max(abs(left(t)), abs(right(t)), M(1)) / 100
            )
            rows.append(seam(f"{label}; {field}; p=1 MPa; d/dt", left, right, t, sigma))
    return rows


def critical_at_rho(rho: _mpf, *, row: int) -> _mpf:
    """Evaluate a forced density row at the declared 650 K slice."""
    return critical(rho, M(650), row)


def quality_seams() -> list[str]:
    """Calculate endpoint slopes of quality as a function of enthalpy or entropy."""
    rows = []
    t = F.saturation_temperature(M(1), route="O")
    a, b = state(1, M(1), t), state(2, M(1), t)
    for field in ("h", "s"):
        slope = 1 / (b[field] - a[field])
        for label, left, right in (("lower", M(0), slope), ("upper", slope, M(0))):
            rows.append(
                f"| S6 quality from {field}, {label}, p=1 | 0 | "
                f"{mp.nstr(left, 18)} | {mp.nstr(right, 18)} | 0.01 | corner |"
            )
    return rows


def boundary_conductivity(p: _mpf, *, region: int, t: _mpf) -> _mpf:
    """Evaluate conductivity on either side of B23 at constant temperature."""
    return property_at(t, region=region, p=p, field="lambda")


def additional_seams() -> list[str]:
    """Calculate region-3 joins and the tiny wet inverse algorithm switch."""
    rows = []
    p = F.b23_pressure(M(700), route="O")
    left = partial(boundary_conductivity, region=2, t=M(700))
    right = partial(boundary_conductivity, region=3, t=M(700))
    rows.append(seam("S5 lambda; t=700; p=B23(t); d/dp", left, right, p, M("0.005")))
    inverse = partial(F.saturation_temperature, route="O")
    rows.append(seam("S7 Ts(p); p=0.000611213; d/dp", inverse, inverse, M("0.000611213"), M("0.1")))
    return rows


def calculations() -> list[str]:
    """Calculate scalar, state and conductivity seams at declared slices."""
    rows = [seam("S1 slope; t=595 K", pressure_slope, pressure_slope, M(595), M("0.001"))]
    rows.append("| S2 surface at Tc (one-sided limit) | 0 | 0 | 0 | 0.001 | corner |")
    rows.extend(phase_seams())
    for i, bound in enumerate(C.BOUNDS):
        rho = M(bound) * 322
        left, right = partial(critical_at_rho, row=i), partial(critical_at_rho, row=i + 1)
        rows.append(
            seam(f"C{i + 1} rho={mp.nstr(rho, 15)}; t=650; d/drho", left, right, rho, M("0.005"))
        )
    rows.append(
        seam(
            "C7 Z(y) at 1.2e-7; kappa=2,d=1; d/dy",
            lambda _: M(0),
            lambda y: kernel(y, M(2), M(1)),
            M("1.2e-7"),
            M("0.001"),
        )
    )
    rows.extend(quality_seams())
    rows.extend(additional_seams())
    return rows


def main() -> None:
    """Write the reviewable table and its independently computed seam values."""
    intro = (ROOT / "tools/oracle/uncertainty_scope_intro.md").read_text()
    text = intro + (
        "\n| Public Rust function | Decision | Input limits | Seams |\n|---|---|---|---|\n"
    )
    text += "\n".join(inventory())
    text += "\n\n## C functions\n\n"
    text += "Both precisions use the same limits and seams as the corresponding Rust row.\n"
    text += "\n| Public C function | Decision | Limits and seams |\n|---|---|---|\n"
    text += "\n".join(c_inventory())
    text += (
        "\n\n## Perl status\n\n"
        "The Perl module `Math::RiceMath::Steam` accepts a record "
        "`{ value => ..., std_dev => ... }` "
        "for any argument of an in-scope function, under the same name. The record call runs the "
        "`_propagate` function of the C library and returns `value`, `std_dev` and `gradient`. "
        "`near_limit` calls `carp`; an `unavailable` output is `undef` with its reason in "
        "`unavailable`. The batch and Fourier transform helpers do not exist in Perl, so none "
        "has a `_u` form. See `docs/perl.md`.\n"
        "\n## MATLAB status\n\n"
        "The MEX gateway of `ricemath.steam` accepts a scalar struct with the fields `value` and "
        "`std_dev` for any argument of an in-scope function, under the same name, mixed with plain "
        "numbers. The gateway looks for a struct only after the plain path finds that an argument "
        "is not a number. The struct call runs the `_propagate` function of the C library and "
        "returns `value`, `std_dev` and `gradient`. `near_limit` calls `warning` with the "
        "identifier `ricemath:steam:near_limit`; an `unavailable` output is left out and its "
        "reason is in the field `unavailable`. An array of structs is an error. An RiceMath "
        "`Uncertain` value is a handle in a plain `double` and cannot be recognized. The batch and "
        "Fourier transform helpers do not exist in MATLAB, so none has a `_u` form. See "
        "`docs/matlab.md`.\n"
    )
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
    with mp.workdps(50):
        main()
