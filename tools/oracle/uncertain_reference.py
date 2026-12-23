"""Reference derivatives of the uncertain functions, at 50 digits (mpmath).

The derivatives come from the formulas of `formulas.py` (the IAPWS equations of `spec/`), by
numerical differentiation (`mpmath.diff`) at 50 digits. The script does not read the Rust
derivatives. For an inverse function the implicit derivative of the solved equation is formed
from partial derivatives of the plain formula; a function of the saturation line is
differentiated as a composition with the saturation pressure.

Output: tests/data/uncertain_reference.tsv, replayed by tests/uncertain_reference.rs. Columns:
function, inputs (comma list), output index, value, then the gradient with respect to each input.
"""

from __future__ import annotations

import importlib
import re
import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
F = importlib.import_module("formulas")
mp, mpf = F.mp, F.mpf
mp.dps = 50

Num = Any  # an mpmath number
Fn = Callable[..., Num]
STATE = ("rho", "v", "u", "h", "s", "cp", "cv", "w")
ROUTE = "O"
TINY = mpf(10) ** -40


def partial(f: Fn, point: tuple, index: int) -> Num:
    """Return the partial derivative of f at point with respect to argument `index`."""
    orders = tuple(1 if i == index else 0 for i in range(len(point)))
    return mp.diff(f, point, orders)


def row(name: str, inputs: tuple, outputs: list) -> list[str]:
    """Return one line per output: `outputs` is a list of (value, gradient)."""
    lines = []
    for k, (val, grad) in enumerate(outputs):
        cells = [
            name,
            ",".join(repr(float(x)) for x in inputs),
            str(k),
            repr(float(val)),
        ]
        cells += [repr(float(g) if abs(g) > TINY else 0.0) for g in grad]
        lines.append("\t".join(cells))
    return lines


def region_fn(region: Fn, field: str) -> Fn:
    """Return one field of a region function as a function of (p, t)."""

    def fn(p: Num, t: Num) -> Num:
        return region(p, t, route=ROUTE)[field]

    return fn


def state_rows(name: str, region: Fn, points: list) -> list[str]:
    """Return the rows of state_pt: outputs `[p, t, rho, v, u, h, s, cp, cv, w]`."""
    lines = []
    for p0, t0 in points:
        p, t = mpf(p0), mpf(t0)
        outs = [(p, [mpf(1), mpf(0)]), (t, [mpf(0), mpf(1)])]
        for f in STATE:
            fn = region_fn(region, f)
            outs.append((fn(p, t), [partial(fn, (p, t), 0), partial(fn, (p, t), 1)]))
        lines += row(name, (p0, t0), outs)
    return lines


def inverse_rows(name: str, region: Fn, field: str, points: list) -> list[str]:
    """Return the rows of an inverse function: T from `field(p, T) = x`."""
    lines = []
    fx = region_fn(region, field)
    for p0, t0 in points:
        p, t_start = mpf(p0), mpf(t0)
        x0 = mpf(float(fx(p, t_start)))
        t = mp.findroot(
            lambda tt, p=p, x0=x0: fx(p, tt) - x0, t_start, tol=mpf(10) ** -45
        )
        fp, ft = partial(fx, (p, t), 0), partial(fx, (p, t), 1)
        tp, tx = -fp / ft, 1 / ft
        outs = [(p, [mpf(1), mpf(0)]), (t, [tp, tx])]
        for f in STATE:
            fn = region_fn(region, f)
            gp, gt = partial(fn, (p, t), 0), partial(fn, (p, t), 1)
            outs.append((fn(p, t), [gp + gt * tp, gt * tx]))
        lines += row(name, (float(p), float(x0)), outs)
    return lines


def pressure_of(t: Num) -> Num:
    """Return the saturation pressure."""
    return F.saturation_pressure(t, route=ROUTE)


def saturated_rows(name: str, region: Fn, temps: list) -> list[str]:
    """Return the rows of a saturated phase: a composition with the saturation pressure."""
    lines = []
    for t0 in temps:
        t = mpf(t0)
        outs = [(pressure_of(t), [partial(pressure_of, (t,), 0)]), (t, [mpf(1)])]
        for f in STATE:

            def along(tt: Num, f: str = f) -> Num:
                return region(pressure_of(tt), tt, route=ROUTE)[f]

            outs.append((along(t), [partial(along, (t,), 0)]))
        lines += row(name, (t0,), outs)
    return lines


def coefficient_rows(points: list) -> list[str]:
    """Return the rows of thermal_coefficients_pt: alpha, kappa and mu (K/MPa)."""
    lines = []
    for p0, t0 in points:
        p, t = mpf(p0), mpf(t0)
        liquid = t <= mpf("623.15") and p >= pressure_of(t)
        region = F.region1 if liquid else F.region2
        v, h, cp = (region_fn(region, f) for f in ("v", "h", "cp"))

        def alpha(a: Num, b: Num, v: Fn = v) -> Num:
            return partial(v, (a, b), 1) / v(a, b)

        def kappa(a: Num, b: Num, v: Fn = v) -> Num:
            return -partial(v, (a, b), 0) / v(a, b)

        def mu(a: Num, b: Num, h: Fn = h, cp: Fn = cp) -> Num:
            return -partial(h, (a, b), 0) / cp(a, b)

        outs = [
            (f(p, t), [partial(f, (p, t), 0), partial(f, (p, t), 1)])
            for f in (alpha, kappa, mu)
        ]
        lines += row("thermal_coefficients_pt", (p0, t0), outs)
    return lines


def phase(region: Fn, field: str, p: Num) -> Num:
    """Return a field of the saturated phase at pressure p."""
    return region(p, F.saturation_temperature(p, route=ROUTE), route=ROUTE)[field]


def wet_rows(points: list) -> list[str]:
    """Return the rows of wet_properties_px: `[v, u, h, s]`."""
    lines = []
    for p0, x0 in points:
        p, x = mpf(p0), mpf(x0)
        outs = []
        for f in ("v", "u", "h", "s"):

            def mix(pp: Num, xx: Num, f: str = f) -> Num:
                lo, hi = phase(F.region1, f, pp), phase(F.region2, f, pp)
                return lo + xx * (hi - lo)

            outs.append((mix(p, x), [partial(mix, (p, x), 0), partial(mix, (p, x), 1)]))
        lines += row("wet_properties_px", (p0, x0), outs)
    return lines


def quality_rows(name: str, field: str, points: list) -> list[str]:
    """Return the rows of quality_ph or quality_ps."""
    lines = []

    def q(pp: Num, yy: Num) -> Num:
        lo, hi = phase(F.region1, field, pp), phase(F.region2, field, pp)
        return (yy - lo) / (hi - lo)

    for p0, y0 in points:
        p, y = mpf(p0), mpf(y0)
        grad = [partial(q, (p, y), 0), partial(q, (p, y), 1)]
        lines += row(name, (p0, y0), [(q(p, y), grad)])
    return lines


def plain_rows(name: str, fn: Fn, points: list) -> list[str]:
    """Return the rows of a function with one output of the inputs of each point."""
    lines = []
    for pt in points:
        args = tuple(mpf(a) for a in pt)
        grads = [partial(fn, args, i) for i in range(len(args))]
        lines += row(name, pt, [(fn(*args), grads)])
    return lines


def surface(t: Num) -> Num:
    """Return the surface tension."""
    return F.surface_tension(t, route=ROUTE)


def viscosity(rho: Num, t: Num) -> Num:
    """Return the viscosity."""
    return F.viscosity(rho, t, route=ROUTE)


def rust_numbers(source: str, name: str) -> list[str]:
    """Return the float literals of the constant `name` in a Rust source (coefficients only)."""
    text = (Path(__file__).resolve().parents[2] / "src" / source).read_text(
        encoding="utf-8"
    )
    start = text.index(f"const {name}:")
    body = text[text.index("=", start) : text.index(";", text.index("=", start))]
    return [
        x.replace("_", "") for x in re.findall(r"-?\d[\d_]*\.?[\d_]*(?:e-?\d+)?", body)
    ]


def metastable_fn(field: str) -> Fn:
    """Return one field of the metastable steam as a function of (p, t)."""
    oracle = importlib.import_module("gen_region2_metastable").ORACLE

    def fn(p: Num, t: Num) -> Num:
        return oracle(p, t, route="O")[field]

    return fn


def metastable_rows(points: list) -> list[str]:
    """Return the rows of region2_metastable: `[p, t, rho, v, u, h, s, cp, cv, w]`."""
    lines = []
    for p0, t0 in points:
        p, t = mpf(p0), mpf(t0)
        outs = [(p, [mpf(1), mpf(0)]), (t, [mpf(0), mpf(1)])]
        for f in STATE:
            fn = metastable_fn(f)
            outs.append((fn(p, t), [partial(fn, (p, t), 0), partial(fn, (p, t), 1)]))
        lines += row("region2_metastable", (p0, t0), outs)
    return lines


def slope_of(t: Num) -> Num:
    """Return the saturation pressure slope."""
    return mp.diff(pressure_of, t)


def temperature_of(p: Num) -> Num:
    """Return the saturation temperature."""
    return F.saturation_temperature(p, route=ROUTE)


def vaporization(t: Num) -> Num:
    """Return the vaporization enthalpy: the enthalpy of the vapor minus the liquid at ps(t)."""
    p = pressure_of(t)
    return F.region2(p, t, route=ROUTE)["h"] - F.region1(p, t, route=ROUTE)["h"]


def temperature_slope(p: Num) -> Num:
    """Return dT/dp of the saturation line as 1 / (dps/dT) at T(p)."""
    return 1 / slope_of(temperature_of(p))


def dielectric(t: Num, rho: Num) -> Num:
    """Return the dielectric constant (IAPWS release on the static dielectric constant)."""
    rows = rust_numbers("dielectric.rs", "TABLE")
    table = [
        (mpf(rows[3 * k]), mpf(rows[3 * k + 1]), mpf(rows[3 * k + 2]))
        for k in range(11)
    ]
    n12 = mpf(rust_numbers("dielectric.rs", "N12")[0])
    molar_mass, tc = mpf("0.018015268"), mpf("647.096")
    n_a, k_b = mpf("6.0221367e23"), mpf("1.380658e-23")
    alpha, mu = mpf("1.636e-40"), mpf("6.138e-30")
    eps0 = 1 / (4 * mp.pi * mpf("1e-7") * mpf(299792458) ** 2)
    molar = rho / molar_mass
    delta, tau = molar / (mpf(322) / molar_mass), tc / t
    g = 1 + sum(n * delta**i * tau**j for n, i, j in table)
    g += n12 * delta * (t / 228 - 1) ** mpf("-1.2")
    a = n_a * mu**2 * molar * g / (eps0 * k_b * t)
    b = n_a * alpha * molar / (3 * eps0)
    root = mp.sqrt(9 + 2 * a + 18 * b + a**2 + 10 * a * b + 9 * b**2)
    return (1 + a + 5 * b + root) / (4 - 4 * b)


def refractive(t: Num, rho: Num, wavelength: Num) -> Num:
    """Return the refractive index (IAPWS release on the refractive index of water)."""
    a = [mpf(x) for x in rust_numbers("refractive.rs", "A")]
    l_uv, l_ir = mpf("0.2292020"), mpf("5.432937")
    rb, tb, lb = rho / 1000, t / mpf("273.15"), wavelength / mpf("0.589")
    s = (
        a[0]
        + a[1] * rb
        + a[2] * tb
        + a[3] * lb**2 * tb
        + a[4] / lb**2
        + a[5] / (lb**2 - l_uv**2)
        + a[6] / (lb**2 - l_ir**2)
        + a[7] * rb**2
    )
    x = rb * s
    return mp.sqrt((1 + 2 * x) / (1 - x))


def region3_fn(field: str) -> Fn:
    """Return one field of region 3 as a function of (rho, t)."""

    def fn(rho: Num, t: Num) -> Num:
        return F.region3(rho, t, route=ROUTE)[field]

    return fn


def region3_rows(points: list) -> list[str]:
    """Return the rows of region3: outputs `[p, t, rho, v, u, h, s, cp, cv, w]` of (rho, t)."""
    lines = []
    for r0, t0 in points:
        rho, t = mpf(r0), mpf(t0)
        pf = region3_fn("p")
        outs = [(pf(rho, t), [partial(pf, (rho, t), 0), partial(pf, (rho, t), 1)])]
        outs.append((t, [mpf(0), mpf(1)]))
        outs.append((rho, [mpf(1), mpf(0)]))
        for f in STATE[1:]:
            fn = region3_fn(f)
            outs.append(
                (fn(rho, t), [partial(fn, (rho, t), 0), partial(fn, (rho, t), 1)])
            )
        lines += row("region3", (r0, t0), outs)
    return lines


def root_density(p: Num, t: Num, lo: Num, hi: Num) -> Num:
    """Return the density at which the region 3 pressure is p, between lo and hi."""
    return mp.findroot(
        lambda r: F.region3(r, t, route=ROUTE)["p"] - p,
        (lo, hi),
        solver="anderson",
        tol=TINY,
    )


def region3_pt_rows(points: list) -> list[str]:
    """Return the rows of region3_pt: the density is the root of p(rho, t) = p."""
    lines = []
    for p0, t0 in points:
        p, t = mpf(p0), mpf(t0)

        def state(pp: Num, tt: Num, f: str) -> Num:
            rho = root_density(pp, tt, mpf(100), mpf(900))
            return rho if f == "rho" else F.region3(rho, tt, route=ROUTE)[f]

        outs = [(p, [mpf(1), mpf(0)]), (t, [mpf(0), mpf(1)])]
        for f in STATE:

            def fn(pp: Num, tt: Num, f: str = f) -> Num:
                return state(pp, tt, f)

            outs.append((fn(p, t), [partial(fn, (p, t), 0), partial(fn, (p, t), 1)]))
        lines += row("region3_pt", (p0, t0), outs)
    return lines


def sat_density(t: Num, *, liquid: bool) -> Num:
    """Return the density of the saturated phase in region 3 at t."""
    ps = pressure_of(t)

    def g(r: Num) -> Num:
        return F.region3(r, t, route=ROUTE)["p"] - ps

    if liquid:
        hi = mpf(765)
        while g(hi - 2) >= 0:
            hi -= 2
        lo = hi - 2
    else:
        lo = mpf(40)
        while g(lo + 1) < 0:
            lo += 1
        hi = lo + 1
    return mp.findroot(g, (lo, hi), solver="anderson", tol=TINY)


def saturated_region3_rows(name: str, temps: list, *, liquid: bool) -> list[str]:
    """Return the rows of a saturated phase of region 3, a function of t alone."""
    lines = []
    for t0 in temps:
        t = mpf(t0)
        outs = [(pressure_of(t), [partial(pressure_of, (t,), 0)]), (t, [mpf(1)])]
        for f in STATE:

            def along(tt: Num, f: str = f) -> Num:
                rho = sat_density(tt, liquid=liquid)
                return rho if f == "rho" else F.region3(rho, tt, route=ROUTE)[f]

            outs.append((along(t), [partial(along, (t,), 0)]))
        lines += row(name, (t0,), outs)
    return lines


def background(rho: Num, t: Num) -> Num:
    """Return the background thermal conductivity."""
    return F.thermal_conductivity_background(rho, t, route=ROUTE)


def main() -> None:
    """Write tests/data/uncertain_reference.tsv."""
    out = [
        (
            "# generator: tools/oracle/uncertain_reference.py; mpmath, 50 digits; numerical "
            "derivatives of the formulas of formulas.py"
        ),
        (
            "# function, inputs, output index, value, gradient (one column per input); "
            "relative tolerance 1e-9"
        ),
    ]
    out += state_rows("state_pt", F.region1, [(10.0, 500.0), (30.0, 300.0)])
    out += state_rows("state_pt", F.region2, [(1.0, 500.0), (0.1, 800.0)])
    out += state_rows("state_pt", F.region5, [(3.0, 1200.0), (0.5, 1500.0)])
    out += coefficient_rows([(10.0, 500.0), (1.0, 500.0)])
    out += saturated_rows("saturated_liquid", F.region1, [400.0, 500.0])
    out += saturated_rows("saturated_vapor", F.region2, [400.0, 500.0])
    out += inverse_rows("state_ph", F.region1, "h", [(10.0, 500.0)])
    out += inverse_rows("state_ph", F.region2, "h", [(1.0, 600.0)])
    out += inverse_rows("state_ps", F.region1, "s", [(10.0, 500.0)])
    out += inverse_rows("state_ps", F.region2, "s", [(1.0, 600.0)])
    out += inverse_rows("region5_ph", F.region5, "h", [(0.5, 1500.0)])
    out += inverse_rows("region5_ps", F.region5, "s", [(30.0, 2000.0)])
    out += quality_rows("quality_ph", "h", [(1.0, 1500.0), (5.0, 2000.0)])
    out += quality_rows("quality_ps", "s", [(1.0, 4.0), (5.0, 3.5)])
    out += wet_rows([(1.0, 0.5), (5.0, 0.2)])
    out += plain_rows("surface_tension", surface, [(373.15,), (500.0,)])
    out += plain_rows("viscosity", viscosity, [(998.0, 300.0), (5.0, 500.0)])
    out += state_rows("region1", F.region1, [(3.0, 300.0), (50.0, 600.0)])
    out += state_rows("region2", F.region2, [(1.0, 500.0), (0.1, 900.0)])
    out += metastable_rows([(1.0, 450.0), (0.1, 360.0)])
    out += plain_rows("saturation_pressure", pressure_of, [(373.15,), (550.0,)])
    out += plain_rows("saturation_pressure_slope", slope_of, [(373.15,), (600.0,)])
    out += plain_rows("saturation_temperature", temperature_of, [(0.1,), (10.0,)])
    out += plain_rows(
        "saturation_temperature_slope", temperature_slope, [(0.1,), (10.0,)]
    )
    out += plain_rows("vaporization_enthalpy", vaporization, [(373.15,), (550.0,)])
    out += plain_rows(
        "dielectric_constant", dielectric, [(298.15, 997.0), (500.0, 100.0)]
    )
    out += plain_rows(
        "refractive_index", refractive, [(298.15, 997.0, 0.589), (400.0, 900.0, 0.8)]
    )
    out += region3_rows([(500.0, 650.0), (200.0, 700.0)])
    out += region3_pt_rows([(40.0, 700.0), (95.0, 800.0)])
    out += saturated_region3_rows(
        "saturated_liquid_region3", [630.0, 640.0], liquid=True
    )
    out += saturated_region3_rows(
        "saturated_vapor_region3", [630.0, 640.0], liquid=False
    )
    out += state_rows("region5", F.region5, [(3.0, 1200.0), (0.5, 1500.0)])
    out += plain_rows(
        "conductivity_background", background, [(998.0, 300.0), (5.0, 500.0)]
    )
    path = Path(__file__).resolve().parents[2] / "tests/data/uncertain_reference.tsv"
    path.write_text("\n".join(out) + "\n", encoding="utf-8")
    sys.stdout.write(f"wrote {len(out) - 2} rows\n")


if __name__ == "__main__":
    main()
