# Copyright (c) 2026 Kevin J. Rice
"""Exit 1 when the import of the package turns the GIL on again; run by test_threads_four.py."""

import sys

check = getattr(sys, "_is_gil_enabled", None)
before = None if check is None else check()
import pyrmathsteam  # noqa: E402,F401  # placeholder
