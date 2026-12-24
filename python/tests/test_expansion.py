# Copyright (c) 2026 Kevin J. Rice
"""The four functions added later: each result against the reference data of the Rust tests."""

import re
from pathlib import Path

import pytest

import pyrmathsteam as steam

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "tests" / "data"
EPS = 2.220446049250313e-16
MOLAR_MASS = 18.015268  # g/mol, Table 1 of IAPWS R8-97 as in tests/dielectric.rs


def _num(text: str) -> float:
    return float(text.replace("_", ""))


def _rows(name: str) -> list[list[str]]:
    lines = (DATA / name).read_text(encoding="utf-8").splitlines()
    return [line.split("\t") for line in lines if line and not line.startswith("#")][1:]


def test_conductivity_rho_t_rows() -> None:
    """Given the generator rows, when called, then each value is within the row bound."""
    checked = 0
    for f in _rows("conductivity_critical.tsv"):
        if f[0] != "thermal_conductivity_rho_t" or f[3] != "-":
            continue
        got = steam.thermal_conductivity_rho_t(float(f[1]), float(f[2]))
        assert abs(got - float(f[4])) <= float(f[5]) * abs(float(f[4])), f
        checked += 1
    assert checked > 0


def test_conductivity_rho_t_error() -> None:
    """Given a negative density, when called, then InvalidInputError names rho."""
    with pytest.raises(steam.InvalidInputError) as info:
        steam.thermal_conductivity_rho_t(-1.0, 300.0)
    assert info.value.name == "rho"


def test_region2_metastable_rows() -> None:
    """Given the generator rows, when called, then each field is within k eps scale."""
    checked = 0
    for f in _rows("region2_metastable.tsv"):
        if f[3] != "-":
            continue
        field = f[0].split(".", 1)[1]
        state = steam.region2_metastable(float(f[1]), float(f[2]))
        bound = float(f[6]) * EPS * float(f[5])
        assert abs(getattr(state, field) - float(f[4])) <= bound, f
        checked += 1
    assert checked > 0


def test_region2_metastable_error() -> None:
    """Given a NaN temperature, when called, then InvalidInputError names t."""
    with pytest.raises(steam.InvalidInputError) as info:
        steam.region2_metastable(1.0, float("nan"))
    assert info.value.name == "t"


def test_dielectric_table_4() -> None:
    """Given Table 4 of the release, when called, then each value is within 3e-5."""
    text = (ROOT / "tests" / "dielectric.rs").read_text(encoding="utf-8")
    block = text.split("const TABLE4", 1)[1].split("];", 1)[0]
    rows = re.findall(r"\(\s*([\d._]+),\s*([\d._]+),\s*([\d._]+)\s*\)", block)
    assert len(rows) == 10
    for t, rho, eps in rows:
        got = steam.dielectric_constant(_num(t), _num(rho) * MOLAR_MASS)
        assert abs(got - _num(eps)) <= 3e-5, (t, rho)


def test_dielectric_error() -> None:
    """Given a temperature below the range, when called, then OutOfRangeError names t."""
    with pytest.raises(steam.OutOfRangeError) as info:
        steam.dielectric_constant(100.0, 1000.0)
    assert info.value.name == "t"


def test_refractive_table_3() -> None:
    """Given Table 3 of the release, when called, then each value is within 2e-5."""
    text = (ROOT / "tests" / "refractive.rs").read_text(encoding="utf-8")
    block = text.split("const TABLE3", 1)[1].split("];\n", 1)[0]
    rows = re.findall(r"\(\s*([\d._]+),\s*([\d._]+),\s*\[([^\]]*)\]", block)
    checked = 0
    for lam, tc, values in rows:
        pairs = zip([0.1, 1.0, 10.0, 100.0], values.split(","), strict=True)
        for k, (p, expected) in enumerate(pairs):
            if _num(tc) > 400.0 and k == 3:
                continue
            t = _num(tc) + 273.15
            rho = steam.state_pt(p, t).rho
            got = steam.refractive_index(t, rho, _num(lam))
            assert abs(got - _num(expected)) <= 2e-5, (lam, tc, p)
            checked += 1
    assert checked == 45


def test_refractive_error() -> None:
    """Given a wavelength below the range, when called, then OutOfRangeError names wavelength."""
    with pytest.raises(steam.OutOfRangeError) as info:
        steam.refractive_index(300.0, 1000.0, 0.1)
    assert info.value.name == "wavelength"


def test_f32_twins_exist() -> None:
    """Given each new function, when its _f32 twin runs, then it returns a float or a State."""
    assert isinstance(steam.dielectric_constant_f32(300.0, 997.0), float)
    assert isinstance(steam.refractive_index_f32(300.0, 997.0, 0.589), float)
    assert isinstance(steam.thermal_conductivity_rho_t_f32(500.0, 700.0), float)
    assert isinstance(steam.region2_metastable_f32(1.0, 450.0), steam.State)
