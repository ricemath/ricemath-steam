# Copyright (c) 2026 Kevin J. Rice
"""Given exact or single inputs, dispatch preserves values and rejects silent loss."""

# Read the source list independently: generated metadata must not define its own coverage.
import ast
import csv
import ctypes
import dataclasses
import inspect
import math
import operator
import os
import re
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathsteam as steam
import pytest
from pyrmathsteam import _native
from pyrmathsteam._number_forms import FORMS
from pyrmathsteam._numbers import _install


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


ROOT = Path(__file__).resolve().parents[2]
with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8") as _source:
    ROWS = list(csv.DictReader(_source, delimiter="\t"))
ALIASES = {"property": "property_code"}
EXCEPTIONS = {
    "state_from": "no standalone state selector",
    "thermal_conductivity": "no standalone pressure/temperature binding",
    "b23_pressure_batch": "batch input buffers",
    "b23_temperature_batch": "batch input buffers",
    "saturation_pressure_batch": "batch input buffers",
    "saturation_temperature_batch": "batch input buffers",
}


class _Ratio(ctypes.Structure):
    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


def _arguments(row: dict[str, str]) -> list[str | int | Fraction]:
    """Translate the table's Rust examples with exact decimal inputs and no eval."""
    text = re.sub(r"_(?:f64|f32)\b|_", "", row["example"])
    text = text.replace("Property::Density", "5").replace("Property::Pressure", "1")
    text = text.replace("Property::Temperature", "0")

    def value(node: ast.expr) -> str | Fraction:
        if isinstance(node, ast.Name) and node.id == "D":
            return "D"
        if isinstance(node, ast.Constant):
            return (
                node.value
                if isinstance(node.value, str)
                else Fraction(ast.get_source_segment(text, node) or "")
            )
        if isinstance(node, ast.BinOp):
            operation = {ast.Mult: operator.mul, ast.Add: operator.add, ast.Div: operator.truediv}
            left, right = value(node.left), value(node.right)
            assert isinstance(left, Fraction) and isinstance(right, Fraction)
            return operation[type(node.op)](left, right)
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
            operand = value(node.operand)
            assert isinstance(operand, Fraction)
            return -operand
        msg = f"unsupported example: {text}"
        raise ValueError(msg)

    tree = ast.parse(text, mode="eval").body
    return [value(n) for n in tree.elts] if isinstance(tree, ast.Tuple) else [value(tree)]


def _flatten(value: object) -> object:
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return tuple(_flatten(v) for v in dataclasses.astuple(value))
    if isinstance(value, ctypes.Structure):
        return tuple(_flatten(getattr(value, name)) for field in value._fields_ for name in (field[0],))
    if isinstance(value, (tuple, ctypes.Array)):
        return tuple(_flatten(v) for v in value)
    return getattr(value, "value", value)


def test_table_coverage_and_generated_signatures() -> None:
    """Given each table form, when coverage runs, then it exists or has a page reason."""
    page = (
        (ROOT / "python/README.md")
        .read_text(encoding="utf-8")
        .split("## Number types\n")[1]
        .split("\n## ")[0]
    )
    expected = set()
    for row in ROWS:
        if all(row[k] == "-" for k in ("f32", "ratio", "integer")):
            continue
        name = ALIASES.get(row["function"], row["function"])
        if name in EXCEPTIONS:
            assert f"`{name}`" in page
            assert EXCEPTIONS[name] in page
            continue
        expected.add(name)
        assert name in FORMS
        assert callable(getattr(steam, name))
        params, real, single, ratio, integer = FORMS[name]
        assert bool(single) == (row["f32"] != "-")
        assert bool(ratio) == (row["ratio"] != "-")
        assert bool(integer) == (row["integer"] != "-")
        assert tuple(inspect.signature(getattr(steam, name)).parameters) == params
        assert real
    assert set(FORMS) == expected


def _assert_c_ratio(
    row: dict[str, str], exact: list[str | int | Fraction], real: tuple[int, ...], baseline: object
) -> None:
    """Compare a rounded ratio call with the corresponding C form."""
    name = ALIASES.get(row["function"], row["function"])
    cbase = "rm_steam_" + row["function"]
    raw = getattr(_native.LIB, cbase + "_ratio")
    if name == "steam_state":
        out_type = _native.WholeStateF64
    elif name == "pressures_ts":
        out_type = ctypes.c_double * 2
    elif isinstance(baseline, steam.State):
        out_type = _native.StateF64
    elif isinstance(baseline, steam.Region):
        out_type = ctypes.c_int32
    elif not isinstance(baseline, tuple):
        out_type = ctypes.c_double
    else:
        out_type = ctypes.c_double * len(baseline)
    kinds = [
        _Ratio if i in real else ctypes.c_char_p if isinstance(v, str) else ctypes.c_int32
        for i, v in enumerate(exact)
    ]
    raw.argtypes = [*kinds, ctypes.POINTER(out_type), ctypes.POINTER(_native.Detail)]
    raw.restype = ctypes.c_int32
    args = []
    for i, v in enumerate(exact):
        if i in real:
            assert isinstance(v, Fraction)
            args.append(_Ratio(v.numerator, v.denominator))
        else:
            args.append(v.encode() if isinstance(v, str) else int(v))
    out, detail = out_type(), _native.Detail()
    assert raw(*args, ctypes.byref(out), ctypes.byref(detail)) == 0
    if name == "pressures_ts":
        assert isinstance(out, ctypes.Array)
        assert baseline == tuple(v for v in out if not math.isnan(v))
    elif name != "steam_state":
        assert _flatten(baseline) == _flatten(out)
    else:
        assert isinstance(baseline, steam.SteamState)
        assert isinstance(out, _native.WholeStateF64)
        assert _flatten(baseline.state) == _flatten(out.state)
        assert baseline.phase == out.phase
        assert baseline.region == out.region
        assert baseline.viscosity == out.viscosity
        for field in (
            "saturation_pressure",
            "saturation_temperature",
            "difference_to_saturation",
            "thermal_conductivity",
        ):
            expected = getattr(out, field) if getattr(out, "has_" + field) else None
            assert getattr(baseline, field) == expected


@pytest.mark.parametrize(
    "row",
    [r for r in ROWS if ALIASES.get(r["function"], r["function"]) in FORMS],
    ids=lambda r: r["function"],
)
def test_each_list_example(row: dict[str, str]) -> None:
    """Given each example, when its forms run, then plain and C-ratio bits agree."""
    name = ALIASES.get(row["function"], row["function"])
    params, real, single, ratio, _integer = FORMS[name]
    exact = _arguments(row)
    exact = [
        int(v) if i not in real and isinstance(v, Fraction) else v for i, v in enumerate(exact)
    ]
    plain = [
        float(v) if i in real else int(v) if isinstance(v, Fraction) else v
        for i, v in enumerate(exact)
    ]
    function = getattr(steam, name)
    baseline = function(*plain)
    assert function(*exact) == baseline
    # Integer values from the same example are exact; retain fractions for decimal inputs.
    integers = [int(v) if i in real and isinstance(v, Fraction) and v.denominator == 1 else v for i, v in enumerate(exact)]
    assert function(*integers) == baseline
    native = function.__wrapped__
    assert baseline == native(*plain)
    _assert_c_ratio(row, exact, real, baseline)
    # Exercise both single dispatch and the retained explicit spelling.
    numpy = pytest.importorskip("numpy")
    narrow = [numpy.float32(v) if i in real else v for i, v in enumerate(plain)]
    assert function(*narrow) == getattr(steam, name + "_f32")(*plain)
    bad = list(plain)
    bad[real[0]] = 2**53 + 1
    with pytest.raises(ValueError, match="exact"):
        function(*bad)
    bad[real[0]] = True
    with pytest.raises(TypeError, match="bool"):
        function(*bad)
    assert single
    assert ratio
    assert params


def test_zero_denominator_and_f32_overflow() -> None:
    """Given invalid ratio or f32 inputs, when converted, then an error is raised."""
    with pytest.raises(ZeroDivisionError):
        steam.b23_pressure(Fraction(700, 0))
    numpy = pytest.importorskip("numpy")
    with pytest.raises(steam.SteamError):
        steam.b23_pressure_f32(1e40)
    with pytest.raises(steam.SteamError):
        steam.b23_pressure(numpy.float32("inf"))


def test_generated_dispatch_uses_requested_backend() -> None:
    """Given backend spies, when input types change, then only the selected backend runs."""
    calls = []

    def plain(*args: object) -> tuple[object, ...]:
        calls.append("plain")
        return args

    def single(*args: object) -> tuple[object, ...]:
        calls.append("single")
        return args

    function = _install({"region1": plain, "region1_f32": single})["region1"]
    function(3.0, 300.0)
    function(3, Fraction(300))
    numpy = pytest.importorskip("numpy")
    function(numpy.float32(3), numpy.float32(300))
    assert calls == ["plain", "plain", "single"]


def test_plain_and_ratio_do_not_import_numpy() -> None:
    """Given a clean interpreter, when scalar forms run, then NumPy stays unloaded."""
    done = subprocess.run(
        [
            "/usr/bin/env",
            "python3",
            "-c",
            (
                "import sys, pyrmathsteam as s; from fractions import Fraction; "
                "assert 'numpy' not in sys.modules; "
                "assert s.region1(3.0, 300.0) == s.region1(3, Fraction(300)); "
                "assert 'numpy' not in sys.modules"
            ),
        ],
        env={**os.environ, "PATH": f"{Path(sys.executable).parent}:{os.environ['PATH']}"},
        check=False,
        capture_output=True,
        text=True,
    )
    assert done.returncode == 0, done.stderr
