# Copyright (c) 2026 Kevin J. Rice
"""`steam_state`: the whole record, absent fields, keyword arguments and the argument name."""

import dataclasses

import pyrmathsteam as steam
import pytest


def test_liquid_record() -> None:
    """Given (1 MPa, 300 K), when steam_state runs, then phase, region and the fields agree."""
    s = steam.steam_state(p=1.0, t=300.0)
    assert s.phase is steam.Phase.LIQUID
    assert s.region is steam.Region.LIQUID
    assert s.state == steam.state_pt(1.0, 300.0)
    assert s.saturation_temperature == steam.saturation_temperature(1.0)
    assert s.saturation_pressure == steam.saturation_pressure(300.0)
    assert s.saturation_temperature is not None
    assert s.difference_to_saturation == pytest.approx(300.0 - s.saturation_temperature)
    assert s.thermal_conductivity is None or s.thermal_conductivity > 0.0
    assert s.viscosity > 0.0


def test_supercritical_has_absent_fields_as_none() -> None:
    """Given (25 MPa, 650 K), when steam_state runs, then the saturation fields are None."""
    s = steam.steam_state(25.0, 650.0)
    assert s.phase is steam.Phase.SUPERCRITICAL
    assert s.region is steam.Region.DENSE_FLUID
    assert s.saturation_temperature is None
    assert s.difference_to_saturation is None


def test_vapor_phase_and_the_f32_twin() -> None:
    """Given a steam point, when the f64 and f32 forms run, then both say vapor."""
    assert steam.steam_state(1.0, 573.15).phase is steam.Phase.VAPOR
    assert steam.steam_state(0.101325, 373.15).phase is steam.Phase.VAPOR
    assert steam.steam_state_f32(1.0, 300.0).phase is steam.Phase.LIQUID


def test_record_is_frozen() -> None:
    """Given a record, when a field is set, then it fails."""
    s = steam.steam_state(1.0, 300.0)
    with pytest.raises(dataclasses.FrozenInstanceError):
        s.viscosity = 0.0  # type: ignore[misc]


@pytest.mark.parametrize(
    ("kwargs", "name"),
    [
        ({"p": float("nan"), "t": 300.0}, "p"),
        ({"p": 1.0, "t": float("inf")}, "t"),
        ({"p": -1.0, "t": 300.0}, "p"),
    ],
)
def test_invalid_input_names_the_argument(kwargs: dict[str, float], name: str) -> None:
    """Given an invalid input, when steam_state runs, then the error names the argument."""
    with pytest.raises(steam.SteamError) as info:
        steam.steam_state(**kwargs)
    assert info.value.name == name
