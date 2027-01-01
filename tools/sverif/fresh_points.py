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

DATE = "2026-12-31"
NAMES = [*G.REGIONS, *(n for n in G.SCALARS if n != "region_of")]
SEED = 20261206
WANT = 20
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
    return [
        *region3_pt_rows(rng),
        *saturation_region3_rows(rng),
        *slope_rows(rng),
        *coefficient_rows(rng),
        *inverse_rows(rng),
        *wet_rows(rng),
    ]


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
                check_slope_with_diff(mpf(x), o)
            else:
                x = f32(rng.uniform(273.2, 623.1))
                ps = f.saturation_pressure(mpf(x), route="O")
                o = f.region2(ps, mpf(x), route="O")["h"] - f.region1(ps, mpf(x), route="O")["h"]
            rows.append(extra_row(name, [x], o, abs(float(o)), ks))
    return rows


def check_slope_with_diff(t: object, o: object) -> None:
    """D2.17: the implicit slope equals `mpmath.diff` of the saturation pressure."""
    d = mpmath.diff(lambda x: G.F.saturation_pressure(x, route="O"), t)
    if abs(d - o) > abs(o) * mpf("1e-40"):
        msg = f"slope at {t}: implicit {o} and mpmath.diff {d} differ"
        raise SystemExit(msg)


def column_k(stem: str, cols: tuple[int, ...]) -> dict[str, list[float]]:
    """Largest k per column of the numeric rows of a coefficient data file (f64, f32)."""
    out: dict[str, list[float]] = {}
    for suffix in ("", "_f32"):
        worst = [0.0] * len(cols)
        for line in (DATA / f"{stem}{suffix}.tsv").read_text().splitlines():
            f = line.split("\t")
            if line.startswith(("#", "function")) or len(f) <= max(cols) or f[3] != "-":
                continue
            worst = [max(w, float(f[c])) for w, c in zip(worst, cols, strict=True)]
        out[suffix] = worst
    return out


def coefficient_rows(rng: Random) -> list[str]:
    """D2.19: all three outputs of both coefficient functions at 10 new points."""
    tc = importlib.import_module("gen_thermal_coefficients")
    r5 = importlib.import_module("gen_region5_coefficients")
    rows: list[str] = []
    kt, k5 = (
        column_k("thermal_coefficients", (6, 9, 12)),
        column_k("region5_coefficients", (6, 9, 12)),
    )
    n = 0
    while n < EXTRA_WANT:
        if rng.random() < 0.5:
            t = f32(rng.uniform(300.0, 620.0))
            p = f32(float(G.F.saturation_pressure(mpf(t), route="O")) * 1.2 + rng.uniform(0, 80))
        else:
            t = f32(rng.uniform(700.0, 1000.0))
            p = f32(0.01 * 1000 ** rng.random())
        r = tc.region(p, t)
        if r not in {1, 2} or p > 100.0:
            continue
        values = tc.coefficients(p, t, r, mirror=False)
        for i, (field, o) in enumerate(zip(("alpha", "kappa", "mu"), values, strict=True)):
            rows.append(
                extra_row(
                    f"thermal_coefficients_pt.{field}",
                    [p, t],
                    o,
                    abs(float(o)),
                    (kt[""][i], kt["_f32"][i]),
                )
            )
        n += 1
    for _ in range(EXTRA_WANT):
        t = f32(rng.uniform(1100.0, 2250.0))
        p = f32(0.01 * 5000 ** rng.random())
        values = r5.coefficients(p, t, mirror=False)
        for i, (field, o) in enumerate(zip(("alpha", "kappa", "mu"), values, strict=True)):
            rows.append(
                extra_row(
                    f"region5_thermal_coefficients.{field}",
                    [p, t],
                    o,
                    abs(float(o)),
                    (k5[""][i], k5["_f32"][i]),
                )
            )
    return rows


def forward(name: str, p: object, t: object) -> dict:
    """Region 1, 2 or 5 state of route O at (p, t)."""
    return {1: G.F.region1, 2: G.F.region2, 5: G.F.region5}[region_number(name, p, t)](
        p, t, route="O"
    )


def region_number(name: str, p: object, t: object) -> int:
    """Region of a fresh inverse point: 5 for the region 5 functions, else by t and p_s."""
    if name.startswith("region5"):
        return 5
    if t <= 623.15 and p >= G.F.saturation_pressure(t, route="O"):
        return 1
    return 2


def inverse_rows(rng: Random) -> list[str]:
    """D2.20: new targets h or s from fresh forward states; o = the 60-digit root t."""
    rows: list[str] = []
    kd = data_k("state_ph") | data_k("region5_inverse")
    for name in ("region5_ph", "region5_ps", "state_ph", "state_ps"):
        fld = name[-1]
        key = f"{name}.t"
        for i in range(EXTRA_WANT):
            if name.startswith("region5"):
                t0, p = rng.uniform(1100.0, 2250.0), f32(0.01 * 5000 ** rng.random())
            elif i % 2 == 0:
                t0 = rng.uniform(300.0, 620.0)
                ps = float(G.F.saturation_pressure(mpf(t0), route="O"))
                p = f32(ps * 1.2 + rng.uniform(0, 100 - ps * 1.2))
            else:
                t0, p = rng.uniform(700.0, 1000.0), f32(0.01 * 1000 ** rng.random())
            x = f32(float(forward(name, mpf(p), mpf(t0))[fld]))

            def fn(t: object, a: float = p, b: float = x, n: str = name, c: str = fld) -> object:
                return forward(n, mpf(a), t)[c] - mpf(b)

            o = mp.findroot(fn, mpf(t0), tol=mpf(10) ** -50)
            ks = (kd[f"{key}|"], kd[f"{key}|_f32"])
            rows.append(extra_row(key, [p, x], o, abs(float(o)), ks))
    return rows


def wet_k() -> dict[str, tuple[float, float]]:
    """Largest k of quality (column 4) and of v of wet_properties_px (column 4), per type."""
    out: dict[str, list[float]] = {}
    for i, suffix in enumerate(("", "_f32")):
        for line in (DATA / f"wet_steam{suffix}.tsv").read_text().splitlines():
            f = line.split("\t")
            if line.startswith("#") or len(f) < 2:
                continue
            for case in f[1].split(";"):
                c = case.split(",")
                if ":" not in case and len(c) > 4 and c[4] not in {"-", ""}:
                    worst = out.setdefault(f[0], [0.0, 0.0])
                    worst[i] = max(worst[i], float(c[4]))
    return {k: (v[0], v[1]) for k, v in out.items()}


def wet_rows(rng: Random) -> list[str]:
    """D2.21: quality_ph, quality_ps and v of wet_properties_px at 10 new points each."""
    f = G.F
    rows: list[str] = []
    kw = wet_k()
    for name in ("quality_ph", "quality_ps", "wet_properties_px"):
        for _ in range(EXTRA_WANT):
            p = f32(0.001 * (16.0 / 0.001) ** rng.random())
            x = f32(rng.uniform(0.05, 0.95))
            ts = f.saturation_temperature(mpf(p), route="O")
            liq, vap = f.region1(mpf(p), ts, route="O"), f.region2(mpf(p), ts, route="O")
            if name == "wet_properties_px":
                o = liq["v"] + mpf(x) * (vap["v"] - liq["v"])
                rows.append(extra_row(name, [p, x], o, abs(float(o)), kw[name]))
                continue
            fld = name[-1]
            y = f32(float(liq[fld] + mpf(x) * (vap[fld] - liq[fld])))
            o = (mpf(y) - liq[fld]) / (vap[fld] - liq[fld])
            rows.append(extra_row(name, [p, y], o, max(abs(float(o)), 1.0), kw[name]))
    return rows


def critical_rows(k64: dict, k32: dict) -> list[str]:
    """D2.24: the critical anchors, saturation_pressure(647.096) and region3(322, 647.096).p.

    The inputs are the spec constants (not f32 values); the key has the prefix `critical:`.
    """
    tc, rhoc = mpf(G.F.TC), mpf(G.F.RHOC)
    ps = G.F.saturation_pressure(tc, route="O")
    p3 = G.F.region3(rhoc, tc, route="O")["p"]
    kp, k3 = "saturation_pressure", "region3.p near critical"
    k3 = k3 if k3 in k64 else "region3.p"
    return [
        extra_row(f"critical:{kp}", [647.096], ps, float(ps), (k64[kp], k32[kp])),
        extra_row("critical:region3.p", [322.0, 647.096], p3, float(p3), (k64[k3], k32[k3])),
    ]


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
    lines.extend(critical_rows(k64, k32))
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    out.write_text("\n".join(lines) + "\n")
    print(f"wrote {len(lines) - 3} rows to {out.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
