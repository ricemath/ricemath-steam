"""Write tests/fixtures/values.tsv, values_f32.tsv and MANIFEST of ricemath-steam.

Run from the repository root with the oracle Python (mpmath, numpy):

    nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

The generator stops when a recalled verification value of a release (route T) and the oracle
differ by more than the half unit of its last printed digit, when routes O and S differ, when
the float mirror gives no finite value where the oracle does, or when a mirror value of an
exact 0 is not 0.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import itertools
import math
import platform
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath
import numpy as np
from mpmath import mp, mpf

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

VERSION = "1.0"
HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
COLUMNS = ("function", "a1", "a2", "error", "o", "scale", "k", "t", "tp", "mono", "group")
K_FLOOR = 16
# Owner decision STEAM-SVERIF-FIX-2 (2026-12-07): the f64 evaluation of region1 at pi near 1
# and t near 623.15 K gives u 68, h 68, cv 13870, w 7220 eps*scale (docs/sverif/report.md F2),
# above the k the grid gives; these keys take the next power of two, as the region1 keys do.
K_MIN_F64 = {
    "saturated_liquid.u": 128,
    "saturated_liquid.h": 128,
    "saturated_liquid.cv": 16384,
    "saturated_liquid.w": 8192,
}
S_TOL = {"b23_pressure": mpf("1e-10"), "b23_temperature": mpf("1e-10")}
S_DEFAULT = mpf("1e-45")
NAN, INF = math.nan, math.inf


class GeneratorError(RuntimeError):
    """A check of the generator failed."""


def load(name: str) -> ModuleType:
    """Import a sibling module of this file."""
    if str(HERE) not in sys.path:
        sys.path.insert(0, str(HERE))
    return importlib.import_module(name)


F = load("formulas")
M = load("mirror")

# ---------------------------------------------------------------------------- the functions

REGIONS = {
    "region1": ("p", "t", F.FIELDS),
    "region2": ("p", "t", F.FIELDS),
    "region3": ("rho", "t", F.FIELDS3),
    "region5": ("p", "t", F.FIELDS),
    "state_pt": ("p", "t", F.FIELDS),
    "saturated_liquid": ("t", None, F.FIELDS),
    "saturated_vapor": ("t", None, F.FIELDS),
}
SCALARS = {
    "saturation_pressure": ("t",),
    "saturation_temperature": ("p",),
    "b23_pressure": ("t",),
    "b23_temperature": ("p",),
    "surface_tension": ("t",),
    "viscosity": ("rho", "t"),
    "thermal_conductivity_background": ("rho", "t"),
    "region_of": ("p", "t"),
}
# The range of each argument (low, high), checked in the order of the signature: NaN, an
# infinity or a value not > 0 is InvalidInput (a density of a transport property: < 0); a
# value outside the range is OutOfRange.
DOMAIN = {
    "region1": {"p": (0, 100), "t": (273.15, 623.15)},
    "region2": {"p": (0, 100), "t": (273.15, 1073.15)},
    "region3": {"rho": (0, INF), "t": (623.15, 863.15)},
    "region5": {"p": (0, 50), "t": (1073.15, 2273.15)},
    "state_pt": {"p": (0, 100), "t": (273.15, 2273.15)},
    "region_of": {"p": (0, 100), "t": (273.15, 2273.15)},
    "saturated_liquid": {"t": (273.15, 623.15)},
    "saturated_vapor": {"t": (273.15, 623.15)},
    "saturation_pressure": {"t": (273.15, 647.096)},
    "saturation_temperature": {"p": (0.000611213, 22.064)},
    "b23_pressure": {"t": (623.15, 863.15)},
    "b23_temperature": {"p": (16.5291643, 100)},
    "surface_tension": {"t": (273.15, 647.096)},
    "viscosity": {"rho": (0, INF), "t": (273.15, 1173.15)},
    "thermal_conductivity_background": {"rho": (0, INF), "t": (273.15, 1173.15)},
}
NONNEG = {("viscosity", "rho"), ("thermal_conductivity_background", "rho")}


def arg_names(name: str) -> tuple[str, ...]:
    """Return the argument names of a function in the order of its signature."""
    if name in REGIONS:
        return tuple(a for a in REGIONS[name][:2] if a)
    return SCALARS[name]


def check(name: str, a: tuple[float, ...], typ: type) -> str | None:
    """Return the error code of the input checks of the crate, or None.

    The bounds are rounded to the type, as the crate does: an f32 argument equal to the f32
    value of a bound is inside the range.
    """
    for arg, v in zip(arg_names(name), a, strict=True):
        lo, hi = (float(typ(b)) for b in DOMAIN[name][arg])
        bad = v < 0 if (name, arg) in NONNEG else v <= 0
        if not math.isfinite(v) or bad:
            return f"InvalidInput:{arg}"
        if v < lo or v > hi:
            return f"OutOfRange:{arg}"
    if name in {"state_pt", "region_of"} and a[1] > 1073.15 and a[0] > 50:
        return "OutOfRange:p"
    if name == "state_pt" and region_number(a) == 3:
        return "OutOfRange:p"
    return None


def region_number(a: tuple[float, ...]) -> int:
    """Return the region of IF97 at (p, T) (route O at 60 digits)."""
    mp.dps = 60
    p, t = mpf(a[0]), mpf(a[1])
    if t <= mpf("623.15"):
        return 1 if p >= F.saturation_pressure(t, route="O") else 2
    if t <= mpf("863.15") and p >= F.b23_pressure(t, route="O"):
        return 3
    return 2 if t <= mpf("1073.15") else 5


def oracle(name: str, a: tuple[float, ...], route: str) -> dict[str, mpf]:
    """Return the field values of a function by route O (60 digits) or S (100 digits)."""
    mp.dps = 60 if route == "O" else 100
    x = [mpf(v) for v in a]
    if name in {"region1", "region2", "region3", "region5"}:
        return getattr(F, name)(*x, route=route)
    if name == "state_pt":
        return getattr(F, f"region{region_number(a)}")(*x, route=route)
    if name in {"saturated_liquid", "saturated_vapor"}:
        mp.dps = 60 if route == "O" else 100
        p = F.saturation_pressure(x[0], route=route)
        region = F.region1 if name == "saturated_liquid" else F.region2
        return region(p, x[0], route=route)
    if name == "region_of":
        return {"": mpf(region_number(a))}
    return {"": getattr(F, name)(*x, route=route)}


def mirror(name: str, typ: type, a: tuple[float, ...]) -> dict[str, float]:
    """Return the field values of the float mirror in the type.

    The crate computes in f64 for both types (design point G2 of PLAN.md): an f32 result is
    the f64 result of the f32 arguments, rounded to f32.
    """
    if typ is np.float32:
        return {k: float(np.float32(v)) for k, v in mirror(name, np.float64, a).items()}
    x = [typ(v) for v in a]
    if name == "state_pt":
        name = f"region{region_number(a)}"
    if name in {"saturated_liquid", "saturated_vapor"}:
        p = M.saturation_pressure(x[0])
        fn = M.region1 if name == "saturated_liquid" else M.region2
        return {k: float(v) for k, v in fn(p, x[0]).items()}
    if name == "region_of":
        return {"": float(region_number(a))}
    out = getattr(M, name)(*x)
    if isinstance(out, dict):
        return {k: float(v) for k, v in out.items()}
    return {"": float(out)}


# ---------------------------------------------------------------------------- the grids


def prod(*axes: list[float]) -> list[tuple[float, ...]]:
    """Return the product of the axes."""
    return list(itertools.product(*axes))


def ps(t: float) -> float:
    """Return the saturation pressure (route O) as a float."""
    mp.dps = 30
    return float(F.saturation_pressure(mpf(t), route="O"))


def b23(t: float) -> float:
    """Return the B23 pressure (route O) as a float."""
    mp.dps = 30
    return float(F.b23_pressure(mpf(t), route="O"))


def region3_ok(a: tuple[float, ...]) -> bool:
    """Keep a (rho, T) point that is a stable single-phase state of region 3."""
    rho, t = a
    mp.dps = 30
    s = F.region3(mpf(rho), mpf(t), route="O")
    p = float(s["p"])
    if not b23(t) * 1.0001 <= p <= 100 or s["cp"] <= 0:
        return False
    if t > 647.096:
        return True
    return p >= ps(t) if rho > 322 else p <= ps(t)


P_AXIS = [1e-6, 0.001, 0.0035, 0.01, 0.1, 0.5, 1, 3, 10, 16.5, 20, 25, 30, 40, 50, 60, 80, 100]
T1 = [273.15, 275, 300, 325, 350, 400, 450, 500, 550, 600, 623.15]
T2 = [273.15, 300, 350, 400, 500, 600, 623.15, 650, 700, 750, 800, 863.15, 900, 1000, 1073.15]
T3 = [623.15, 630, 640, 647, 647.1, 650, 660, 700, 750, 800, 863.15]
RHO3 = [100, 150, 200, 250, 300, 322, 350, 400, 450, 500, 550, 600, 650, 700, 750]
T5 = [1073.15, 1200, 1500, 1800, 2000, 2273.15]
P5 = [1e-6, 0.001, 0.01, 0.1, 0.5, 1, 5, 10, 30, 50]
TS = [273.15, 273.16, 280, 300, 350, 373.15, 400, 450, 500, 550, 600, 623.15]
TS4 = [*TS, 640, 645, 647, 647.09, 647.096]
PS4 = [0.000611213, 0.001, 0.0035, 0.01, 0.1, 0.5, 1, 2, 5, 10, 15, 20, 22, 22.06, 22.064]
TSIG = [273.15, 273.16, 300, 373.15, 400, 500, 573.15, 600, 640, 645, 647, 647.096]
TTR = [273.15, 298.15, 373.15, 433.15, 500, 647.096, 700, 873.15, 1000, 1173.15]
RHOTR = [0, 1, 10, 100, 322, 600, 998, 1200]
TALL = [273.15, 300, 400, 500, 600, 623.15, 650, 700, 800, 863.15, 900, 1073.15, 1500, 2273.15]


def region_grid(name: str) -> list[tuple[float, ...]]:
    """Return the value points of a region function."""
    if name == "region1":
        return [(p, t) for p, t in prod(P_AXIS, T1) if p >= ps(t) * 1.0001]
    if name == "region2":
        return [
            (p, t)
            for p, t in prod(P_AXIS, T2)
            if (t <= 623.15 and p <= ps(t) / 1.0001)
            or (623.15 < t <= 863.15 and p <= b23(t) / 1.0001)
            or t > 863.15
        ]
    if name == "region3":
        return [a for a in prod(RHO3, T3) if region3_ok(a)]
    if name == "region5":
        return prod(P5, T5)
    if name == "state_pt":
        grid = prod(P_AXIS[::2], TALL)
        return [a for a in grid if (a[1] <= 1073.15 or a[0] <= 50) and far_from_boundary(a)]
    return [(t,) for t in TS]


def far_from_boundary(a: tuple[float, ...]) -> bool:
    """Keep a (p, T) point that is not within 1e-4 of a region boundary."""
    p, t = a
    if t <= 623.15:
        return abs(p / ps(t) - 1) > 1e-4
    if t <= 863.15:
        return abs(p / b23(t) - 1) > 1e-4
    return True


GRIDS: dict[str, Callable[[], list[tuple[float, ...]]]] = {
    "saturation_pressure": lambda: [(t,) for t in TS4],
    "saturation_temperature": lambda: [(p,) for p in PS4],
    "b23_pressure": lambda: [(t,) for t in [623.15, 650, 700, 750, 800, 850, 863.15]],
    "b23_temperature": lambda: [(p,) for p in [16.5291643, 20, 30, 50, 70, 90, 100]],
    "surface_tension": lambda: [(t,) for t in TSIG],
    "viscosity": lambda: prod(RHOTR, TTR),
    "thermal_conductivity_background": lambda: prod(RHOTR, TTR),
    "region_of": lambda: [a for a in prod(P_AXIS, TALL) if far_from_boundary(a)],
}


def middle(name: str, arg: str) -> float:
    """Return a good value of an argument (inside its range)."""
    lo, hi = DOMAIN[name][arg]
    if arg == "rho":
        return 500.0
    if arg == "p" and lo < 1:
        return min(1.0, hi)
    return (lo + hi) / 2


def error_points(name: str) -> list[tuple[float, ...]]:
    """Return points that must give an error: one argument bad, the others good."""
    names = arg_names(name)
    out = []
    for arg in names:
        lo, hi = DOMAIN[name][arg]
        bad = [NAN, INF, -INF, -1.0, 0.0]
        if lo > 0:
            bad.append(lo * (1 - 1e-3))
        if math.isfinite(hi):
            bad.append(hi * (1 + 1e-3))
        out += [tuple(v if n == arg else middle(name, n) for n in names) for v in bad]
    if name in {"state_pt", "region_of"}:
        out += [(50.0, 700.0), (60.0, 1500.0)]
    return out


# ---------------------------------------------------------------------------- the rows


@dataclass
class Row:
    """One fixture row."""

    key: str
    args: tuple[float, ...]
    error: str | None = None
    o: float = 0.0
    scale: float = 0.0
    k: int = 0
    t: float | None = None
    tp: float | None = None
    err: float = 0.0
    mono: str = "-"
    group: str = "-"


@dataclass
class Table:
    """The rows of one float type."""

    typ: type
    rows: list[Row] = field(default_factory=list)
    ks: dict[str, int] = field(default_factory=dict)


def in_type(typ: type, a: tuple[float, ...]) -> tuple[float, ...]:
    """Return the arguments rounded to the type (exact values as Python floats)."""
    return tuple(float(typ(v)) for v in a)


def verify_value(key: str, a: tuple[float, ...]) -> tuple[float, float] | None:
    """Return (printed value, half unit) of route T for the row, if a release prints one."""
    for name, fld, a1, a2, value, half in F.VERIFY:
        k = name if not fld else f"{name}.{fld}"
        args = (float(a1),) if not a2 else (float(a1), float(a2))
        if k == key and args == a:
            return float(value), float(half)
    return None


def key_of(name: str, fld: str) -> str:
    """Return the fixture key of a field of a function."""
    return f"{name}.{fld}" if fld else name


def value_rows(table: Table, name: str, a: tuple[float, ...]) -> list[Row]:
    """Compute routes O and S, the mirror and route T of one point of a function."""
    o = oracle(name, a, "O")
    s = oracle(name, a, "S")
    with np.errstate(all="ignore"):
        y = mirror(name, table.typ, a)
    eps = float(np.finfo(table.typ).eps)
    rows = []
    for fld, ov in o.items():
        key = key_of(name, fld)
        tol = S_TOL.get(name, S_DEFAULT)
        if abs(ov - s[fld]) > tol * abs(ov) + mpf(10) ** -80:
            msg = f"{key}{a}: routes O and S differ: {ov} {s[fld]}"
            raise GeneratorError(msg)
        of = float(ov)
        if not math.isfinite(y[fld]):
            msg = f"{key}{a}: the mirror gives {y[fld]}, the oracle {of}"
            raise GeneratorError(msg)
        if of == 0.0:
            if y[fld] != 0.0:
                msg = f"{key}{a}: oracle 0, mirror {y[fld]}"
                raise GeneratorError(msg)
            err = 0.0
        else:
            err = float(abs(mpf(y[fld]) - ov) / (eps * abs(ov)))
        tv = verify_value(key, a)
        scale = scale_of(name, fld, a, of)
        if of != 0.0:
            err = float(abs(mpf(y[fld]) - ov) / (eps * mpf(scale)))
        row = Row(key, a, o=of, scale=scale, err=err)
        if tv is not None:
            row.t, row.tp = tv
        rows.append(row)
    return rows


def temperature_of(name: str, a: tuple[float, ...]) -> float:
    """Return the temperature argument of a point."""
    return a[0] if name.startswith("saturated") else a[1]


def scale_of(name: str, fld: str, a: tuple[float, ...], o: float) -> float:
    """Return the scale of the bound: |o|, but at least R T for u and h and R for s.

    u, h and s are 0 at the reference state (the liquid at the triple point), so a relative
    bound is not a fair bound near it; the natural size of u and h is R T, of s it is R.
    """
    r = float(F.R)
    if fld in {"u", "h"}:
        return max(abs(o), r * temperature_of(name, a))
    if fld == "s":
        return max(abs(o), r)
    return abs(o)


def hard(name: str, a: tuple[float, ...]) -> bool:
    """Return True for a point near the critical point (its own tolerance class)."""
    return name == "region3" and abs(a[1] - 647.096) < 15


def fields_of(name: str) -> tuple[str, ...]:
    """Return the field names of a function ('' for a scalar function)."""
    return REGIONS[name][2] if name in REGIONS else ("",)


MONO_NAMES = {
    "region1.h": 1,
    "region2.h": 1,
    "region5.h": 1,
    "region3.p": 0,
    "saturated_liquid.h": 0,
    "saturation_pressure": 0,
    "saturation_temperature": 0,
    "b23_pressure": 0,
    "b23_temperature": 0,
    "surface_tension": 0,
}


def mark_mono(rows: list[Row], key: str) -> None:
    """Set the mono column of the groups that are monotonic along the swept argument."""
    if key not in MONO_NAMES:
        return
    sweep = MONO_NAMES[key]
    groups: dict[tuple[float, ...], list[Row]] = {}
    for r in rows:
        if r.error is None:
            rest = tuple(v for j, v in enumerate(r.args) if j != sweep)
            groups.setdefault(rest, []).append(r)
    for n, (_rest, members) in enumerate(sorted(groups.items())):
        members.sort(key=lambda r: r.args[sweep])
        steps = [b.o - a.o for a, b in itertools.pairwise(members)]
        if len(members) < 3:
            continue
        direction = "up" if all(s >= 0 for s in steps) else None
        direction = "down" if all(s <= 0 for s in steps) else direction
        if direction is None:
            msg = f"{key}: group {n} is not monotonic"
            raise GeneratorError(msg)
        for r in members:
            r.mono, r.group = direction, f"{key}.{n}"


def points(name: str) -> list[tuple[float, ...]]:
    """Return the value points of a function, the verification points included."""
    grid = region_grid(name) if name in REGIONS else GRIDS[name]()
    extra = []
    for vname, _fld, a1, a2, _v, _h in F.VERIFY:
        if vname == name:
            extra.append((float(a1),) if not a2 else (float(a1), float(a2)))
    return grid + extra


def build_function(table: Table, name: str) -> dict[str, list[Row]]:
    """Return the rows of every field of one function, sorted by the swept argument."""
    by_key: dict[str, list[Row]] = {key_of(name, f): [] for f in fields_of(name)}
    seen: set[tuple[float, ...]] = set()
    for raw in points(name) + error_points(name):
        a = in_type(table.typ, raw)
        if a in seen:
            continue
        seen.add(a)
        code = check(name, a, table.typ)
        if code:
            for key, rows in by_key.items():
                rows.append(Row(key, a, error=code))
            continue
        for r in value_rows(table, name, a):
            by_key[r.key].append(r)
    return by_key


def build(typ: type, log: Callable[[str], None]) -> Table:
    """Compute every row of one float type."""
    table = Table(typ)
    for name in [*REGIONS, *SCALARS]:
        for key, rows in build_function(table, name).items():
            for cls in (False, True):
                part = [r for r in rows if r.error is None and hard(name, r.args) == cls]
                worst = max((r.err for r in part), default=0.0)
                k = K_FLOOR
                while k < 4 * worst:
                    k *= 2
                if typ is np.float64 and not cls:
                    k = max(k, K_MIN_F64.get(key, k))
                if part:
                    table.ks[key + (" near critical" if cls else "")] = k
                for r in part:
                    r.k = k
            mark_mono(rows, key)
            rows.sort(key=lambda r: (r.error is not None, r.group, r.args))
            table.rows += rows
            worst = max((r.err for r in rows if r.error is None), default=0.0)
            log(f"{typ.__name__} {key}: {len(rows)} rows, worst {worst:.2f}")
    return table


def check_route_t() -> int:
    """Route T: each recalled verification value agrees with route O to its printed digits."""
    for name, fld, a1, a2, value, half in F.VERIFY:
        a = (float(a1),) if not a2 else (float(a1), float(a2))
        got = oracle(name, a, "O")[fld]
        if abs(got - mpf(value)) > mpf(half):
            msg = f"route T: {name} {fld} {a}: oracle {got}, release {value}"
            raise GeneratorError(msg)
    return len(F.VERIFY)


# ---------------------------------------------------------------------------- output


def text(v: float | None) -> str:
    """Return the shortest round-trip text of a number (`-` for none)."""
    if v is None:
        return "-"
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(v)


def header(table: Table, date: str) -> list[str]:
    """Return the header lines of a fixture file."""
    py = platform.python_version()
    return [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; python {py}; "
            f"mpmath {mpmath.__version__}; numpy {np.__version__}"
        ),
        (
            f"# type: {table.typ.__name__}; a1, a2 in the order of the signature, as exact "
            "values of the type; units p MPa, t K, rho kg/m^3; function.field names a field of "
            "the State result; region_of gives the region number"
        ),
        (
            "# route O: o = mpmath at 60 digits of the analytic derivatives (term sums), "
            "rounded to f64; route S: mpmath.diff at 100 digits (or an inverse root solve) "
            "agrees within 1e-45 * scale (b23_pressure and b23_temperature: 1e-10, the "
            "coefficients of their two forms are rounded)"
        ),
        (
            "# bound: |y - o| <= k * eps * scale; scale = |o|, for u and h at least R T, for s "
            "at least R (R = 0.461526); a row with scale 0 must give exactly o; eps = 2^-52 "
            "(f64) or 2^-23 (f32)"
        ),
        (
            "# k: the smallest power of two at least 4 times the largest error of a float mirror "
            "of the stated method (tools/oracle/mirror.py) in this type over the rows of the key, "
            "at least 16; region3 rows within 15 K of the critical temperature have their own k; "
            "f64 saturated_liquid u, h, cv, w at least 128, 128, 16384, 8192 (SVERIF F2)"
        ),
        (
            "# route T: t = the verification value of the release as recalled by the seed "
            "author (the release was not read), tp = half a unit of its last digit; check "
            "|y - t| <= k * eps * scale + tp"
        ),
        (
            "# route P: mono up/down over the rows of one group in file order: no step against "
            "the direction larger than 2 * k * eps * scale"
        ),
        "# error: InvalidInput:<argument> (NaN, infinite, or not > 0) or OutOfRange:<argument>",
        "# k by key: " + ", ".join(f"{n} {k}" for n, k in table.ks.items()),
    ]


def write(table: Table, path: Path, date: str) -> int:
    """Write one fixture file; return the number of data rows."""
    lines = [*header(table, date), "\t".join(COLUMNS)]
    for r in table.rows:
        args = [text(v) for v in r.args] + ["-"] * (2 - len(r.args))
        value = r.error is None
        fields = [r.key, *args, r.error or "-"]
        fields += [text(r.o) if value else "-", text(r.scale) if value else "-"]
        fields += [str(r.k) if value else "-", text(r.t), text(r.tp), r.mono, r.group]
        lines.append("\t".join(fields))
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return len(table.rows)


def write_manifest(counts: dict[str, int]) -> None:
    """Write tests/fixtures/MANIFEST: sha256, data rows and path of each listed file."""
    files = [
        ("tests/fixtures/values.tsv", counts["values.tsv"]),
        ("tests/fixtures/values_f32.tsv", counts["values_f32.tsv"]),
        ("tools/oracle/formulas.py", 0),
        ("tools/oracle/mirror.py", 0),
        ("tools/oracle/gen_fixtures.py", 0),
    ]
    lines = ["# sha256 data-rows path (written by tools/oracle/gen_fixtures.py)"]
    for rel, rows in files:
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        lines.append(f"{digest} {rows} {rel}")
    (FIX / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> int:
    """Generate the fixtures."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    parser.add_argument("--quiet", action="store_true")
    args = parser.parse_args()
    n = check_route_t()
    print(f"route T: {n} verification values agree")
    counts = {}
    for typ, file in [(np.float64, "values.tsv"), (np.float32, "values_f32.tsv")]:
        table = build(typ, (lambda _s: None) if args.quiet else print)
        counts[file] = write(table, FIX / file, args.date)
    write_manifest(counts)
    print("fixtures written:", counts)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
