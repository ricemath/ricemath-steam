# Copyright (c) 2026 Kevin J. Rice
"""Water and steam properties (IAPWS-IF97): a ctypes package over the C library."""

from ._errors import (
    InvalidInputError,
    NoValueError,
    NullPointerError,
    OutOfRangeError,
    PanicError,
    SteamError,
    UnknownError,
)
from ._functions import FUNCTIONS, Region, State
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_steam_version().decode("ascii")

globals().update(FUNCTIONS)

__all__ = [
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "OutOfRangeError",
    "PanicError",
    "Region",
    "State",
    "SteamError",
    "UnknownError",
    "__version__",
]
__all__ += list(FUNCTIONS)
