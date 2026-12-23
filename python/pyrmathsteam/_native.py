# Copyright (c) 2026 Kevin J. Rice
"""Load the C library and mirror its structs and prototypes with ctypes."""

import ctypes
import os
import sys
from pathlib import Path

from ._types import LibraryNotFoundError

ENV = "RICEMATH_STEAM_LIB"
ROOT = Path(__file__).resolve().parents[2]
STATE_FIELDS = ("p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w")


class Detail(ctypes.Structure):
    """Mirror of `rm_steam_error_detail`."""

    _fields_ = (  # the order of the header
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


class StateF64(ctypes.Structure):
    """Mirror of `rm_steam_state`."""

    _fields_ = tuple((name, ctypes.c_double) for name in STATE_FIELDS)


class StateF32(ctypes.Structure):
    """Mirror of `rm_steam_state_f32`."""

    _fields_ = tuple((name, ctypes.c_float) for name in STATE_FIELDS)


# (name without prefix, number of inputs, kind of output), in the export order of capi/src/lib.rs.
EXPORTS = (
    ("region1", 2, "state"),
    ("region2", 2, "state"),
    ("region3", 2, "state"),
    ("region5", 2, "state"),
    ("state_pt", 2, "state"),
    ("saturated_liquid", 1, "state"),
    ("saturated_vapor", 1, "state"),
    ("saturation_pressure", 1, "value"),
    ("saturation_temperature", 1, "value"),
    ("b23_pressure", 1, "value"),
    ("b23_temperature", 1, "value"),
    ("surface_tension", 1, "value"),
    ("viscosity", 2, "value"),
    ("thermal_conductivity_background", 2, "value"),
    ("region_of", 2, "region"),
    ("saturation_pressure_slope", 1, "value"),
    ("saturation_temperature_slope", 1, "value"),
    ("vaporization_enthalpy", 1, "value"),
    ("region3_pt", 2, "state"),
    ("saturated_liquid_region3", 1, "state"),
    ("saturated_vapor_region3", 1, "state"),
    ("thermal_conductivity_rho_t", 2, "value"),
    ("region2_metastable", 2, "state"),
    ("dielectric_constant", 2, "value"),
    ("refractive_index", 3, "value"),
)
FIXED = ("rm_steam_error_kind", "rm_steam_error_kind_name", "rm_steam_version")


def _tables() -> tuple[dict[str, tuple[type, ...]], dict[str, type]]:
    """Build the argument kinds and the output type of every C function."""
    prototypes: dict[str, tuple[type, ...]] = {}
    outputs: dict[str, type] = {}
    for name, count, kind in EXPORTS:
        for suffix, scalar, state in (
            ("", ctypes.c_double, StateF64),
            ("_f32", ctypes.c_float, StateF32),
        ):
            out = {"state": state, "value": scalar, "region": ctypes.c_int32}[kind]
            key = f"rm_steam_{name}{suffix}"
            args = (*(scalar,) * count, ctypes.POINTER(out), ctypes.POINTER(Detail))
            prototypes[key] = args
            outputs[key] = out
    return prototypes, outputs


# Argument kinds of every C function (outputs and `detail` last) and the output type of each.
PROTOTYPES, OUTPUTS = _tables()


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    prefix = "" if sys.platform == "win32" else "lib"
    return f"{prefix}ricemath_steam_capi{suffix}"


def wheel_path() -> Path:
    """Return the path of the library in `_lib/` next to this file (an installed wheel)."""
    return Path(__file__).resolve().parent / "_lib" / library_name()


def default_path() -> Path:
    """Return the path of the release build under the repository root."""
    return ROOT / "target" / "release" / library_name()


def find() -> Path:
    """Find the C library: `RICEMATH_STEAM_LIB`, else `_lib/` of the wheel, else the release build.

    An explicit `RICEMATH_STEAM_LIB` takes precedence: a missing file there is an error.
    """
    given = os.environ.get(ENV)
    candidates = [Path(given)] if given else [wheel_path(), default_path()]
    for path in candidates:
        if path.is_file():
            return path
    msg = (
        f"C library not found: {ENV}={given!r}; wheel place {wheel_path()}; "
        f"default place {default_path()}"
    )
    raise LibraryNotFoundError(msg)


def load() -> ctypes.CDLL:
    """Load the C library from the path that `find` returns."""
    path = find()
    lib = ctypes.CDLL(str(path))
    for name, args in PROTOTYPES.items():
        function = getattr(lib, name)
        function.argtypes = list(args)
        function.restype = ctypes.c_int32
    lib.rm_steam_error_kind.argtypes = [ctypes.c_int32]
    lib.rm_steam_error_kind.restype = ctypes.c_int32
    lib.rm_steam_error_kind_name.argtypes = [ctypes.c_int32]
    lib.rm_steam_error_kind_name.restype = ctypes.c_char_p
    lib.rm_steam_version.argtypes = []
    lib.rm_steam_version.restype = ctypes.c_char_p
    return lib


LIB = load()
