"""Reference derivatives of the uncertain functions, at 50 digits (mpmath).

The derivatives come from the formulas of `formulas.py` (the IAPWS equations of `spec/`), by
numerical differentiation (`mpmath.diff`) at 50 digits. The script does not read the Rust
derivatives. For an inverse function the implicit derivative of the solved equation is formed
from partial derivatives of the plain formula; a function of the saturation line is
differentiated as a composition with the saturation pressure.

Output: tests/data/uncertain_reference.tsv, replayed by tests/uncertain.rs. Columns:
function, inputs (comma list), output index, value, then the gradient with respect to each input.
"""

from __future__ import annotations

import importlib
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
F = importlib.import_module("formulas")
mp, mpf = F.mp, F.mpf

mp.dps = 50
STATE = ("rho", "v", "u", "h", "s", "cp", "cv", "w")
ROUTE = "O"


def partial(f, point, index):
    """The partial derivative of f at point with respect to argument `index`."""
    orders = tuple(1 if i == index else 0 for i in range(len(point)))
    return mp.diff(f, point, orders)


def row(name, inputs, outputs):
    """One line per output: `outputs` is a list of (value, gradient)."""
    lines = []
    for k, (val, grad) in enumerate(outputs):
        cells = [name, ",".join(repr(float(x)) for x in inputs), str(k), repr(float(val))]
        cells += [repr(float(g) if abs(g) > mpf(10) ** -40 else 0.0) for g in grad]
        lines.append("\t".join(cells))
    return lines


def region_fn(region, field):
    return lambda p, t: region(p, t, route=ROUTE)[field]


def state_rows(name, region, points):
    """state_pt: outputs `[p, t, rho, v, u, h, s, cp, cv, w]`."""
    lines = []
    for p0, t0 in points:
        p, t = mpf(p0), mpf(t0)
        outs = [(p, [mpf(1), mpf(0)]), (t, [mpf(0), mpf(1)])]
        for f in STATE:
            fn = region_fn(region, f)
            outs.append((fn(p, t), [partial(fn, (p, t), 0), partial(fn, (p, t), 1)]))
        lines += row(name, (p0, t0), outs)
    return lines


def inverse_rows(name, region, field, points):
    """state_ph / state_ps / region5_ph / region5_ps: T from `field(p, T) = x`."""
    lines = []
    for p0, t0 in points:
        p0, t0 = mpf(p0), mpf(t0)
        fx = region_fn(region, field)
        x0 = mpf(float(fx(p0, t0)))
        t = mp.findroot(lambda tt: fx(p0, tt) - x0, t0, tol=mpf(10) ** -45)
        fp, ft = partial(fx, (p0, t), 0), partial(fx, (p0, t), 1)
        tp, tx = -fp / ft, 1 / ft
        outs = [(p0, [mpf(1), mpf(0)]), (t, [tp, tx])]
        for f in STATE:
            fn = region_fn(region, f)
            gp, gt = partial(fn, (p0, t), 0), partial(fn, (p0, t), 1)
            outs.append((fn(p0, t), [gp + gt * tp, gt * tx]))
        lines += row(name, (float(p0), float(x0)), outs)
    return lines


def saturated_rows(name, region, temps):
    lines = []
    for t0 in temps:
        t = mpf(t0)

        def pressure(tt):
            return F.saturation_pressure(tt, route=ROUTE)

        def along(f):
            return lambda tt: region(pressure(tt), tt, route=ROUTE)[f]

        outs = [(pressure(t), [partial(pressure, (t,), 0)]), (t, [mpf(1)])]
        for f in STATE:
            fn = along(f)
            outs.append((fn(t), [partial(fn, (t,), 0)]))
        lines += row(name, (t0,), outs)
    return lines


def coefficient_rows(points):
    """thermal_coefficients_pt: alpha, kappa and the Joule-Thomson coefficient (K/MPa)."""
    lines = []
    for p0, t0 in points:
        p, t = mpf(p0), mpf(t0)
        region = F.region1 if (t <= 623.15 and p >= F.saturation_pressure(t, route=ROUTE)) else F.region2
        v = region_fn(region, "v")
        h = region_fn(region, "h")
        cp = region_fn(region, "cp")

        def alpha(a, b):
            return partial(v, (a, b), 1) / v(a, b)

        def kappa(a, b):
            return -partial(v, (a, b), 0) / v(a, b)

        def mu(a, b):
            return -partial(h, (a, b), 0) / cp(a, b)

        outs = []
        for fn in (alpha, kappa, mu):
            outs.append((fn(p, t), [partial(fn, (p, t), 0), partial(fn, (p, t), 1)]))
        lines += row("thermal_coefficients_pt", (p0, t0), outs)
    return lines


def wet_rows(points):
    lines = []
    for p0, x0 in points:
        p, x = mpf(p0), mpf(x0)
        outs = []
        for f in ("v", "u", "h", "s"):

            def mix(pp, xx, f=f):
                ts = F.saturation_temperature(pp, route=ROUTE)
                lo = F.region1(pp, ts, route=ROUTE)[f]
                hi = F.region2(pp, ts, route=ROUTE)[f]
                return lo + xx * (hi - lo)

            outs.append((mix(p, x), [partial(mix, (p, x), 0), partial(mix, (p, x), 1)]))
        lines += row("wet_properties_px", (p0, x0), outs)
    return lines


def quality_rows(name, field, points):
    lines = []
    for p0, y0 in points:
        p, y = mpf(p0), mpf(y0)

        def lo(pp):
            return F.region1(pp, F.saturation_temperature(pp, route=ROUTE), route=ROUTE)[field]

        def hi(pp):
            return F.region2(pp, F.saturation_temperature(pp, route=ROUTE), route=ROUTE)[field]

        def q(pp, yy):
            return (yy - lo(pp)) / (hi(pp) - lo(pp))

        lines += row(name, (p0, y0), [(q(p, y), [partial(q, (p, y), 0), partial(q, (p, y), 1)])])
    return lines


def one_rows(name, fn, points, arity):
    lines = []
    for pt in points:
        args = tuple(mpf(a) for a in pt)
        grads = [partial(lambda *a: fn(*a), args, i) for i in range(arity)]
        lines += row(name, pt, [(fn(*args), grads)])
    return lines


def main() -> None:
    out = [
        "# generator: tools/oracle/uncertain_reference.py; mpmath, 50 digits; numerical derivatives of the formulas of formulas.py",
        "# function<TAB>inputs<TAB>output index<TAB>value<TAB>gradient (one column per input); relative tolerance 1e-9",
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
    out += one_rows(
        "surface_tension", lambda t: F.surface_tension(t, route=ROUTE), [(373.15,), (500.0,)], 1
    )
    out += one_rows(
        "viscosity", lambda r, t: F.viscosity(r, t, route=ROUTE), [(998.0, 300.0), (5.0, 500.0)], 2
    )
    path = Path(__file__).resolve().parents[2] / "tests/data/uncertain_reference.tsv"
    path.write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"wrote {len(out) - 2} rows to {path}")


if __name__ == "__main__":
    main()
