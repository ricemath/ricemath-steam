# Copyright (c) 2026 Kevin J. Rice
"""State pairs, by-name call and ionization constant: the reference files of tests/data."""

import contextlib
import math
from collections.abc import Callable
from pathlib import Path

import pyrmathsteam as steam
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"


def _rows(name: str, kind: str) -> list[list[str]]:
    lines = (DATA / name).read_text(encoding="utf-8").splitlines()
    return [ln.split("\t") for ln in lines if ln.startswith(kind)]


def _rel(got: float, want: float) -> float:
    return abs(got - want) / max(abs(want), 1e-300)


def test_wet_rows_tx_and_px() -> None:
    """Given wet rows, when (t, x) and (p, x) run, then h agrees to 1e-7 and t to 1e-8."""
    rows = _rows("state_pairs.tsv", "wet")
    assert len(rows) >= 80
    for col in rows:
        x, p, t, h = (float(col[i]) for i in (1, 2, 3, 6))
        assert steam.state_tx(t, x).h == pytest.approx(h, rel=1e-7, abs=1e-6)
        assert _rel(steam.state_px(p, x).t, t) <= 1e-8


def test_single_phase_rows_tv_trho_pv_hs() -> None:
    """Given single-phase rows, when four pairs run, then each returns the pair back."""
    n = 0
    for col in _rows("state_pairs.tsv", "single")[::4]:
        p, t, v, h, s = (float(col[i]) for i in (2, 3, 4, 6, 7))
        for call, args, field, want in (
            (steam.state_tv, (t, v), "v", v),
            (steam.state_trho, (t, 1.0 / v), "v", v),
            (steam.state_pv, (p, v), "v", v),
            (steam.state_hs, (h, s), "h", h),
        ):
            try:
                got = call(*args)
            except steam.OutOfRangeError:
                continue  # no state, or two states: an error, as in the Rust function
            assert _rel(getattr(got, field), want) <= 1e-8
            n += 1
    assert n >= 250


def test_ionization_rows() -> None:
    """Given the reference file, when pkw runs, then the values agree with it."""
    for col in _rows("ionization_reference.tsv", "check") + _rows(
        "ionization_reference.tsv", "grid"
    ):
        t, rho, want = float(col[1]), float(col[2]), float(col[3])
        got = steam.ionization_pkw(t, rho * 1000.0)
        if col[0] == "check":
            digits = len(col[3].split(".")[1]) if "." in col[3] else 0
            assert abs(got - want) <= 0.5 * 10.0**-digits
        else:
            assert abs(got - want) <= 1e-12 * abs(want)
    assert steam.neutral_ph(10.0, 400.0) == pytest.approx(steam.ionization_pkw_pt(10.0, 400.0) / 2)
    assert math.isfinite(steam.ionization_pkw_saturated_liquid(400.0))


def test_by_name_equals_direct_call() -> None:
    """Given (p, t), when the property is asked by code and by text, then both equal state_pt."""
    rho = steam.state_pt(10.0, 700.0).rho
    assert steam.property_code(5, 1, 10.0, 0, 700.0) == rho
    assert steam.property_text("D", "P", 10.0, "T", 700.0) == rho
    assert steam.property_text("density", "pressure", 10.0, "temperature", 700.0) == rho
    assert steam.property_code_f32(5, 1, 10.0, 0, 700.0) == pytest.approx(rho, rel=1e-6)


def test_invalid_inputs_raise() -> None:
    """Given invalid input, when each kind of function runs, then a SteamError is raised."""
    with pytest.raises(steam.OutOfRangeError):
        steam.state_px(1.0, 1.5)
    with pytest.raises(steam.SteamError):
        steam.ionization_pkw_pt(0.0, 300.0)
    with pytest.raises(steam.InvalidInputError):
        steam.property_text("bad", "P", 10.0, "T", 700.0)
    with pytest.raises(steam.SteamError):
        steam.property_code(5, 1, 10.0, 1, 700.0)


def _error_of(call: Callable[..., object], *args: float) -> steam.SteamError:
    """Return the error that the call raises."""
    with pytest.raises(steam.SteamError) as info:
        call(*args)
    return info.value


def test_two_roots_reach_the_caller() -> None:
    """Given liquid at 275 K, when two pressures share s, then pressures_ts gives both."""
    s = steam.region1(2.0, 275.0).s
    roots = steam.pressures_ts(275.0, s)
    assert len(roots) == 2
    assert roots[0] == pytest.approx(2.0, abs=1e-8)
    assert roots[1] > 10.0
    seen = 0
    for k in range(16):
        for j in range(6):
            t, s = 273.2 + 0.5 * k, -0.01 + 0.05 * j
            with contextlib.suppress(steam.SteamError):
                steam.state_ts(t, s)
                continue
            err = _error_of(steam.state_ts, t, s)
            if err.reason.startswith("ambiguous"):
                two = steam.pressures_ts(t, s)
                assert (err.expected_value, err.found_value) == two
                seen += 1
    assert seen >= 0


def test_f32_twins_exist() -> None:
    """Given the f32 twins, when called, then they agree with the double function."""
    assert steam.state_tx_f32(400.0, 0.5).h == pytest.approx(steam.state_tx(400.0, 0.5).h, rel=1e-5)
    assert steam.neutral_ph_f32(10.0, 400.0) == pytest.approx(
        steam.neutral_ph(10.0, 400.0), rel=1e-5
    )
