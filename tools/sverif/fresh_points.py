"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/.

Imports the oracle modules of tools/oracle/ (read only). Writes
tests/sverif/generated/fresh_points.tsv: one row per function field, with the oracle value
(mpmath, 60 digits, 17 significant digits printed), the scale and the k of both types, and the
upstream value or `-`. Inputs are exact values of f32 (so f64 and f32 read the same row).
Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH]
"""

from __future__ import annotations

import argparse
import importlib
import struct
import sys
from functools import partial
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from random import Random

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
G = importlib.import_module("gen_fixtures")
mpmath = importlib.import_module("mpmath")
mp, mpf = mpmath.mp, mpmath.mpf
# The inputs only need a repeatable stream, not secrecy.
Rng = importlib.import_module("random").Random

DATE = "2026-12-06"
NAMES = [*G.REGIONS, *(n for n in G.SCALARS if n != "region_of")]
SEED = 20261206
WANT = 5
TRIES = 400
EXTRA_WANT = 10
R = 0.461526
DATA = ROOT / "tests" / "data"


def f32(v: float) -> float:
    """Round to the nearest f32 and return it as a Python float."""
    return struct.unpack("f", struct.pack("f", v))[0]


def k_table(path: Path) -> dict[str, float]:
    """Read the `k by key` header line of a fixture file."""
    for line in path.read_text().splitlines():
        if line.startswith("# k by key:"):
            return {
                e.rsplit(" ", 1)[0].strip(): float(e.rsplit(" ", 1)[1])
                for e in line.split(":", 1)[1].split(",")
            }
    msg = f"no k line in {path}"
    raise SystemExit(msg)


def fixture_inputs(path: Path) -> set[tuple[str, tuple[float, ...]]]:
    """Return (function, inputs) of every row of a fixture file."""
    seen = set()
    for line in path.read_text().splitlines():
        if line.startswith(("#", "function")):
            continue
        f = line.split("\t")
        args = tuple(float(v) for v in f[1:3] if v != "-")
        seen.add((f[0].split(".")[0], args))
    return seen


def draw_arg(name: str, arg: str, dom: dict, rng: Random) -> float:
    """Draw one input: main range, or near an end of the range note."""
    lo, hi = dom[arg]
    if hi == float("inf"):
        hi = 1100.0 if name != "region3" else 760.0
    if arg == "p":
        lo = max(lo, 1e-3)
        v = lo * (hi / lo) ** rng.random()
    else:
        v = lo + (hi - lo) * rng.random()
    if rng.random() < 0.25:
        v = (lo + (hi - lo) * 1e-4) if rng.random() < 0.5 else (hi - (hi - lo) * 1e-4)
    return f32(v)


def candidates(name: str, rng: Random) -> list[tuple[float, ...]]:
    """Draw inputs: main range, near each end, and each side of a regime change."""
    dom = G.DOMAIN[name]
    out: list[tuple[float, ...]] = []
    for _ in range(TRIES):
        a = [draw_arg(name, arg, dom, rng) for arg in G.arg_names(name)]
        if name == "region3" and rng.random() < 0.3:
            a = [f32(322 + rng.uniform(-8, 8)), f32(647.096 + rng.uniform(-14, 14))]
        out.append(tuple(a))
    return out


def valid(name: str, a: tuple[float, ...]) -> bool:
    """Keep inputs inside the range, in the region the function belongs to."""
    if G.check(name, a, float) is not None:
        return False
    if name in {"region1", "region2", "region5"}:
        return G.region_number(a) == int(name[-1])
    if name == "region3":
        return G.region3_ok(a)
    if name == "state_pt":
        return G.region_number(a) in {1, 2, 5}
    return True


def sig17(x: object) -> str:
    """Return 17 significant digits."""
    return mpmath.nstr(x, 17, min_fixed=-30, max_fixed=30)


def rows_for(name: str, a: tuple[float, ...], k64: dict, k32: dict) -> list[str]:
    """Return the tsv rows of one input point."""
    rows = []
    for fld, val in G.oracle(name, a, "O").items():
        key = G.key_of(name, fld)
        near = G.hard(name, a)
        kk = key + " near critical" if near and key + " near critical" in k64 else key
        scale = G.scale_of(name, fld, a, float(val))
        args = [*(repr(v) for v in a), *["-"] * (2 - len(a))]
        ks = [repr(scale), repr(k64[kk]), repr(k32[kk])]
        rows.append("\t".join([key, *args, sig17(val), *ks, "-"]))
    return rows


def data_k(stem: str) -> dict[str, float]:
    """Largest k per key of the numeric rows of a route data file (f64 and f32)."""
    out: dict[str, float] = {}
    for suffix in ("", "_f32"):
        for line in (DATA / f"{stem}{suffix}.tsv").read_text().splitlines():
            f = line.split("\t")
            short = stem == "saturation_region3"
            err, kcol = (2, 5) if short else (3, 6)
            if line.startswith(("#", "function")) or len(f) <= kcol or f[err] != "-":
                continue
            k = float(f[kcol])
            key = f"{f[0]}|{suffix}"
            out[key] = max(out.get(key, 0.0), k)
    return out


def data_inputs(stem: str) -> set[tuple[str, float]]:
    """Return (function, first input) of every row of both route data files."""
    seen = set()
    for suffix in ("", "_f32"):
        for line in (DATA / f"{stem}{suffix}.tsv").read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            f = line.split("\t")
            seen.add((f[0].split(".")[0], float(f[1])))
    return seen


def scale_for(fld: str, o: float, t: float) -> float:
    """Scale of the bound: |o|, with h >= R t and s >= R."""
    return max(abs(o), R * t if fld == "h" else R if fld == "s" else 0.0)


def extra_row(key: str, args: list[float], o: object, scale: float, ks: tuple) -> str:
    """One tsv row of an extra function."""
    a = [*(repr(v) for v in args), *["-"] * (2 - len(args))]
    return "\t".join([key, *a, sig17(o), repr(scale), repr(ks[0]), repr(ks[1]), "-"])


def extra_rows(rng: Random) -> list[str]:
    """Fresh points of the extra functions with their own generators (route O)."""
    return [*region3_pt_rows(rng), *saturation_region3_rows(rng), *slope_rows(rng)]


def region3_pt_rows(rng: Random) -> list[str]:
    """Fresh points of region3_pt: a density root of the analytic region 3."""
    r3 = importlib.import_module("gen_region3_pt")
    f = G.F
    rows: list[str] = []
    kr = data_k("region3_pt")
    seen = data_inputs("region3_pt")
    n = 0
    while n < EXTRA_WANT:
        t = f32(rng.uniform(650.0, 860.0))
        p = f32(float(f.b23_pressure(mpf(t), route="O")) * 1.001 + rng.uniform(0.0, 1.0) * 40.0)
        if p > 100.0 or ("region3_pt", p) in seen:
            continue
        lo, hi = r3.bracket(r3.analytic, mpf(p), mpf(t))

        def fn(rho: object, a: float = p, b: float = t) -> object:
            return r3.analytic(rho, mpf(b))["p"] - mpf(a)

        root = mp.findroot(fn, (lo, hi), solver="bisect", maxsteps=250)
        o = {"rho": root} | r3.analytic(root, mpf(t))
        for fld in ("rho", "v", "h", "s", "cp"):
            key = f"region3_pt.{fld}"
            ks = (kr[f"{key}|"], kr[f"{key}|_f32"])
            rows.append(extra_row(key, [p, t], o[fld], scale_for(fld, float(o[fld]), t), ks))
        n += 1
    return rows


def saturation_region3_rows(rng: Random) -> list[str]:
    """Fresh points of the region 3 saturated states."""
    sr3 = importlib.import_module("gen_saturation_region3")
    f = G.F
    rows: list[str] = []
    ks3 = data_k("saturation_region3")
    for name, liquid in (("saturated_liquid_region3", True), ("saturated_vapor_region3", False)):
        for _ in range(EXTRA_WANT):
            t = f32(rng.uniform(623.5, 646.9))
            lo, hi = sr3.bracket(liquid=liquid, t=t)
            ts = mpf(t)
            ps = f.saturation_pressure(ts, route="O")
            fun = partial(sr3.residual, t=ts, ps=ps)
            root = mp.findroot(fun, (mpf(lo), mpf(hi)), solver="bisect", maxsteps=250)
            o = {"rho": root} | sr3.analytic(root, ts)
            for fld in sr3.FIELDS:
                key = f"{name}.{fld}"
                ks = (ks3[f"{key}|"], ks3[f"{key}|_f32"])
                rows.append(extra_row(key, [t], o[fld], scale_for(fld, float(o[fld]), t), ks))
    return rows


def slope_rows(rng: Random) -> list[str]:
    """Fresh points of the two slopes and of the vaporization enthalpy."""
    sl = importlib.import_module("gen_saturation_slope")
    f = G.F
    rows: list[str] = []
    ksl = data_k("saturation_slope")
    for name in sl.NAMES:
        ks = (ksl[f"{name}|"], ksl[f"{name}|_f32"])
        for _ in range(EXTRA_WANT):
            if name == "saturation_temperature_slope":
                x = f32(0.001 * (22.0 / 0.001) ** rng.random())
                o = 1 / sl.slope(f.saturation_temperature(mpf(x), route="O"))
            elif name == "saturation_pressure_slope":
                x = f32(rng.uniform(273.2, 647.0))
                o = sl.slope(mpf(x))
            else:
                x = f32(rng.uniform(273.2, 623.1))
                ps = f.saturation_pressure(mpf(x), route="O")
                o = f.region2(ps, mpf(x), route="O")["h"] - f.region1(ps, mpf(x), route="O")["h"]
            rows.append(extra_row(name, [x], o, abs(float(o)), ks))
    return rows


def upper_vapor_rows(
    drawn: dict[str, list[tuple[float, ...]]],
    known: set[tuple[str, tuple[float, ...]]],
    k64: dict,
    k32: dict,
) -> list[str]:
    """Saturated vapor rows at the t of each saturated liquid point above 623 K (SVERIF F2).

    No random draw: the other rows of the file stay the same.
    """
    rows: list[str] = []
    for a in drawn.get("saturated_liquid", []):
        if a[0] <= 623.0 or a in drawn.get("saturated_vapor", []):
            continue
        if ("saturated_vapor", a) in known or not valid("saturated_vapor", a):
            continue
        rows.extend(rows_for("saturated_vapor", a, k64, k32))
    return rows


def main() -> None:
    """Write the tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    opt = ap.parse_args()
    mp.dps = 60
    fx = ROOT / "tests" / "fixtures"
    k64, k32 = k_table(fx / "values.tsv"), k_table(fx / "values_f32.tsv")
    known = fixture_inputs(fx / "values.tsv") | fixture_inputs(fx / "values_f32.tsv")
    rng = Rng(SEED)
    upstream = Path(opt.upstream_src).name if opt.upstream_src else "none"
    lines = [
        (
            f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {mpmath.__version__}"
            f" upstream {upstream}"
        ),
        (
            "# inputs are exact f32 values, none equal to a fixture input;"
            " o = mpmath route O, 60 digits;"
            " bound |y - o| <= k * eps * scale (k from the fixture header of each type)"
        ),
        "key\ta1\ta2\to\tscale\tk64\tk32\tupstream",
    ]
    drawn: dict[str, list[tuple[float, ...]]] = {}
    for name in NAMES:
        taken: list[tuple[float, ...]] = drawn.setdefault(name, [])
        for a in candidates(name, rng):
            if len(taken) >= WANT:
                break
            if a in taken or (name, a) in known or not valid(name, a):
                continue
            taken.append(a)
        for a in taken:
            lines.extend(rows_for(name, a, k64, k32))
    lines.extend(upper_vapor_rows(drawn, known, k64, k32))
    lines.extend(extra_rows(rng))
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    out.write_text("\n".join(lines) + "\n")
    print(f"wrote {len(lines) - 3} rows to {out.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
