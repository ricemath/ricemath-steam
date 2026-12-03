# Copyright (c) 2026 Kevin J. Rice
"""Errors of the C library: one class per kind of status code."""

from ._native import LIB, Detail

_SET_FIELDS = (
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
)
_FIRST_POSITION_CODE = 256


class SteamError(Exception):
    """Base class: a C call returned a status other than 0."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Keep the status and the fields of the detail struct of the call."""
        self.status = status
        self.kind = LIB.rm_steam_error_kind(status)
        self.kind_name = LIB.rm_steam_error_kind_name(status).decode("ascii")
        self.name = detail.field.decode("utf-8", "replace")
        self.reason = detail.reason.decode("utf-8", "replace")
        self.position = (status >> 8) - 1 if status >= _FIRST_POSITION_CODE else None
        for bit, field in _SET_FIELDS:
            setattr(self, field, getattr(detail, field) if detail.set & bit else None)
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


def check(code: int, detail: Detail) -> None:
    """Raise the error class of a status code; do nothing for 0."""
    if code:
        raise KINDS.get(code & 255, UnknownError)(code, detail)
