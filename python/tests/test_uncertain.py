# Copyright (c) 2026 Kevin J. Rice
"""Uncertain scalar inputs in Python: a small compatible class, offline, no uncertainty package."""

from __future__ import annotations

import inspect
import math
import time
import warnings
from typing import Any

import pytest

import pyrmathsteam as _pyrmathsteam
from pyrmathsteam._uncertain import NearLimitWarning

steam: Any = _pyrmathsteam


class M:
    """A measured value with first-order terms per independent source."""

    def __init__(
        self, nominal: float, std_dev: float, terms: dict[int, float] | None = None
    ) -> None:
        """Store the nominal value and the terms."""
        self.nominal = nominal
        self.terms = terms if terms is not None else {id(self): std_dev}
        self.std_dev = math.sqrt(sum(v * v for v in self.terms.values()))
        if terms is None:
            self.std_dev = std_dev

    def _combine(self, other: M | float, sign: float) -> M:
        o = other if isinstance(other, M) else M(other, 0.0, {})
        keys = {*self.terms, *o.terms}
        t = {k: self.terms.get(k, 0.0) + sign * o.terms.get(k, 0.0) for k in keys}
        return M(self.nominal + sign * o.nominal, 0.0, t)

    def __sub__(self, other: M | float) -> M:
        """Subtract."""
        return self._combine(other, -1.0)

    def __add__(self, other: M | float) -> M:
        """Add."""
        return self._combine(other, 1.0)

    def __radd__(self, other: M | float) -> M:
        """Add, reflected."""
        return self._combine(other, 1.0)

    def __rmul__(self, g: float) -> M:
        """Scale."""
        return M(g * self.nominal, 0.0, {k: g * v for k, v in self.terms.items()})


def test_plain_is_unchanged() -> None:
    """Plain calls keep signature, type and error."""
    assert list(inspect.signature(steam.region1).parameters) == ["p", "t"]
    assert isinstance(steam.region1(3.0, 300.0).h, float)
    with pytest.raises(ValueError, match="could not convert"):
        steam.region1("a", 300.0)


def test_mixed_inputs_keep_nominal_and_variance() -> None:
    """Mixed inputs keep the plain nominal bits."""
    plain = steam.region1(3.0, 300.0)
    r = steam.region1(3.0, M(300.0, 0.5))
    assert r.h.nominal == plain.h
    assert r.h.std_dev > 0.0
    assert steam.region1(3.0, M(300.0, 0.0)).h.std_dev == 0.0


def test_reused_input_difference_is_zero() -> None:
    """A reused input gives a zero-deviation difference."""
    t = M(300.0, 0.5)
    a, b = steam.saturation_pressure(t), steam.saturation_pressure(t)
    assert (a - b).std_dev == 0.0


@pytest.mark.parametrize("bad", [-1.0, math.inf, math.nan])
def test_bad_std_dev_names_std_dev(bad: float) -> None:
    """A bad std_dev raises an error naming std_dev."""
    with pytest.raises(ValueError, match="std_dev"):
        steam.region1(3.0, M(300.0, bad))


def test_out_of_range_nominal_and_batch() -> None:
    """Out-of-range nominals and batch elements are rejected."""
    with pytest.raises(steam.OutOfRangeError):
        steam.region1(3.0, M(5000.0, 1.0))
    with pytest.raises(TypeError, match="batch"):
        steam.region1([M(3.0, 0.1)], 300.0)


def test_warning_class_and_no_binding_error_near_seam() -> None:
    """Near-limit warnings are UserWarnings."""
    assert issubclass(NearLimitWarning, UserWarning)
    with warnings.catch_warnings(record=True) as seen:
        warnings.simplefilter("always")
        steam.saturation_pressure(M(623.15, 1.0))
    assert all(issubclass(w.category, NearLimitWarning) for w in seen)


def test_duration() -> None:
    """The test runs fast."""
    start = time.perf_counter()
    for _ in range(100):
        steam.region1(3.0, M(300.0, 0.5))
    assert time.perf_counter() - start < 1.0
