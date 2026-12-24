# Copyright (c) 2026 Kevin J. Rice
"""Uncertain scalar inputs in Python: a small compatible class, offline, no uncertainty package."""

import inspect
import math
import time
import warnings

import pytest

import pyrmathsteam
from pyrmathsteam._uncertain import NearLimitWarning


class M:
    """A measured value with first-order terms: `nominal`, `std_dev`, terms per independent source."""

    def __init__(self, nominal, std_dev, terms=None):
        self.nominal = nominal
        self.terms = terms if terms is not None else {id(self): std_dev}
        self.std_dev = math.sqrt(sum(v * v for v in self.terms.values()))
        if terms is None:
            self.std_dev = std_dev

    def _combine(self, other, sign):
        o = other if isinstance(other, M) else M(other, 0.0, {})
        keys = {*self.terms, *o.terms}
        t = {k: self.terms.get(k, 0.0) + sign * o.terms.get(k, 0.0) for k in keys}
        return M(self.nominal + sign * o.nominal, 0.0, t)

    def __sub__(self, other):
        return self._combine(other, -1.0)

    def __add__(self, other):
        return self._combine(other, 1.0)

    def __radd__(self, other):
        return self._combine(other, 1.0)

    def __rmul__(self, g):
        return M(g * self.nominal, 0.0, {k: g * v for k, v in self.terms.items()})


def test_plain_is_unchanged():
    assert list(inspect.signature(pyrmathsteam.region1).parameters) == ["p", "t"]
    assert isinstance(pyrmathsteam.region1(3.0, 300.0).h, float)
    with pytest.raises(ValueError):  # the plain error of float("a"), as before
        pyrmathsteam.region1("a", 300.0)


def test_mixed_inputs_keep_nominal_and_variance():
    plain = pyrmathsteam.region1(3.0, 300.0)
    r = pyrmathsteam.region1(3.0, M(300.0, 0.5))
    assert r.h.nominal == plain.h
    assert r.h.std_dev > 0.0
    assert pyrmathsteam.region1(3.0, M(300.0, 0.0)).h.std_dev == 0.0


def test_reused_input_difference_is_zero():
    t = M(300.0, 0.5)
    a, b = pyrmathsteam.saturation_pressure(t), pyrmathsteam.saturation_pressure(t)
    assert (a - b).std_dev == 0.0


@pytest.mark.parametrize("bad", [-1.0, math.inf, math.nan])
def test_bad_std_dev_names_std_dev(bad):
    with pytest.raises(ValueError, match="std_dev"):
        pyrmathsteam.region1(3.0, M(300.0, bad))


def test_out_of_range_nominal_and_batch():
    with pytest.raises(pyrmathsteam.OutOfRangeError):
        pyrmathsteam.region1(3.0, M(5000.0, 1.0))
    with pytest.raises(TypeError, match="batch"):
        pyrmathsteam.region1([M(3.0, 0.1)], 300.0)


def test_warning_class_and_no_binding_error_near_seam():
    assert issubclass(NearLimitWarning, UserWarning)
    with warnings.catch_warnings(record=True) as seen:
        warnings.simplefilter("always")
        pyrmathsteam.saturation_pressure(M(623.15, 1.0))
    assert all(issubclass(w.category, NearLimitWarning) for w in seen)


def test_duration():
    start = time.perf_counter()
    for _ in range(100):
        pyrmathsteam.region1(3.0, M(300.0, 0.5))
    assert time.perf_counter() - start < 1.0
