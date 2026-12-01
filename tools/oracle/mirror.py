"""A float64 and float32 mirror (numpy scalars) of the methods of the crate.

Each function here follows the order of operations that the module docs of the crate state, so
that its error against the oracle sets the tolerance factor `k` of the fixture rows. It is not
code under test, and the crate does not use it. The arguments are numpy scalars of one type.
"""

from collections.abc import Callable

import formulas as fm
import numpy as np

Num = np.floating
Table = tuple


def c(text: str, like: Num) -> Num:
    """Return the decimal text rounded to f64 and then to the type of `like`."""
    return type(like)(float(text))


def powi(x: Num, n: int) -> Num:
    """X to the integer power n by binary exponentiation; 1 / x^|n| for n < 0."""
    one = type(x)(1)
    base, e, acc = x, abs(n), one
    with np.errstate(over="ignore", under="ignore"):
        while e > 0:
            if e & 1:
                acc = acc * base
            base = base * base
            e >>= 1
    return one / acc if n < 0 else acc


def group_sums(group: Table, y: Num) -> tuple[Num, Num, Num]:
    """Return sum n y^J, sum n J y^(J-1) and sum n J (J-1) y^(J-2) over one group."""
    z = type(y)(0)
    s0, s1, s2 = z, z, z
    with np.errstate(over="ignore", under="ignore"):
        for _, j, n in group:
            nn = c(n, y)
            s0 = s0 + nn * powi(y, j)
            if j != 0:
                s1 = s1 + nn * type(y)(j) * powi(y, j - 1)
                if j != 1:
                    s2 = s2 + nn * type(y)(j * (j - 1)) * powi(y, j - 2)
    return s0, s1, s2


def series(table: Table, x: Num, y: Num) -> tuple[Num, ...]:
    """Return (f, f_x, f_xx, f_y, f_yy, f_xy) of sum n x^I y^J: Horner in x over I."""
    z = type(x)(0)
    a0, a1, a2, b0, b1, c0 = z, z, z, z, z, z
    groups: dict[int, list] = {}
    for row in table:
        groups.setdefault(row[0], []).append(row)
    prev = None
    with np.errstate(over="ignore", under="ignore"):
        for i in sorted(groups, reverse=True):
            s0, s1, s2 = group_sums(tuple(groups[i]), y)
            if prev is not None:
                k = powi(x, prev - i)
                a0, a1, a2, b0, b1, c0 = a0 * k, a1 * k, a2 * k, b0 * k, b1 * k, c0 * k
            fi = type(x)(i)
            a0, b0, c0 = a0 + s0, b0 + s1, c0 + s2
            a1, b1 = a1 + fi * s0, b1 + fi * s1
            a2 = a2 + type(x)(i * (i - 1)) * s0
            prev = i
        lo = min(groups)
        p0, p1, p2 = powi(x, lo), powi(x, lo - 1), powi(x, lo - 2)
        return (a0 * p0, a1 * p1, a2 * p2, b0 * p0, c0 * p0, b1 * p1)


def from_gibbs(p: Num, t: Num, pi: Num, tau: Num, g: tuple) -> dict[str, Num]:
    """Return the state from (g, g_p, g_pp, g_t, g_tt, g_pt), in the order of src/state.rs."""
    g0, gp, gpp, gt, gtt, gpt = g
    r = c(fm.R, p)
    thousand = type(p)(1000)
    with np.errstate(all="ignore"):
        rt = r * t
        v = rt * (pi * gp) / (p * thousand)
        tt = tau * tau
        a = gp - tau * gpt
        return {
            "v": v,
            "rho": type(p)(1) / v,
            "u": rt * (tau * gt - pi * gp),
            "h": rt * (tau * gt),
            "s": r * (tau * gt - g0),
            "cp": -(r * (tt * gtt)),
            "cv": r * (a * a / gpp - tt * gtt),
            "w": np.sqrt(thousand * rt * (gp * gp) / (a * a / (tt * gtt) - gpp)),
        }


def region1(p: Num, t: Num) -> dict[str, Num]:
    """Mirror of src/region1.rs."""
    pi = p / c("16.53", p)
    tau = c("1386", p) / t
    f = series(fm.R1, c("7.1", p) - pi, tau - c("1.222", p))
    return from_gibbs(p, t, pi, tau, (f[0], -f[1], f[2], f[3], f[4], -f[5]))


def ideal_sums(table: Table, tau: Num) -> tuple[Num, Num, Num]:
    """Return the sums n tau^J, n J tau^(J-1), n J (J-1) tau^(J-2) in table order."""
    return group_sums(tuple((0, j, n) for j, n in table), tau)


def gibbs_ideal_plus(
    p_star: str, t_star: str, ideal_table: Table, res: Table, shift: str | None
) -> Callable[[Num, Num], dict[str, Num]]:
    """Return the mirror of a region of an ideal part plus a residual (regions 2 and 5)."""

    def region(p: Num, t: Num) -> dict[str, Num]:
        one = type(p)(1)
        pi = p / c(p_star, p)
        tau = c(t_star, p) / t
        y = tau if shift is None else tau - c(shift, p)
        f = series(res, pi, y)
        i0, i1, i2 = ideal_sums(ideal_table, tau)
        g = (
            np.log(pi) + i0 + f[0],
            one / pi + f[1],
            f[2] - one / (pi * pi),
            i1 + f[3],
            i2 + f[4],
            f[5],
        )
        return from_gibbs(p, t, pi, tau, g)

    return region


region2 = gibbs_ideal_plus("1", "540", fm.R2_IDEAL, fm.R2_RES, "0.5")
region5 = gibbs_ideal_plus("1", "1000", fm.R5_IDEAL, fm.R5_RES, None)


def region3(rho: Num, t: Num) -> dict[str, Num]:
    """Mirror of the method in the doc of src/region3.rs."""
    one, two, thousand = type(rho)(1), type(rho)(2), type(rho)(1000)
    r = c(fm.R, rho)
    n1 = c(fm.R3_N1, rho)
    delta = rho / c(fm.RHOC, rho)
    tau = c(fm.TC, rho) / t
    f = series(fm.R3, delta, tau)
    f0 = n1 * np.log(delta) + f[0]
    fd = n1 / delta + f[1]
    fdd = f[2] - n1 / (delta * delta)
    ft, ftt, fdt = f[3], f[4], f[5]
    with np.errstate(all="ignore"):
        rt = r * t
        tt = tau * tau
        b = delta * fd - delta * tau * fdt
        cc = two * delta * fd + delta * delta * fdd
        return {
            "p": rho * rt * (delta * fd) / thousand,
            "v": one / rho,
            "u": rt * (tau * ft),
            "h": rt * (tau * ft + delta * fd),
            "s": r * (tau * ft - f0),
            "cp": r * (b * b / cc - tt * ftt),
            "cv": -(r * (tt * ftt)),
            "w": np.sqrt(thousand * rt * (cc - b * b / (tt * ftt))),
        }


def r4(x: Num) -> list[Num]:
    """Return the ten coefficients of region 4 in the type of x."""
    return [c(v, x) for v in fm.R4]


def saturation_pressure(t: Num) -> Num:
    """Mirror of src/region4.rs saturation_pressure."""
    n = r4(t)
    two, four = type(t)(2), type(t)(4)
    th = t + n[8] / (t - n[9])
    a = (th + n[0]) * th + n[1]
    b = (n[2] * th + n[3]) * th + n[4]
    cc = (n[5] * th + n[6]) * th + n[7]
    x = two * cc / (-b + np.sqrt(b * b - four * a * cc))
    x2 = x * x
    return x2 * x2


def saturation_temperature(p: Num) -> Num:
    """Mirror of src/region4.rs saturation_temperature (the stable root form)."""
    n = r4(p)
    two, four = type(p)(2), type(p)(4)
    beta = np.sqrt(np.sqrt(p))
    e = (beta + n[2]) * beta + n[5]
    f = (n[0] * beta + n[3]) * beta + n[6]
    g = (n[1] * beta + n[4]) * beta + n[7]
    d = two * g / (-f - np.sqrt(f * f - four * e * g))
    big = n[9] + d
    small = n[8] + n[9] * d
    return two * small / (big + np.sqrt(big * big - four * small))


def b23_pressure(t: Num) -> Num:
    """Mirror of the doc of src/b23.rs: Horner form."""
    n = [c(v, t) for v in fm.B23]
    return (n[2] * t + n[1]) * t + n[0]


def b23_temperature(p: Num) -> Num:
    """Mirror of the doc of src/b23.rs."""
    n = [c(v, p) for v in fm.B23]
    return n[3] + np.sqrt((p - n[4]) / n[2])


def surface_tension(t: Num) -> Num:
    """Mirror of the doc of src/surface.rs: tau = max((Tc - T) / Tc, 0)."""
    tc = c(fm.TC, t)
    tau = max((tc - t) / tc, type(t)(0))
    b, mu, bb = (c(v, t) for v in fm.SIGMA)
    return b * np.power(tau, mu) * (type(t)(1) + bb * tau)


def transport(rho: Num, t: Num, h0: Table, h1: Table) -> tuple[Num, Num]:
    """Mirror of the shared form of src/viscosity.rs and src/conductivity.rs."""
    one = type(t)(1)
    tc = c(fm.TC, t)
    tb = t / tc
    rinv = tc / t
    dt = (tc - t) / t
    d = rho / c(fm.RHOC, t)
    dm = d - one
    den = type(t)(0)
    for h in reversed(h0):
        den = den * rinv + c(h, t)
    zero = np.sqrt(tb) / den
    rows = sorted({i for i, _, _ in h1})
    s = type(t)(0)
    for i in range(max(rows), -1, -1):
        inner = type(t)(0)
        js = {j: h for ii, j, h in h1 if ii == i}
        for j in range(max(js, default=0), -1, -1):
            inner = inner * dm + (c(js[j], t) if j in js else type(t)(0))
        s = s * dt + inner
    with np.errstate(over="ignore"):
        return zero, np.exp(d * s)


def viscosity(rho: Num, t: Num) -> Num:
    """Mirror of the doc of src/viscosity.rs (Pa s)."""
    zero, one = transport(rho, t, fm.VISC_H0, fm.VISC_H1)
    return c("1e-4", t) * zero * one


def thermal_conductivity_background(rho: Num, t: Num) -> Num:
    """Mirror of the doc of src/conductivity.rs (W/(m K))."""
    zero, one = transport(rho, t, fm.COND_L0, fm.COND_TABLE)
    return c("1e-3", t) * zero * one
