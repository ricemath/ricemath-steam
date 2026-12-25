# Copyright (c) 2026 Kevin J. Rice
"""Bulk call from Python: plain-call bits, no NumPy for call_batch, the extra for call_array."""

import array
import math
import struct
import sys
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor

import pyrmathsteam
import pytest
from pyrmathsteam import _bulk

T = [300.0, 450.0, float("nan"), 650.0, -5.0, 373.15, 620.0, 280.0]


def bits(x: float) -> int:
    """Return the bits of a double."""
    return struct.unpack("<Q", struct.pack("<d", x))[0]


def run_batch(
    call: Callable[..., None], name: str, t: list[float]
) -> tuple[array.array, array.array]:
    call: Callable[..., None], name: str, t: list[float]
) -> tuple[array.array, array.array]:
    """Run a saturation_pressure column through a call_batch form on array.array data."""
    out, status = array.array("d", [0.0] * len(t)), array.array("i", [-1] * len(t))
    call(name, [array.array("d", t)], [out], status)
    return out, status


def check_rows(out: array.array, status: array.array, t: list[float]) -> None:
    """Each row has the plain call bits; a bad row has NaN and a non-zero status."""
    for i, x in enumerate(t):
        try:
            want = pyrmathsteam.saturation_pressure(x)
        except pyrmathsteam.SteamError:
            assert status[i] != 0
            assert math.isnan(out[i])
        else:
            assert status[i] == 0
            assert bits(out[i]) == bits(want)


@pytest.mark.parametrize("call", [_bulk.call_batch, _bulk.call_batch_ctypes])
def test_call_batch_array_data_equals_plain_call(call: Callable[..., None]) -> None:
    """Given array.array data, when call_batch runs, then rows equal the plain call."""
    out, status = run_batch(call, "saturation_pressure", T)
    check_rows(out, status, T)
    assert any(s != 0 for s in status)


def test_call_batch_needs_no_numpy(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no NumPy, when call_batch runs on array.array data, then it works."""
    monkeypatch.setitem(sys.modules, "numpy", None)
    out, status = run_batch(_bulk.call_batch, "saturation_pressure", T)
    check_rows(out, status, T)


def test_call_array_without_numpy_names_the_extra(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no NumPy, when call_array runs, then ImportError names the extra."""
    monkeypatch.setitem(sys.modules, "numpy", None)
    with pytest.raises(ImportError, match=r"pyrmathsteam\[numpy\]"):
        _bulk.call_array("saturation_pressure", [T])


def test_call_array_list_and_numpy_equal() -> None:
    """Given a list and a NumPy array of the same data, then arrays and status are the same."""
    numpy = pytest.importorskip("numpy")
    first = _bulk.call_array("saturation_pressure", [T])
    second = _bulk.call_array("saturation_pressure", [numpy.array(T)])
    assert first[1].tolist() == second[1].tolist()
    assert [bits(x) for x in first[0][0]] == [bits(x) for x in second[0][0]]
    check_rows(first[0][0], first[1], T)


def test_call_array_pandas_column_equal() -> None:
    """Given a pandas column, then the arrays equal those of the list."""
    pandas = pytest.importorskip("pandas")
    first = _bulk.call_array("saturation_pressure", [T])
    second = _bulk.call_array("saturation_pressure", [pandas.Series(T)])
    assert [bits(x) for x in first[0][0]] == [bits(x) for x in second[0][0]]


def test_four_threads_equal_one_call() -> None:
    """Given the rows cut into four parts on four threads, then the join equals one call."""
    t = [280.0 + 3.0 * i for i in range(64)]
    whole, whole_status = run_batch(_bulk.call_batch, "saturation_pressure", t)
    with ThreadPoolExecutor(max_workers=4) as pool:
        parts = list(
            pool.map(
                lambda k: run_batch(
                    _bulk.call_batch, "saturation_pressure", t[16 * k : 16 * k + 16]
                ),
                range(4),
            )
        )
    joined = [x for out, _ in parts for x in out]
    assert [bits(x) for x in joined] == [bits(x) for x in whole]
    assert [s for _, st in parts for s in st] == list(whole_status)


def test_call_errors_raise_before_a_write() -> None:
    """Given an unknown function or other lengths, then ValueError and nothing is written."""
    out, status = array.array("d", [7.0] * 3), array.array("i", [-1] * 3)
    with pytest.raises(ValueError, match="unknown"):
        _bulk.call_batch("nope", [array.array("d", T[:3])], [out], status)
    with pytest.raises(ValueError, match="length"):
        _bulk.call_batch("saturation_pressure", [array.array("d", T[:2])], [out], status)
    assert list(out) == [7.0] * 3
    assert list(status) == [-1] * 3
