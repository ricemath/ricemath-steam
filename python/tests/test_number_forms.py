# Copyright (c) 2026 Kevin J. Rice
"""Given exact or single inputs, dispatch preserves values and rejects silent loss."""

from fractions import Fraction

import pyrmathsteam as steam
import pytest


def test_integer_cannot_silently_round() -> None:
    """Given 2^53 + 1, when used alone or beside a float, then conversion fails."""
    for call in (
        lambda: steam.b23_pressure(2**53 + 1),
        lambda: steam.region1(2**53 + 1, 300.0),
        lambda: steam.b23_pressure(Fraction(2**53 + 1)),
    ):
        with pytest.raises(ValueError, match="exact"):
            call()


def test_bool_is_not_a_real_argument() -> None:
    """Given bool, when passed as a real argument, then it is refused."""
    with pytest.raises(TypeError, match="bool"):
        steam.region1(p=True, t=300.0)


def test_fraction_dispatch_and_keywords() -> None:
    """Given a fraction and integer, when called by name, then plain bits match."""
    assert steam.region1(t=Fraction(300), p=3) == steam.region1(3.0, 300.0)
