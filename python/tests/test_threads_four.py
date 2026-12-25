# Copyright (c) 2026 Kevin J. Rice
"""Four threads run the replay rows; the GIL state does not change on import."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import load_results
from test_threads import outcome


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
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = None if check is None else check()\n"
        "import pyrmathsteam\n"
        "after = None if check is None else sys._is_gil_enabled()\n"
        "assert not (before is False and after is not False), (before, after)\n"
    )
    done = subprocess.run([sys.executable, "-X", "gil=0", "-c", code], check=False)
    assert done.returncode == 0
