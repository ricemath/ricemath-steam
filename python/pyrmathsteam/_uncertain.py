# Copyright (c) 2026 Kevin J. Rice
"""Uncertain scalar inputs: duck-typed measured objects and the C `_propagate` entry points.

A measured object has `nominal` and `std_dev`. No uncertainty package is imported. The module is
used only after the plain path meets a value that is not a number.
"""

import ctypes
import dataclasses
import math
import warnings
from collections.abc import Callable, Sequence
from itertools import chain
from typing import cast

from ._errors import check
from ._native import LIB, STATE_FIELDS, Detail
from ._types import State

_KIND_NEAR_LIMIT = 1
_KIND_UNAVAILABLE = 2
_INVALID_STD_DEV = 7


class NearLimitWarning(UserWarning):
    """An input is near a limit, a corner or a jump of the function."""


@dataclasses.dataclass(frozen=True)
class UncertainState(State):
    """A `State` whose fields are uncertain; an unavailable field is None, the reason is kept."""

    unavailable: dict[str, str] = dataclasses.field(default_factory=dict)

    def __post_init__(self) -> None:
        for field in self.unavailable:
            if getattr(self, field, None) is not None:
                msg = f"{field} is listed as unavailable but has a value"
                raise ValueError(msg)


def _cname(public: str) -> str:
    """Return the C name of the propagate function of a public name (`_f32` goes last)."""
    base, single, _ = public.partition("_f32")
    return f"rm_steam_{base}_propagate" + ("_f32" if single else "")


def _is_number(value: object) -> bool:
    return isinstance(value, (int, float))


def _is_measured(value: object) -> bool:
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _std_dev_of(name: str, value: object) -> float:
    std_dev = value.std_dev  # type: ignore[attr-defined]
    try:
        std_dev = float(std_dev)
    except (TypeError, ValueError):
        msg = f"std_dev of {name} is not a number"
        raise TypeError(msg) from None
    if not math.isfinite(std_dev) or std_dev < 0.0:
        msg = f"std_dev of {name} is negative, infinite or NaN: {std_dev!r}"
        raise ValueError(msg)
    return std_dev


def _covariance(a: object, b: object) -> float | None:
    """Return the covariance of two measured objects when they can give it, else None."""
    function = cast("Callable[[object], float] | None", getattr(a, "covariance", None))
    if callable(function):
        try:
            return float(function(b))
        except (TypeError, ValueError):
            return None
    return None


def _correlation(
    names: Sequence[str], inputs: Sequence[object], stds: Sequence[float]
) -> list[float] | None:
    """Return the n*n correlation matrix, or None for the identity."""
    n = len(inputs)
    matrix = [[1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]
    found = False
    for i in range(n):
        for j in range(i + 1, n):
            a, b = inputs[i], inputs[j]
            if not (_is_measured(a) and _is_measured(b)) or 0.0 in (stds[i], stds[j]):
                continue
            if a is b:
                rho = 1.0
            else:
                cov = _covariance(a, b)
                if cov is None:
                    continue
                rho = cov / (stds[i] * stds[j])
                if not math.isfinite(rho):
                    msg = f"covariance of {names[i]} and {names[j]} is not finite"
                    raise ValueError(msg)
            if rho != 0.0:
                matrix[i][j] = matrix[j][i] = rho
                found = True
    return list(chain.from_iterable(matrix)) if found else None


def _reject(name: str, value: object) -> None:
    if _is_number(value) or _is_measured(value):
        return
    if isinstance(value, (list, tuple, set, dict, bytes, str)) or hasattr(
        value, "shape"
    ):
        msg = (
            f"{name}: batch arrays are not supported with uncertain elements; "
            f"pass one scalar per call (got {type(value).__name__})"
        )
    else:
        msg = f"{name}: expected a number or a measured object with nominal and std_dev, got {type(value).__name__}"
    raise TypeError(msg)


def has_non_number(values: Sequence[object]) -> bool:
    """Return True when a value is not an int or a float."""
    return not all(_is_number(v) for v in values)


def propagate(
    public: str,
    params: tuple[str, ...],
    values: Sequence[object],
    fields: Sequence[str],
    build: Callable[[list[object]], object],
) -> object:
    """Propagate measured `values` through the C function `public` and build the result."""
    n = len(params)
    nominals: list[float] = []
    stds: list[float] = []
    for name, value in zip(params, values, strict=True):
        _reject(name, value)
        if _is_measured(value):
            nominals.append(float(value.nominal))  # type: ignore[attr-defined]
            stds.append(_std_dev_of(name, value))
        else:
            nominals.append(float(value))  # type: ignore[arg-type]
            stds.append(0.0)
    corr = _correlation(params, values, stds)
    m = len(fields)
    function = getattr(LIB, _cname(public))
    function.restype = ctypes.c_int32
    dbl = ctypes.c_double
    function.argtypes = [
        ctypes.POINTER(dbl), ctypes.POINTER(dbl), ctypes.POINTER(dbl), ctypes.POINTER(dbl),
        ctypes.POINTER(dbl), ctypes.POINTER(ctypes.c_int32), ctypes.POINTER(dbl),
        ctypes.POINTER(Detail),
    ]  # fmt: skip
    in_value = (dbl * n)(*nominals)
    in_std = (dbl * n)(*stds)
    in_corr = (dbl * (n * n))(*corr) if corr is not None else None
    out_value = (dbl * m)()
    out_std = (dbl * m)()
    out_note = (ctypes.c_int32 * m)()
    out_grad = (dbl * (m * n))()
    detail = Detail()
    code = function(
        in_value,
        in_std,
        in_corr,
        out_value,
        out_std,
        out_note,
        out_grad,
        ctypes.byref(detail),
    )
    if code:
        if code & 255 == _INVALID_STD_DEV:
            position = (code >> 8) - 1
            where = params[position] if 0 <= position < n else detail.field.decode()
            msg = f"std_dev of {where} is negative, infinite or NaN"
            raise ValueError(msg)
        check(code, detail)
    results: list[object] = []
    reasons: dict[str, str] = {}
    for k, field in enumerate(fields):
        note = out_note[k]
        kind = note & 255
        position = (note >> 8) - 1
        named = params[position] if 0 <= position < n else None
        if kind == _KIND_UNAVAILABLE:
            reasons[field] = LIB_note_text(note)
            results.append(None)
            continue
        if kind == _KIND_NEAR_LIMIT:
            suffix = f" (input {named})" if named else ""
            warnings.warn(
                f"{public}.{field}: {LIB_note_text(note)}{suffix}",
                NearLimitWarning,
                stacklevel=4,
            )
        total: object = out_value[k]
        for i, x in enumerate(values):
            g = out_grad[k * n + i]
            if _is_measured(x) and g != 0.0:
                total = total + g * (x - x.nominal)  # type: ignore[operator, attr-defined]
        results.append(total)
    return build_result(results, reasons, fields, build)


def LIB_note_text(note: int) -> str:  # noqa-free name kept for clarity of the C call
    """Return the static C text of a note."""
    LIB.rm_steam_note_text.restype = ctypes.c_char_p
    LIB.rm_steam_note_text.argtypes = [ctypes.c_int32]
    text = LIB.rm_steam_note_text(note)
    return text.decode("utf-8", "replace") if text else ""


def build_result(
    results: list[object],
    reasons: dict[str, str],
    fields: Sequence[str],
    build: Callable[[list[object]], object],
) -> object:
    """Build the return value: a state, a tuple or a scalar."""
    if tuple(fields) == STATE_FIELDS:
        return UncertainState(
            **cast("dict[str, object]", dict(zip(fields, results, strict=True))),
            unavailable=reasons,
        )
    if reasons and len(results) == 1:
        warnings.warn(
            f"unavailable: {next(iter(reasons.values()))}",
            NearLimitWarning,
            stacklevel=4,
        )
    return build(results)
