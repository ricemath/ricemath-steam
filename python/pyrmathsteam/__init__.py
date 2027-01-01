# Copyright (c) 2026 Kevin J. Rice
"""Water and steam properties (IAPWS-IF97).

The compiled pyo3 module `_native_pyo3` is used when it is present; else the ctypes layer over the
C library. Both give the same public names, signatures, results and error classes.
"""

import importlib

from ._bulk import call_array, call_batch
from ._bulk_stats import Statistics, Summary
from ._numbers import _install
from ._types import NAMES, LibraryNotFoundError, Phase, Region, State, SteamState

_ERRORS = (
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "OutOfRangeError",
    "PanicError",
    "SteamError",
    "UnknownError",
)

try:
    _impl = importlib.import_module("._native_pyo3", __name__)
except ImportError:
    _impl = None

_BACKEND = "pyo3" if _impl is not None else "ctypes"

if _impl is not None:
    __version__ = _impl.__version__
    FUNCTIONS = {name: getattr(_impl, name) for name in NAMES}
    _error_module = _impl
else:
    _functions = importlib.import_module("._functions", __name__)
    _error_module = importlib.import_module("._errors", __name__)
    __version__ = _error_module.LIB.rm_steam_version().decode("ascii")
    FUNCTIONS = _functions.FUNCTIONS

globals().update({name: getattr(_error_module, name) for name in _ERRORS})
globals().update(FUNCTIONS)

try:  # these functions need the C library, also when the pyo3 module is present
    PAIR_FUNCTIONS = importlib.import_module("._pairs", __name__).PAIR_FUNCTIONS
except (ImportError, OSError):
    PAIR_FUNCTIONS = {}
FUNCTIONS = _install({**FUNCTIONS, **PAIR_FUNCTIONS})
globals().update(FUNCTIONS)

__all__ = [
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "OutOfRangeError",
    "PanicError",
    "Phase",
    "Region",
    "State",
    "Statistics",
    "SteamError",
    "SteamState",
    "Summary",
    "UnknownError",
    "__version__",
    "call_array",
    "call_batch",
]
__all__ += list({**FUNCTIONS, **PAIR_FUNCTIONS})
