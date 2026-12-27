# Copyright (c) 2026 Kevin J. Rice
"""State pairs, the property-by-name call and the ionization constant (ctypes layer only)."""

import ctypes
import inspect
import math
from collections.abc import Callable

from ._errors import check
from ._native import LIB, Detail, StateF32, StateF64, WholeStateF32, WholeStateF64
from ._types import Phase, Region, State, SteamState

_STATE_PAIRS = (
    ("state_px", ("p", "x")),
    ("state_tx", ("t", "x")),
    ("state_tv", ("t", "v")),
    ("state_trho", ("t", "rho")),
    ("state_pv", ("p", "v")),
    ("state_hs", ("h", "s")),
    ("state_ts", ("t", "s")),
)
_VALUES = (
    ("ionization_pkw", 2),
    ("ionization_pkw_pt", 2),
    ("ionization_pkw_saturated_liquid", 1),
    ("neutral_ph", 2),
)
_FIELDS = ("p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w")


def _bind(cname: str, args: list[type]) -> Callable[..., int]:
    """Set the prototype of one C function and return it."""
    function = getattr(LIB, cname)
    function.argtypes = args
    function.restype = ctypes.c_int32
    return function  # type: ignore[no-any-return]


def _state_function(name: str, count: int, *, single: bool) -> Callable[..., State]:
    """Make a function from `count` numbers to a `State`."""
    scalar = ctypes.c_float if single else ctypes.c_double
    out_type = StateF32 if single else StateF64
    public = name + ("_f32" if single else "")
    function = _bind(
        f"rm_steam_{public}",
        [*(scalar,) * count, ctypes.POINTER(out_type), ctypes.POINTER(Detail)],
    )

    def call(*args: float) -> State:
        out, detail = out_type(), Detail()
        check(function(*map(float, args), ctypes.byref(out), ctypes.byref(detail)), detail)
        return State(**{field: getattr(out, field) for field in _FIELDS})

    call.__name__ = public
    return call


def _value_function(name: str, count: int, *, single: bool) -> Callable[..., float]:
    """Make a function from `count` numbers to one number."""
    scalar = ctypes.c_float if single else ctypes.c_double
    public = name + ("_f32" if single else "")
    function = _bind(
        f"rm_steam_{public}",
        [*(scalar,) * count, ctypes.POINTER(scalar), ctypes.POINTER(Detail)],
    )

    def call(*args: float) -> float:
        out, detail = scalar(), Detail()
        check(function(*map(float, args), ctypes.byref(out), ctypes.byref(detail)), detail)
        return float(out.value)

    call.__name__ = public
    return call


def _pressures_function(*, single: bool) -> Callable[[float, float], tuple[float, ...]]:
    """Make `pressures_ts`: one or two pressures (MPa) at (t, s)."""
    scalar = ctypes.c_float if single else ctypes.c_double
    public = "pressures_ts" + ("_f32" if single else "")
    function = _bind(
        f"rm_steam_{public}",
        [scalar, scalar, ctypes.POINTER(scalar * 2), ctypes.POINTER(Detail)],
    )

    def call(t: float, s: float) -> tuple[float, ...]:
        out, detail = (scalar * 2)(), Detail()
        check(
            function(t, s, ctypes.byref(out), ctypes.byref(detail)),
            detail,
        )
        return tuple(v for v in out if not math.isnan(v))  # drop the NaN of one root

    call.__name__ = public
    return call


def _property_function(*, single: bool) -> Callable[..., float]:
    """Make `property_code`: the property `output` (integer code) from two inputs."""
    scalar = ctypes.c_float if single else ctypes.c_double
    public = "property_code" + ("_f32" if single else "")
    i32 = ctypes.c_int32
    function = _bind(
        f"rm_steam_{public.replace('_code', '')}",
        [i32, i32, scalar, i32, scalar, ctypes.POINTER(scalar), ctypes.POINTER(Detail)],
    )

    def call(output: int, input1: int, value1: float, input2: int, value2: float) -> float:
        out, detail = scalar(), Detail()
        status = function(
            output, input1, value1, input2, value2,
            ctypes.byref(out), ctypes.byref(detail),
        )  # fmt: skip
        check(status, detail)
        return float(out.value)

    call.__name__ = public
    return call


def _property_text_function(*, single: bool) -> Callable[..., float]:
    """Make `property_text`: the same call with the names as text."""
    scalar = ctypes.c_float if single else ctypes.c_double
    public = "property_text" + ("_f32" if single else "")
    text = ctypes.c_char_p
    function = _bind(
        f"rm_steam_{public}",
        [
            text,
            text,
            scalar,
            text,
            scalar,
            ctypes.POINTER(scalar),
            ctypes.POINTER(Detail),
        ],
    )

    def call(output: str, input1: str, value1: float, input2: str, value2: float) -> float:
        out, detail = scalar(), Detail()
        status = function(
            output.encode(), input1.encode(), value1, input2.encode(), value2,
            ctypes.byref(out), ctypes.byref(detail),
        )  # fmt: skip
        check(status, detail)
        return float(out.value)

    call.__name__ = public
    return call


def _optional(record: ctypes.Structure, name: str) -> float | None:
    """Return the field `name` of a whole-state record, or None when its flag is zero."""
    return float(getattr(record, name)) if getattr(record, "has_" + name) else None


def _steam_state_function(*, single: bool) -> Callable[..., SteamState]:
    """Make `steam_state`: all properties at (p, t) with the phase, in one record."""
    scalar = ctypes.c_float if single else ctypes.c_double
    out_type = WholeStateF32 if single else WholeStateF64
    public = "steam_state" + ("_f32" if single else "")
    function = _bind(
        f"rm_steam_{public}",
        [scalar, scalar, ctypes.POINTER(out_type), ctypes.POINTER(Detail)],
    )

    def call(p: float, t: float) -> SteamState:
        out, detail = out_type(), Detail()
        check(function(p, t, ctypes.byref(out), ctypes.byref(detail)), detail)

        return SteamState(
            phase=Phase(out.phase),
            region=Region(out.region),
            state=State(**{field: getattr(out.state, field) for field in _FIELDS}),
            saturation_temperature=_optional(out, "saturation_temperature"),
            saturation_pressure=_optional(out, "saturation_pressure"),
            difference_to_saturation=_optional(out, "difference_to_saturation"),
            viscosity=float(out.viscosity),
            thermal_conductivity=_optional(out, "thermal_conductivity"),
        )

    call.__name__ = public
    return call


PAIR_FUNCTIONS: dict[str, Callable[..., object]] = {}
for _single in (False, True):
    _tag = "_f32" if _single else ""
    for _name, _params in _STATE_PAIRS:
        PAIR_FUNCTIONS[_name + _tag] = _state_function(_name, len(_params), single=_single)
    for _name, _count in _VALUES:
        PAIR_FUNCTIONS[_name + _tag] = _value_function(_name, _count, single=_single)
    PAIR_FUNCTIONS["pressures_ts" + _tag] = _pressures_function(single=_single)
    PAIR_FUNCTIONS["property_code" + _tag] = _property_function(single=_single)
    PAIR_FUNCTIONS["property_text" + _tag] = _property_text_function(single=_single)
    PAIR_FUNCTIONS["steam_state" + _tag] = _steam_state_function(single=_single)


_NAMES = dict(_STATE_PAIRS) | {
    "ionization_pkw": ("t", "rho"),
    "ionization_pkw_pt": ("p", "t"),
    "ionization_pkw_saturated_liquid": ("t",),
    "neutral_ph": ("p", "t"),
    "pressures_ts": ("t", "s"),
    "property_code": ("output", "input1", "value1", "input2", "value2"),
    "property_text": ("output", "input1", "value1", "input2", "value2"),
    "steam_state": ("p", "t"),
}
for _key, _function in PAIR_FUNCTIONS.items():
    vars(_function)["__signature__"] = inspect.Signature(
        [
            inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD)
            for n in _NAMES[_key.removesuffix("_f32")]
        ]
    )
