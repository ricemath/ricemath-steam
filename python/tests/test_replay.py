# Copyright (c) 2026 Kevin J. Rice
"""Replay native Rust fixture results through both precisions of the Python package."""

import dataclasses
import os
import struct
from collections.abc import Callable
from pathlib import Path

import pytest
import ricemath_steam as steam

# In wasm FUNCTION_NAMES order: package function and zero-based integer argument positions.
# All current inputs are floats; region_of returns an integer, widened to f64 by the writer.
FUNCTIONS = {
    "b23_pressure": (steam.b23_pressure, ()),
    "b23_temperature": (steam.b23_temperature, ()),
    "thermal_conductivity_background": (steam.thermal_conductivity_background, ()),
    "region1": (steam.region1, ()),
    "region2": (steam.region2, ()),
    "saturation_pressure": (steam.saturation_pressure, ()),
    "saturation_pressure_slope": (steam.saturation_pressure_slope, ()),
    "saturation_temperature_slope": (steam.saturation_temperature_slope, ()),
    "vaporization_enthalpy": (steam.vaporization_enthalpy, ()),
    "saturation_temperature": (steam.saturation_temperature, ()),
    "region3": (steam.region3, ()),
    "region3_pt": (steam.region3_pt, ()),
    "saturated_liquid_region3": (steam.saturated_liquid_region3, ()),
    "saturated_vapor_region3": (steam.saturated_vapor_region3, ()),
    "region5": (steam.region5, ()),
    "region5_thermal_coefficients": (steam.region5_thermal_coefficients, ()),
    "region5_ph": (steam.region5_ph, ()),
    "region5_ps": (steam.region5_ps, ()),
    "region_of": (steam.region_of, ()),
    "state_pt": (steam.state_pt, ()),
    "saturated_liquid": (steam.saturated_liquid, ()),
    "saturated_vapor": (steam.saturated_vapor, ()),
    "state_ph": (steam.state_ph, ()),
    "state_ps": (steam.state_ps, ()),
    "thermal_coefficients_pt": (steam.thermal_coefficients_pt, ()),
    "quality_ph": (steam.quality_ph, ()),
    "quality_ps": (steam.quality_ps, ()),
    "wet_properties_px": (steam.wet_properties_px, ()),
    "surface_tension": (steam.surface_tension, ()),
    "viscosity": (steam.viscosity, ()),
}


@dataclasses.dataclass(frozen=True)
class ReplayRow:
    """One native call, including the expected status, detail field and widened result bits."""

    precision: str
    number: int
    label: str
    arguments: tuple[float, ...]
    results: tuple[str, ...]
    status: int
    field: str


def decode_line(line: str) -> ReplayRow:
    """Decode one R line; reusable by the thread replay tests."""
    marker, precision, number, label, arguments, results, status, field = line.split("\t")
    assert marker == "R", f"Bad row marker: {marker}"
    assert precision in {"f64", "f32"}, f"Bad precision: {precision}"
    args = (
        ()
        if arguments == "-"
        else tuple(struct.unpack(">d", bytes.fromhex(bits))[0] for bits in arguments.split(","))
    )
    bits = () if results == "-" else tuple(results.split(","))
    return ReplayRow(precision, int(number), label, args, bits, int(status), field)


def load_results() -> tuple[list[ReplayRow], int]:
    """Read the required native result file, rejecting a missing or malformed terminator."""
    path = os.environ.get("RICEMATH_STEAM_RESULTS")
    assert path, "RICEMATH_STEAM_RESULTS must name the native fixture_results.tsv file"
    rows = []
    end = None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        if not line:
            continue
        assert end is None, "Unexpected content after END"
        if line.startswith("END "):
            end = int(line.removeprefix("END "))
        else:
            rows.append(decode_line(line))
    assert end is not None, "Missing END count in RICEMATH_STEAM_RESULTS"
    return rows, end


def result_bits(value: object) -> tuple[str, ...]:
    """Flatten scalars, States and tuples in Rust field order into f64 hex patterns."""
    if isinstance(value, steam.State):
        values = dataclasses.astuple(value)
    elif isinstance(value, tuple):
        values = value
    else:
        values = (value,)
    bits = []
    for scalar in values:
        assert isinstance(scalar, (int, float)), f"Unexpected result scalar: {scalar!r}"
        bits.append(struct.pack(">d", float(scalar)).hex())
    return tuple(bits)


def compare_call(row: ReplayRow) -> str | None:
    """Compare one package call with Rust; return a diagnostic or None for equal results."""
    names = tuple(FUNCTIONS)
    assert 0 <= row.number < len(names), f"Unknown function number: {row.number}"
    name = names[row.number]
    function, integers = FUNCTIONS[name]
    if row.precision == "f32":
        function = getattr(steam, name + "_f32")
    args = tuple(int(v) if i in integers else v for i, v in enumerate(row.arguments))
    status, field, bits = 0, "-", ()
    try:
        bits = result_bits(function(*args))
    except steam.SteamError as error:
        status, field = error.status, error.name or "-"
    actual = (status, field, bits)
    expected = (row.status, row.field, row.results)
    if actual != expected:
        return f"{row.label} {row.precision} {name}: got {actual}, native {expected}"
    return None


def test_fixture_rows_replay() -> None:
    """Given native R rows, when Python replays each, then status, field and bits match."""
    rows, _ = load_results()
    differences = [difference for row in rows if (difference := compare_call(row)) is not None]
    assert not differences, f"{len(differences)} differences:\n" + "\n".join(differences[:10])


def test_every_function_covered() -> None:
    """Given native results, when counted, then END and both precisions cover every function."""
    rows, end = load_results()
    assert len(rows) == end, f"R count {len(rows)} differs from END {end}"
    assert rows, "Native results contain no R rows"
    expected = {(precision, i) for precision in ("f64", "f32") for i in range(len(FUNCTIONS))}
    assert {(row.precision, row.number) for row in rows} == expected
    for name, (function, _) in FUNCTIONS.items():
        assert isinstance(function, Callable), name
        assert callable(getattr(steam, name + "_f32")), name


def test_missing_results_environment(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, when loading results, then failure names the variable."""
    monkeypatch.delenv("RICEMATH_STEAM_RESULTS", raising=False)
    with pytest.raises(AssertionError, match="RICEMATH_STEAM_RESULTS"):
        load_results()
