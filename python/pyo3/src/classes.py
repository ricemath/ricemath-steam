# Copyright (c) 2026 Kevin J. Rice
"""Error classes of `pyrmathsteam._native_pyo3`, the same as the ctypes layer.

The Rust module runs this source when it is imported; it reads `KINDS` and `UnknownError`.
"""

__all__ = ["KINDS", "SteamError", "UnknownError"]
_FIELDS = ("expected", "found", "index", "expected_value", "found_value")
_KIND_NAMES = ("ok", "invalid_input", "out_of_range", "no_value")
_KIND_NAMES += ("null_pointer", "panic", "unknown_error")
_KIND_NAMES += ("invalid_std_dev", "uncertain_unsupported")


class SteamError(Exception):
    """Base class: a call gave a status other than 0."""

    def __init__(self, status: int, name: str, reason: str, values: tuple = (0,)) -> None:
        """Keep the status and the fields of the detail: `values` is `(set, expected, ...)`."""
        kind = status & 255
        numbers = (*values[1:], *(0,) * len(_FIELDS))
        fields = {
            f: v if values[0] & 1 << i else None
            for i, (f, v) in enumerate(zip(_FIELDS, numbers, strict=False))
        }
        kind_name = _KIND_NAMES[kind] if kind < len(_KIND_NAMES) else "unknown"
        vars(self).update(
            status=status,
            kind=kind,
            kind_name=kind_name,
            name=name,
            reason=reason,
            position=(status >> 8) - 1 if status >= 256 else None,
            **fields,
        )
        super().__init__(f"{kind_name}: {name}: {reason}")


class InvalidInputError(SteamError, ValueError):
    """Kind 1: the input is not valid (for example NaN)."""


class OutOfRangeError(SteamError, ValueError):
    """Kind 2: the input is outside the range of the function."""


class NoValueError(SteamError, ArithmeticError):
    """Kind 3: the numeric method gives no value."""


class NullPointerError(SteamError):
    """Kind 4: a pointer is null."""


class PanicError(SteamError):
    """Kind 5: the library had an internal error."""


class UnknownError(SteamError):
    """Kind 6, and any kind that is not known."""


KINDS = {1: InvalidInputError, 2: OutOfRangeError, 3: NoValueError}
KINDS |= {4: NullPointerError, 5: PanicError}
