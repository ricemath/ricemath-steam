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
import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
F = importlib.import_module("formulas")
mp, mpf = F.mp, F.mpf
setattr(mp, "dps", 50)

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
        cells = [name, ",".join(repr(float(x)) for x in inputs), str(k), repr(float(val))]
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
        t = mp.findroot(lambda tt, p=p, x0=x0: fx(p, tt) - x0, t_start, tol=mpf(10) ** -45)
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
            (f(p, t), [partial(f, (p, t), 0), partial(f, (p, t), 1)]) for f in (alpha, kappa, mu)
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
    path = Path(__file__).resolve().parents[2] / "tests/data/uncertain_reference.tsv"
    path.write_text("\n".join(out) + "\n", encoding="utf-8")
    sys.stdout.write(f"wrote {len(out) - 2} rows\n")


if __name__ == "__main__":
    main()
