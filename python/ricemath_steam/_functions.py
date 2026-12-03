# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table by one factory."""

import ctypes
import dataclasses
import enum
import inspect
from collections.abc import Callable

from ._errors import check
from ._native import LIB, OUTPUTS, PROTOTYPES, STATE_FIELDS, Detail, StateF32, StateF64


@dataclasses.dataclass(frozen=True)
class State:
    """A state: pressure, temperature, density, volume, energies, entropy, heats, sound speed."""

    p: float
    t: float
    rho: float
    v: float
    u: float
    h: float
    s: float
    cp: float
    cv: float
    w: float


class Region(enum.IntEnum):
    """Region codes of the C library."""

    LIQUID = 1
    STEAM = 2
    DENSE_FLUID = 3
    HIGH_TEMPERATURE_STEAM = 5


# (name, parameter names in C order); each name also exists with the suffix `_f32`.
TABLE = (
    ("b23_pressure", ("t",)),
    ("b23_temperature", ("p",)),
    ("thermal_conductivity_background", ("rho", "t")),
    ("region1", ("p", "t")),
    ("region2", ("p", "t")),
    ("saturation_pressure", ("t",)),
    ("saturation_pressure_slope", ("t",)),
    ("saturation_temperature_slope", ("p",)),
    ("vaporization_enthalpy", ("t",)),
    ("saturation_temperature", ("p",)),
    ("region3", ("rho", "t")),
    ("region3_pt", ("p", "t")),
    ("saturated_liquid_region3", ("t",)),
    ("saturated_vapor_region3", ("t",)),
    ("region5", ("p", "t")),
    ("region5_thermal_coefficients", ("p", "t")),
    ("region5_ph", ("p", "h")),
    ("region5_ps", ("p", "s")),
    ("region_of", ("p", "t")),
    ("state_pt", ("p", "t")),
    ("saturated_liquid", ("t",)),
    ("saturated_vapor", ("t",)),
    ("state_ph", ("p", "h")),
    ("state_ps", ("p", "s")),
    ("thermal_coefficients_pt", ("p", "t")),
    ("quality_ph", ("p", "h")),
    ("quality_ps", ("p", "s")),
    ("wet_properties_px", ("p", "x")),
    ("surface_tension", ("t",)),
    ("viscosity", ("rho", "t")),
)


def _make(
    name: str,
    params: tuple[str, ...],
    *,
    single: bool,
) -> Callable[..., State | float | Region | tuple[float, ...]]:
    """Make the Python function of one C function (`single`: the `_f32` twin)."""
    public = name + ("_f32" if single else "")
    cname = f"rm_steam_{public}"
    function = getattr(LIB, cname)
    scalar = ctypes.c_float if single else ctypes.c_double
    if cname not in OUTPUTS:
        out_type = {
            "region5_thermal_coefficients": scalar * 3,
            "thermal_coefficients_pt": scalar * 3,
            "wet_properties_px": scalar * 4,
            "quality_ph": scalar,
            "quality_ps": scalar,
        }.get(name, StateF32 if single else StateF64)
        OUTPUTS[cname] = out_type
        PROTOTYPES[cname] = (
            *(scalar,) * len(params),
            ctypes.POINTER(out_type),
            ctypes.POINTER(Detail),
        )
        function.argtypes = list(PROTOTYPES[cname])
        function.restype = ctypes.c_int32
    out_type = OUTPUTS[cname]
    is_state = issubclass(out_type, ctypes.Structure)
    result_type = State if is_state else float
    if issubclass(out_type, ctypes.Array):
        result_type = tuple[float, ...]
    elif name == "region_of":
        result_type = Region
    signature = inspect.Signature(
        [
            inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
            for p in params
        ],
        return_annotation=result_type,
    )

    def call(*args: float, **kwargs: float) -> State | float | Region | tuple[float, ...]:
        values = signature.bind(*args, **kwargs).args
        out = out_type()
        detail = Detail()
        check(function(*map(float, values), ctypes.byref(out), ctypes.byref(detail)), detail)
        if is_state:
            return State(**{field: getattr(out, field) for field in STATE_FIELDS})
        if isinstance(out, ctypes.Array):
            return tuple(out)
        return Region(out.value) if name == "region_of" else out.value

    call.__name__ = call.__qualname__ = public
    call.__doc__ = (
        f"Call `{cname}` and return its result; raise a `SteamError` when its status is not 0."
    )
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


FUNCTIONS = {
    name + suffix: _make(name, params, single=bool(suffix))
    for name, params in TABLE
    for suffix in ("", "_f32")
}
