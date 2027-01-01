# Copyright (c) 2026 Kevin J. Rice
"""Select scalar precision without importing NumPy or changing the numeric backend."""

import inspect
import sys
from collections.abc import Callable
from fractions import Fraction
from functools import wraps
from typing import Protocol

from ._number_forms import FORMS


class _Float32(Protocol):
    """Structural type for a NumPy single scalar, without a NumPy dependency."""

    @property
    def dtype(self) -> object:
        """Describe the scalar's storage type."""
        ...

    def __float__(self) -> float:
        """Widen the scalar without loss."""
        ...


_Number = float | int | Fraction | _Float32


def _is_float32(value: object) -> bool:
    """Recognize only the real NumPy scalar class, if NumPy is already loaded."""
    numpy = sys.modules.get("numpy")
    kind = getattr(numpy, "float32", None)
    return kind is not None and isinstance(value, kind)


def _rounded(value: int | Fraction) -> float:
    """Round ratios once; integral values must fit in a float exactly."""
    try:
        result = float(value)
    except OverflowError as error:
        msg = "exact input is outside the finite float range"
        raise ValueError(msg) from error
    if (isinstance(value, int) or value.denominator == 1) and result != value:
        msg = "integer cannot be represented exactly by a float"
        raise ValueError(msg)
    return result


def _make(
    name: str,
    functions: dict[str, Callable[..., object]],
    *,
    single: bool = False,
) -> Callable[..., object]:
    """Generate one dispatcher while retaining its parameter names and backend."""
    params, real, f32, ratio, _integer = FORMS[name]
    public = name + ("_f32" if single else "")
    plain = functions[public]
    single_call = functions.get(name + "_f32") if f32 else None
    signature = inspect.Signature(
        [
            inspect.Parameter(
                p,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=_Number if i in real else inspect.Parameter.empty,
            )
            for i, p in enumerate(params)
        ],
        return_annotation=inspect.signature(plain).return_annotation,
    )

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        values = list(signature.bind(*args, **kwargs).args)
        numbers = [values[i] for i in real]
        if any(isinstance(v, bool) for v in numbers):
            msg = "bool is not a real number argument"
            raise TypeError(msg)
        if not single and single_call is not None and all(_is_float32(v) for v in numbers):
            return single_call(*values)
        for i in real:
            value = values[i]
            if isinstance(value, (int, Fraction)):
                if not ratio and not single:
                    msg = f"{name} has no ratio form"
                    raise TypeError(msg)
                values[i] = _rounded(value)
        # The rounded C ratio form performs this same conversion and calls the plain core.
        # Retain pyo3 when installed, and retain measured-number propagation in ctypes.
        return plain(*values)

    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


def _install(functions: dict[str, Callable[..., object]]) -> dict[str, Callable[..., object]]:
    """Wrap only existing scalar names; explicit single precision names remain available."""
    result = dict(functions)
    for name in FORMS:
        if name in functions:
            result[name] = _make(name, functions)
            if name + "_f32" in functions:
                result[name + "_f32"] = _make(name, functions, single=True)
    return result
