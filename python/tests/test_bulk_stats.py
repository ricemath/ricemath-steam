# Copyright (c) 2026 Kevin J. Rice
"""Statistics in a bulk call from Python: equal to a second pass over the stored results."""

import array
import math
from operator import itemgetter
import struct

import pytest
from pyrmathsteam import Statistics, call_array, call_batch

pytest.importorskip("numpy")

T = [280.0 + i * 5.3 if i % 7 != 3 else -1.0 for i in range(60)]
LIMITS = [0.01, 1.0]


def bits(x: float) -> int:
    """Return the bits of a double."""
    return struct.unpack("<Q", struct.pack("<d", x))[0]


def second_pass(t: list[float]) -> tuple[list[tuple[int, float]], int]:
    """Return the good `(row, value)` pairs and the failed count from the stored results."""
    (out,), status = call_array("saturation_pressure", [t])
    good = [(i, float(out[i])) for i in range(len(t)) if status[i] == 0]
    return good, len(t) - len(good)


def test_summary_equals_second_pass_and_failed_rows_are_counted() -> None:
    """Given failed rows, when summary=True, then the summary equals a second pass."""
    good, failed = second_pass(T)
    _, _, stats = call_array("saturation_pressure", [T], summary=True)
    assert stats is not None
    s = stats.summary
    assert failed > 0
    assert (s.count, s.failed) == (len(good), failed)
    values = [v for _, v in good]
    assert math.isclose(s.mean, sum(values) / len(values), rel_tol=1e-12)
    assert s.min == min(good, key=itemgetter(1))
    assert s.max == max(good, key=itemgetter(1))


def test_values_false_makes_no_result_array_and_the_statistics_are_the_same() -> None:
    """Given values=False, when the call runs, then no result array is made and stats are equal."""
    with_values = call_array("saturation_pressure", [T], summary=True)
    only = call_array("saturation_pressure", [T], summary=True, values=False)
    assert only[0] is None
    assert with_values[0] is not None
    assert only[2] is not None
    assert with_values[2] is not None
    assert only[2].summary == with_values[2].summary
    status = array.array("i", [0] * len(T))
    stats = call_batch(
        "saturation_pressure", [array.array("d", T)], None, status, summary=True, values=False
    )
    assert stats is not None
    assert stats.summary == with_values[2].summary


def test_no_statistics_parameter_gives_the_same_return_value_and_bits() -> None:
    """Given no statistics parameter, then the return value and bits are as before."""
    outputs, status = call_array("saturation_pressure", [T])
    assert isinstance(outputs, tuple)
    assert len(outputs) == 1
    out = array.array("d", [0.0] * len(T))
    status2 = array.array("i", [0] * len(T))
    assert call_batch("saturation_pressure", [array.array("d", T)], [out], status2) is None
    assert [bits(x) for x in out] == [bits(float(x)) for x in outputs[0]]
    assert list(status2) == list(status)


def test_limits_histogram_and_groups_equal_a_second_pass() -> None:
    """Given limits, histogram and groups, when call_batch runs, then they equal a second pass."""
    good, _ = second_pass(T)
    groups = [i % 3 for i in range(len(T))]
    out = array.array("d", [0.0] * len(T))
    status = array.array("i", [0] * len(T))
    stats = call_batch(
        "saturation_pressure",
        [array.array("d", T)],
        [out],
        status,
        limits=LIMITS,
        histogram=(0.0, 10_000.0, 5),
        groups=groups,
    )
    assert stats is not None
    for limit, below, at_or_above in stats.limits:
        assert below == sum(1 for _, v in good if v < limit)
        assert at_or_above == sum(1 for _, v in good if v >= limit)
    h = stats.histogram
    assert h is not None
    counts = h["counts"]
    assert isinstance(counts, tuple)
    edges = [10_000.0 * k / 5 for k in range(6)]
    for k, count in enumerate(counts):
        assert count == sum(1 for _, v in good if edges[k] <= v < edges[k + 1])
    assert (h["below"], h["above"]) == (0, sum(1 for _, v in good if v >= 10_000.0))
    for g, summary in enumerate(stats.groups):
        mine = [v for i, v in good if groups[i] == g]
        assert summary.count == len(mine)
        assert summary.failed == sum(1 for i in range(len(T)) if groups[i] == g) - len(mine)


def test_merge_equals_one_call_and_no_value_is_invented() -> None:
    """Given two statistics, when merge runs, then it equals one call; empty gives no value."""
    kw = {"summary": True, "limits": LIMITS, "histogram": (0.0, 10_000.0, 5)}
    _, _, a = call_array("saturation_pressure", [T[:25]], **kw)
    _, _, b = call_array("saturation_pressure", [T[25:]], first_row=25, **kw)
    _, _, whole = call_array("saturation_pressure", [T], **kw)
    merged = a.merge(b)
    assert (merged.summary.count, merged.summary.failed) == (
        whole.summary.count,
        whole.summary.failed,
    )
    assert merged.summary.min == whole.summary.min
    assert merged.summary.max == whole.summary.max
    assert math.isclose(merged.summary.mean, whole.summary.mean, rel_tol=1e-9)
    assert merged.limits == whole.limits
    assert merged.histogram == whole.histogram
    bad = [-1.0, -2.0]
    _, _, none = call_array("saturation_pressure", [bad], **kw)
    assert none.summary.count == 0
    assert none.summary.failed == 2
    assert none.summary.mean is None
    assert none.summary.std_dev is None
    assert none.summary.min is None
    assert none.summary.max is None
    empty = none.merge(none)
    assert empty.summary.mean is None
    assert isinstance(empty, Statistics)
    again = a.merge(none)
    assert again.summary.count == a.summary.count
    assert again.summary.failed == a.summary.failed + 2
    with pytest.raises(ValueError, match="shapes differ"):
        a.merge(call_array("saturation_pressure", [T], summary=True)[2])
