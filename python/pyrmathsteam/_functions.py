# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table by one factory."""

import ctypes
import inspect
from collections.abc import Callable

from . import _uncertain
from ._errors import check
from ._native import LIB, OUTPUTS, PROTOTYPES, STATE_FIELDS, Detail, StateF32, StateF64
from ._types import TABLE, Region, State


def _out_type(
    name: str,
    params: tuple[str, ...],
    cname: str,
    function: Callable[..., int],
    *,
    single: bool,
) -> type:
    """Return the C output type of a function, and set its prototype the first time."""
    if cname not in OUTPUTS:
        scalar = ctypes.c_float if single else ctypes.c_double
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
        function.argtypes = list(PROTOTYPES[cname])  # type: ignore[attr-defined]
        function.restype = ctypes.c_int32  # type: ignore[attr-defined]
    return OUTPUTS[cname]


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
    out_type = _out_type(name, params, cname, function, single=single)
    is_state = issubclass(out_type, ctypes.Structure)
    is_array = issubclass(out_type, ctypes.Array)
    result_type = tuple[float, ...] if is_array else State if is_state else float
    if name == "region_of":
        result_type = Region
    signature = inspect.Signature(
        [
            inspect.Parameter(
                p, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=float
            )
            for p in params
        ],
        return_annotation=result_type,
    )

    if is_state:
        fields: tuple[str, ...] = STATE_FIELDS
    elif is_array:
        fields = tuple(f"value{k}" for k in range(len(out_type())))
    else:
        fields = ("value",)

    def build(items: list[object]) -> object:
        return tuple(items) if is_array else items[0]

    def call(
        *args: float, **kwargs: float
    ) -> State | float | Region | tuple[float, ...]:
        values = signature.bind(*args, **kwargs).args
        out = out_type()
        detail = Detail()
        try:
            numbers = [*map(float, values)]
        except TypeError:
            if name == "region_of" or not _uncertain.has_non_number(values):
                raise
            return _uncertain.propagate(public, params, values, fields, build)  # type: ignore[return-value]
        check(function(*numbers, ctypes.byref(out), ctypes.byref(detail)), detail)
        if is_state:
            return State(**{field: getattr(out, field) for field in STATE_FIELDS})
        if isinstance(out, ctypes.Array):
            return tuple(out)
        return Region(out.value) if name == "region_of" else out.value

    call.__name__ = call.__qualname__ = public
    call.__doc__ = f"Call `{cname}` and return its result; raise a `SteamError` when its status is not 0."
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


FUNCTIONS = {
    name + suffix: _make(name, params, single=bool(suffix))
    for name, params in TABLE
    for suffix in ("", "_f32")
}
