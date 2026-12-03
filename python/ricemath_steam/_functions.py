# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table by one factory."""

import ctypes
import dataclasses
import enum
import inspect
from collections.abc import Callable

from ._errors import check
from ._native import LIB, OUTPUTS, STATE_FIELDS, Detail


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
)


def _make(name: str, params: tuple[str, ...], *, single: bool) -> Callable[..., State | float]:
    """Make the Python function of one C function (`single`: the `_f32` twin)."""
    public = name + ("_f32" if single else "")
    cname = f"rm_steam_{public}"
    function = getattr(LIB, cname)
    out_type = OUTPUTS[cname]
    is_state = issubclass(out_type, ctypes.Structure)
    signature = inspect.Signature(
        [
            inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
            for p in params
        ],
        return_annotation=State if is_state else float,
    )

    def call(*args: float, **kwargs: float) -> State | float:
        values = signature.bind(*args, **kwargs).args
        out = out_type()
        detail = Detail()
        check(function(*map(float, values), ctypes.byref(out), ctypes.byref(detail)), detail)
        if is_state:
            return State(**{field: getattr(out, field) for field in STATE_FIELDS})
        return out.value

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
