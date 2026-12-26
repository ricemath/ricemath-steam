# Copyright (c) 2026 Kevin J. Rice
"""Statistics of a bulk call: the `Statistics` object and the ctypes mirror of the C structures.

The library makes the statistics inside the one bulk call (count, failed rows, mean, standard
deviation, smallest and largest value with their row, counts below and above limits, histogram
bins and one summary for each group); nothing is calculated in a Python loop. The running mean
and variance use the update of Welford (1962) and the merge of two parts of Chan, Golub and
LeVeque (1983); the text of both works was not read here, so no page or equation is cited.
"""

import ctypes
import importlib
import math
from collections.abc import Sequence
from typing import TypedDict
from dataclasses import dataclass

MAX_LIMITS = 16
MAX_GROUPS = 64
_READY: set[int] = set()  # ids of the libraries that have the statistics prototypes
_U64 = ctypes.c_uint64
_U64_P = ctypes.POINTER(_U64)


class CSummary(ctypes.Structure):
    """Mirror of `rm_steam_summary`."""

    _fields_ = (
        ("size", ctypes.c_size_t),
        ("count", _U64),
        ("failed", _U64),
        ("mean", ctypes.c_double),
        ("variance", ctypes.c_double),
        ("std_dev", ctypes.c_double),
        ("has_min", ctypes.c_int32),
        ("has_max", ctypes.c_int32),
        ("min_row", _U64),
        ("min", ctypes.c_double),
        ("max_row", _U64),
        ("max", ctypes.c_double),
        ("state", _U64 * 12),
    )


class CStats(ctypes.Structure):
    """Mirror of `rm_steam_bulk_stats`; the first field is its own size."""

    _fields_ = (
        ("size", ctypes.c_size_t),
        ("column", ctypes.c_size_t),
        ("first_row", _U64),
        ("summary", CSummary),
        ("n_limits", ctypes.c_size_t),
        ("limits", ctypes.POINTER(ctypes.c_double)),
        ("below", _U64_P),
        ("at_or_above", _U64_P),
        ("bins", ctypes.c_size_t),
        ("low", ctypes.c_double),
        ("high", ctypes.c_double),
        ("bin_counts", _U64_P),
        ("hist_below", _U64),
        ("hist_above", _U64),
        ("n_groups", ctypes.c_size_t),
        ("group_ids", ctypes.POINTER(ctypes.c_uint32)),
        ("n_group_ids", ctypes.c_size_t),
        ("groups", ctypes.POINTER(CSummary)),
    )


@dataclass(frozen=True)
class Summary:
    """Count, failed rows, mean, deviation, smallest and largest value of one set of rows.

    `mean` is None when no row has a value; `variance` and `std_dev` are None with fewer than two
    values; `min` and `max` are `(row, value)` or None. No value is invented.
    """

    count: int
    failed: int
    mean: float | None
    variance: float | None
    std_dev: float | None
    min: tuple[int, float] | None
    max: tuple[int, float] | None


def _number(x: float) -> float | None:
    return None if math.isnan(x) else x


def _summary(c: CSummary) -> Summary:
    return Summary(
        count=c.count,
        failed=c.failed,
        mean=_number(c.mean),
        variance=_number(c.variance),
        std_dev=_number(c.std_dev),
        min=(c.min_row, c.min) if c.has_min else None,
        max=(c.max_row, c.max) if c.has_max else None,
    )


class Statistics:
    """The statistics of one call, with named fields and `merge`.

    Fields: `summary` (a `Summary` or None), `limits` (tuple of `(limit, below, at_or_above)`),
    `histogram` (None, or a dict with `low`, `high`, `counts`, `below`, `above`) and `groups`
    (tuple of `Summary`). `merge(other)` returns the statistics of both parts as one call over all
    their rows would give them (the last bits of the mean and deviation can differ); the shapes
    must be equal, else `ValueError`.
    """

    def __init__(self, raw: CStats, keep: tuple[object, ...], flags: tuple[bool, bool]) -> None:
        """Wrap a filled C structure; `keep` holds the arrays it points to."""
        self.raw = raw
        self.keep = keep
        self.flags = flags  # (summary wanted, histogram wanted)

    @property
    def summary(self) -> Summary | None:
        """The summary of all rows, or None when it was not asked for."""
        return _summary(self.raw.summary) if self.flags[0] else None

    @property
    def limits(self) -> tuple[tuple[float, int, int], ...]:
        """For each limit: `(limit, rows below, rows at or above)`."""
        r = self.raw
        return tuple((r.limits[k], r.below[k], r.at_or_above[k]) for k in range(r.n_limits))

    @property
    def histogram(self) -> dict[str, object] | None:
        """The histogram: `low`, `high`, `counts`, `below`, `above`; None when not asked for."""
        r = self.raw
        if not self.flags[1]:
            return None
        return {
            "low": r.low,
            "high": r.high,
            "counts": tuple(r.bin_counts[k] for k in range(r.bins)),
            "below": r.hist_below,
            "above": r.hist_above,
        }

    @property
    def groups(self) -> tuple[Summary, ...]:
        """One summary for each group number from 0."""
        r = self.raw
        return tuple(_summary(r.groups[k]) for k in range(r.n_groups))

    def merge(self, other: "Statistics") -> "Statistics":
        """Return the sum of two statistics of equal shape (limits, histogram edges, groups)."""
        c_lib = lib()
        mine = self.raw
        n_l, bins, n_g = mine.n_limits, mine.bins, mine.n_groups
        below = (_U64 * max(n_l, 1))(*[mine.below[k] for k in range(n_l)])
        above = (_U64 * max(n_l, 1))(*[mine.at_or_above[k] for k in range(n_l)])
        counts = (_U64 * max(bins, 1))(*[mine.bin_counts[k] for k in range(bins)])
        groups = (CSummary * max(n_g, 1))()
        for k in range(n_g):
            groups[k] = mine.groups[k]
        raw = CStats.from_buffer_copy(mine)
        raw.below = ctypes.cast(below, _U64_P)
        raw.at_or_above = ctypes.cast(above, _U64_P)
        raw.bin_counts = ctypes.cast(counts, _U64_P)
        raw.groups = ctypes.cast(groups, ctypes.POINTER(CSummary))
        code = c_lib.rm_steam_stats_merge(ctypes.byref(raw), ctypes.byref(other.raw))
        if code != 0:
            msg = f"statistics cannot be merged (code {code}): the shapes differ"
            raise ValueError(msg)
        keep = (below, above, counts, groups, *self.keep[4:])
        return Statistics(raw, keep, self.flags)

    def __repr__(self) -> str:
        """Show the named fields."""
        return (
            f"Statistics(summary={self.summary!r}, limits={self.limits!r}, "
            f"histogram={self.histogram!r}, groups={self.groups!r})"
        )


def lib() -> ctypes.CDLL:
    """Return the C library with the prototypes of the statistics exports."""
    found = importlib.import_module("._native", __package__).LIB
    if id(found) in _READY:
        return found
    found.rm_steam_call_batch_stats.argtypes = [
        ctypes.c_int32,
        ctypes.c_size_t,
        ctypes.POINTER(ctypes.c_void_p),
        ctypes.POINTER(ctypes.c_size_t),
        ctypes.POINTER(ctypes.c_void_p),
        ctypes.POINTER(ctypes.c_int32),
        ctypes.POINTER(CStats),
    ]
    found.rm_steam_call_batch_stats.restype = ctypes.c_int32
    found.rm_steam_stats_merge.argtypes = [ctypes.POINTER(CStats), ctypes.POINTER(CStats)]
    found.rm_steam_stats_merge.restype = ctypes.c_int32
    _READY.add(id(found))
    return found


class StatsOptions(TypedDict, total=False):
    """Keyword parameters of `call_batch` and `call_array` that ask for statistics."""

    summary: bool
    limits: Sequence[float] | None
    histogram: tuple[float, float, int] | None
    groups: Sequence[int] | None
    values: bool
    column: int
    first_row: int


def wanted(options: StatsOptions) -> bool:
    """Return True when any statistics parameter is given (or `values` is False)."""
    given = (options.get("limits"), options.get("histogram"), options.get("groups"))
    return (
        bool(options.get("summary", False))
        or any(x is not None for x in given)
        or not options.get("values", True)
    )


def build(options: StatsOptions) -> Statistics:
    """Make the C structure and its arrays from the keyword parameters (before the call)."""
    column = options.get("column", 0)
    first_row = options.get("first_row", 0)
    summary = options.get("summary", False)
    limits = options.get("limits")
    histogram = options.get("histogram")
    groups = options.get("groups")
    lim = [float(x) for x in (limits or ())]
    if len(lim) > MAX_LIMITS:
        msg = f"at most {MAX_LIMITS} limits"
        raise ValueError(msg)
    low, high, bins = (0.0, 0.0, 0) if histogram is None else histogram
    if histogram is not None and (bins < 1 or not low < high):
        msg = "histogram needs low < high and at least 1 bin"
        raise ValueError(msg)
    ids = [int(g) for g in (groups or ())]
    n_groups = (max(ids) + 1) if ids else 0
    if n_groups > MAX_GROUPS or (ids and min(ids) < 0):
        msg = f"group numbers are 0 to {MAX_GROUPS - 1}"
        raise ValueError(msg)
    c_lim = (ctypes.c_double * max(len(lim), 1))(*lim)
    below = (_U64 * max(len(lim), 1))()
    above = (_U64 * max(len(lim), 1))()
    counts = (_U64 * max(bins, 1))()
    c_ids = (ctypes.c_uint32 * max(len(ids), 1))(*ids)
    c_groups = (CSummary * max(n_groups, 1))()
    raw = CStats(
        size=ctypes.sizeof(CStats),
        column=column,
        first_row=first_row,
        n_limits=len(lim),
        limits=ctypes.cast(c_lim, ctypes.POINTER(ctypes.c_double)),
        below=ctypes.cast(below, _U64_P),
        at_or_above=ctypes.cast(above, _U64_P),
        bins=bins,
        low=float(low),
        high=float(high),
        bin_counts=ctypes.cast(counts, _U64_P),
        n_groups=n_groups,
        group_ids=ctypes.cast(c_ids, ctypes.POINTER(ctypes.c_uint32)),
        n_group_ids=len(ids),
        groups=ctypes.cast(c_groups, ctypes.POINTER(CSummary)),
    )
    keep = (below, above, counts, c_groups, c_lim, c_ids)
    return Statistics(raw, keep, (bool(summary), histogram is not None))
