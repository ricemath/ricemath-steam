# Copyright (c) 2026 Kevin J. Rice
"""Error classes of `pyrmsteam._native_pyo3`: the same as `pyrmsteam._errors` of the ctypes layer.

The Rust module runs this source when it is imported. The names, bases and fields of each class,
and the status kinds of `KINDS`, are those of `python/pyrmsteam/_errors.py`.
"""

_SET_FIELDS = (
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
)
_FIRST_POSITION_CODE = 256
_KIND_NAMES = {
    0: "ok",
    1: "invalid_input",
    2: "out_of_range",
    3: "no_value",
    4: "null_pointer",
    5: "panic",
    6: "unknown_error",
}


class SteamError(Exception):
    """Base class: a call gave a status other than 0."""

    def __init__(self, status: int, name: str, reason: str, values: tuple = (0, 0, 0, 0, 0)) -> None:
        """Keep the status and the fields of the error detail (`values` with the bits `set`)."""
        self.status = status
        self.kind = status & 255
        self.kind_name = _KIND_NAMES.get(self.kind, "unknown")
        self.name = name
        self.reason = reason
        self.position = (status >> 8) - 1 if status >= _FIRST_POSITION_CODE else None
        set_bits = values[0]
        for (bit, field), value in zip(_SET_FIELDS, values[1:], strict=False):
            setattr(self, field, value if set_bits & bit else None)
        for bit, field in _SET_FIELDS[len(values) - 1 :]:
            setattr(self, field, None if bit else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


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


KINDS = {
    1: InvalidInputError,
    2: OutOfRangeError,
    3: NoValueError,
    4: NullPointerError,
    5: PanicError,
}


def error_class(status: int) -> type:
    """Return the error class of a status code, as `check` of the ctypes layer chooses it."""
    return KINDS.get(status & 255, UnknownError)
