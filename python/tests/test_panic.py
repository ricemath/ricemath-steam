# Copyright (c) 2026 Kevin J. Rice
"""Finding F15 (D5.5): the panic status of the C library reaches Python as PanicError."""

import ctypes
import types

import pytest
import ricemath_steam as steam
from ricemath_steam import _functions, _native

# The C library writes this reason when its catch_unwind wrapper catches a panic (capi/src/lib.rs).
PANIC_REASON = b"the library had an internal error"
# RM_STEAM_PANIC of capi/include: the status of a caught panic.
RM_STEAM_PANIC = 5


def _panicking_entry(single: bool) -> object:
    """Make a C-callable stand-in of `rm_steam_region1` that returns as a caught panic does."""
    scalar = ctypes.c_float if single else ctypes.c_double
    state = _native.StateF32 if single else _native.StateF64
    prototype = ctypes.CFUNCTYPE(
        ctypes.c_int32,
        scalar,
        scalar,
        ctypes.POINTER(state),
        ctypes.POINTER(_native.Detail),
    )

    def entry(_p: float, _t: float, _out: object, detail: object) -> int:
        found = detail.contents  # type: ignore[attr-defined]
        found.code = RM_STEAM_PANIC
        found.reason = PANIC_REASON
        return RM_STEAM_PANIC

    return prototype(entry)


@pytest.mark.parametrize("single", [False, True])
def test_panic_status_raises_panic_error(monkeypatch: pytest.MonkeyPatch, single: bool) -> None:
    """Given a caught panic in a wrapped call, when the binding checks its status, then PanicError."""
    suffix = "_f32" if single else ""
    entry = _panicking_entry(single)
    monkeypatch.setattr(
        _functions, "LIB", types.SimpleNamespace(**{f"rm_steam_region1{suffix}": entry})
    )
    region1 = _functions._make("region1", ("p", "t"), single=single)
    with pytest.raises(steam.PanicError) as caught:
        region1(3.0, 300.0)
    assert caught.value.status == 5
    assert caught.value.kind == 5
    assert caught.value.kind_name == "panic"
    assert caught.value.reason == PANIC_REASON.decode("ascii")
    assert caught.value.position is None
    assert isinstance(caught.value, steam.SteamError)


def test_c_library_names_the_panic_code() -> None:
    """Given status 5, when the C library classifies it, then its kind is 5 and named panic."""
    assert _native.LIB.rm_steam_error_kind(5) == 5
    assert _native.LIB.rm_steam_error_kind_name(5) == b"panic"
