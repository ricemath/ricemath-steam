# Copyright (c) 2026 Kevin J. Rice
"""Part 2: Rust bit parity, array outputs, region codes and per-call error details."""

import inspect

import pytest
import ricemath_steam as steam

NAMES = (
    "region5",
    "region5_thermal_coefficients",
    "region5_ph",
    "region5_ps",
    "region_of",
    "state_pt",
    "saturated_liquid",
    "saturated_vapor",
    "state_ph",
    "state_ps",
    "thermal_coefficients_pt",
    "quality_ph",
    "quality_ps",
    "wet_properties_px",
    "surface_tension",
    "viscosity",
)


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("suffix", ("", "_f32"))
def test_public_functions(name: str, suffix: str) -> None:
    """Given each requested name, when imported, then both precisions have signatures."""
    function = getattr(steam, name + suffix)
    assert name + suffix in steam.__all__
    assert inspect.signature(function).parameters
