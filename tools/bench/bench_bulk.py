"""Measure the Python loop and the Python bulk call (standard library only).

Run: RICEMATH_STEAM_LIB=target/release/libricemath_steam_capi.so python3 -I tools/bench/bench_bulk.py
Prints one line for each case: function, rows, ns for each row of the loop and of the bulk call.
"""

import array
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "python"))

import pyrmathsteam  # noqa: E402 - the path is set above

ROWS = (1000, 100000)
WORK = 2_000_000


def best(rows: int, run: object) -> float:
    """Return the best of five runs, in nanoseconds for each row."""
    reps = max(WORK // rows, 1)
    result = float("inf")
    for _ in range(5):
        start = time.perf_counter()
        for _ in range(reps):
            run()  # type: ignore[operator]
        result = min(result, (time.perf_counter() - start) * 1e9 / (reps * rows))
    return result


def main() -> None:
    """Print the measured lines."""
    for n in ROWS:
        step = 370.0 / (n + 1)
        t = array.array("d", [275.0 + step * i for i in range(1, n + 1)])
        out = array.array("d", bytes(8 * n))
        status = array.array("i", bytes(4 * n))
        func = pyrmathsteam.saturation_pressure

        def loop(t: array.array = t, func: object = func) -> None:
            for x in t:
                func(x)  # type: ignore[operator]

        def bulk(t: array.array = t, out: array.array = out, status: array.array = status) -> None:
            pyrmathsteam.call_batch("saturation_pressure", [t], [out], status)

        sys.stdout.write(
            f"saturation_pressure {n} python_loop {best(n, loop):.1f} python_bulk {best(n, bulk):.1f}\n"
        )


main()
