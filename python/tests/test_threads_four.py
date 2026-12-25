# Copyright (c) 2026 Kevin J. Rice
"""Four threads run the replay rows; the GIL state does not change on import."""

import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from test_replay import load_results
from test_threads import outcome


ROOT = Path(__file__).resolve().parents[2]


def test_four_threads_equal_one_thread_bits() -> None:
    """Given the replay rows, when four threads run them, then each result has the serial bits."""
    rows, _ = load_results()
    assert rows
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        runs = [pool.submit(lambda: [outcome(row) for row in rows]) for _ in range(4)]
        for run in runs:
            assert run.result() == serial


def test_import_keeps_the_gil_off() -> None:
    """Given a GIL that is off before the import, when the package loads, then it stays off."""
    done = subprocess.run(
        [sys.executable, "python/tests/gil_probe.py"],
        cwd=ROOT,
        env=os.environ | {"PYTHONPATH": str(ROOT / "python")},
        check=False,
        timeout=30,
    )
    assert done.returncode == 0
