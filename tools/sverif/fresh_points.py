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
from pathlib import Path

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


def draw_arg(name: str, arg: str, dom: dict, rng: Rng) -> float:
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


def candidates(name: str, rng: Rng) -> list[tuple[float, ...]]:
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
    for name in NAMES:
        taken: list[tuple[float, ...]] = []
        for a in candidates(name, rng):
            if len(taken) >= WANT:
                break
            if a in taken or (name, a) in known or not valid(name, a):
                continue
            taken.append(a)
        for a in taken:
            lines.extend(rows_for(name, a, k64, k32))
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    out.write_text("\n".join(lines) + "\n")
    print(f"wrote {len(lines) - 3} rows to {out.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
