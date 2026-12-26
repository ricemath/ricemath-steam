# Copyright (c) 2026 Kevin J. Rice
"""Package tests, part 1: bits of the Rust core, errors, stubs, version, missing library."""

import ast
import dataclasses
import inspect
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

import pyrmathsteam
import pytest

ROOT = Path(__file__).resolve().parents[2]
STUB = ROOT / "python" / "pyrmathsteam" / "__init__.pyi"

# Two valid inputs per function. The expected values are the bit patterns of one run of the Rust
# functions (through the C library), written as hex: a line with the name and the inputs, then a
# line with the results, each as `struct.pack("<d", v)` (`"<f"` for _f32) read as a big-endian
# integer. A state is its ten fields in the order p t rho v u h s cp cv w.
BITS = """
b23_pressure 700.0
403e7a298ebdd9b0
b23_pressure 800.0
4050a9cd2efb8b28
b23_pressure_f32 700.0
41f3d14c
b23_pressure_f32 800.0
42854e69
b23_temperature 20.0
40844e47121ad6b1
b23_temperature 60.0
4088895855039747
b23_temperature_f32 20.0
44227239
b23_temperature_f32 60.0
44444ac3
thermal_conductivity_background 1000.0 300.0
3fe3a41feb50472f
thermal_conductivity_background 500.0 650.0
3fd88e5c86a06fd0
thermal_conductivity_background_f32 1000.0 300.0
3f1d20ff
thermal_conductivity_background_f32 500.0 650.0
3ec472e4
region1 3.0 300.0
40080000000000004072c00000000000408f2ed2d242236c3f506b542c2716d9405c14c9d15cdded405cd53393c248003fd91b5b9df0aa114010b12a1b2185ce40107c1c45ee85f340978ef4f361257f
region1 80.0 500.0
4054000000000000407f400000000000408bbef60e6ff5503f5274019144dc42408c9887ffe4bb8f408f695b7d1f4d6a4003b000936a141a401101a30dc4ee6140097790855717554097813652de060a
region1_f32 3.0 300.0
4040000043960000447976973a835aa142e0a64f42e6a99d3ec8dadd408589514083e0e244bc77a8
region1_f32 80.0 500.0
42a0000043fa0000445df7b03a93a00d4464c440447b4adc401d800540880d18404bbc8444bc09b3
region2 0.0035 300.0
3f6cac083126e9794072c000000000003f99ee01233d70ee4043bee5c1e1711340a2d7621914e76940a3ebd2a9af3b9940210b76a891f37a3ffe9ba796751a123ff70fac80359d79407abeb9068d0b8c
region2 3.0 700.0
40080000000000004085e0000000000040233c432ed5933f3fba9e1a65ecf50c40a749136344aa6f40a9b8ecedf98c1e401c0c3fc65186a0400213640048ab5e3ffb282c5bb495ec4083c6c31fa352d1
region2_f32 0.0035 300.0
3b656042439600003ccf700a421df72e4516bb11451f5e9541085bb53ff4dd3d3fb87d6443d5f5c8
region2_f32 3.0 700.0
40400000442f00004119e2193dd4f0d3453a489b454dc76740e061fe40109b203fd94163441e3619
saturation_pressure 300.0
3f6cf8c3fbc8dfb6
saturation_pressure 373.15
3fb9f687526602a3
saturation_pressure_f32 300.0
3b67c620
saturation_pressure_f32 373.15
3dcfb438
saturation_pressure_slope 300.0
3f2b3f6cf18651df
saturation_pressure_slope 373.15
3f6da5fec93a5564
saturation_pressure_slope_f32 300.0
3959fb68
saturation_pressure_slope_f32 373.15
3b6d2ff3
saturation_temperature_slope 0.1
407178b83e945e48
saturation_temperature_slope 1.0
4045ba4a3617451b
saturation_temperature_slope_f32 0.1
438bc5c2
saturation_temperature_slope_f32 1.0
422dd252
vaporization_enthalpy 300.0
40a30aa2d3306878
vaporization_enthalpy 373.15
40a1a0f21c91f6f0
vaporization_enthalpy_f32 300.0
45185517
vaporization_enthalpy_f32 373.15
450d0791
saturation_temperature 0.1
40774c183e1d2222
saturation_temperature 10.0
4082413226c38686
saturation_temperature_f32 0.1
43ba60c2
saturation_temperature_f32 10.0
44120991
region3 500.0 650.0
4039956d7b7d2b444084500000000000407f4000000000003f60624dd2f1a9fc409c510d17d31ceb409d1db883af064540103793457b074e402bc9823c53b136400987d1aa173cd8407f6016bf89824f
region3 400.0 700.0
40448828e5baec994085e0000000000040790000000000003f647ae147ae147b40a05d04a7c5090840a12a5640be56474011fdd21bf76cb3402872aa957830cf40082952b4d5cadc40803a68e58c4ccd
region3_f32 500.0 650.0
41ccab6c4422800043fa00003b03126f44e2886944e8edc44081bc9a415e4c12404c3e8d43fb00b6
region3_f32 400.0 700.0
42244147442f000043c800003b23d70a4502e825450952b2408fee914143955540414a964401d347
region3_pt 25.0 650.0
4038ffffffffffe74084500000000000407e8e00369bdfdf3f60c1c020e3b4ef409c84e29f7eaac9409d516fbdd0266840104dcd70661cf3402f7648cbd3c3654009f3d9374060ab407defaf1f8148ab
region3_pt 50.0 700.0
4048fffffffffff44085e00000000000407eb304d4478e793f60ad8b6ea2d9cb409ed6b130f9c80640a036ef0f8a6def40112eba34392c7e4020a13ef3c1a80c40072082f612b6f44083f3470cdaed03
region3_pt_f32 25.0 650.0
41c800004422800043f470023b060e0144e4271544ea8b7e40826e6c417bb246404f9eca43ef7d79
region3_pt_f32 50.0 700.0
42480000442f000043f598273b056c5b44f6b58a4501b778408975d2410509f840390418441f9a38
saturated_liquid_region3 630.0
4031f816d633895e4083b00000000000408102a0842720603f5e19776394aafc409a86b7d6e3e93d409b0ac39ea02e8e400ef50b2127f0124029866be221b7fb4009e11deb9156e8408013a9bdf0daac
saturated_liquid_region3 645.0
4035839ea1f4980c4084280000000000407a6b2a58de9aa13f636159a5b839c7409d6da75e48f801409e393e1ba786094010b56c2805ab42405745fa66230940400ebd8954faf909407583b9644e69f7
saturated_liquid_region3_f32 630.0
418fc0b7441d8000440815043af0cbbb44d435bf44d8561d4077a859414c335f404f08ef44009d4e
saturated_liquid_region3_f32 645.0
41ac1cf54421400043d359533b1b0acd44eb6d3b44f1c9f14085ab6142ba2fd34075ec4b43ac1dcb
saturated_vapor_region3 630.0
4031f816d63389df4083b0000000000040609c9f8fc7fae13f7ed24a4cd7ba3740a28f22f5b1f9e740a39d9028f5b93e40146e7a29c1127e4036c9db8ddddd24400f43ebda1281da4079aa8d63a8f63c
saturated_vapor_region3 645.0
4035839ea1f4981d4084280000000000406c1d7c958bcd143f7235f7146a8c4840a11126176ffffa40a1d073ce67328d4012da98ea80826240660e86e31b9e60401231255158c0934075fd2148eb7580
saturated_vapor_region3_f32 630.0
418fc0b7441d80004304e4fc3bf6925245147918451cec8140a373d141b64edc407a1f5f43cd546b
saturated_vapor_region3_f32 645.0
41ac1cf5442140004360ebe53b91afb945088931450e839e4096d4c7433074374091892b43afe90a
"""

# (name, inputs, error class, status, field name, position, reason): one case per module.
ERRORS = (
    ("b23_pressure", (100.0,), pyrmathsteam.OutOfRangeError, 258, "t", 0),
    (
        "thermal_conductivity_background",
        (-1.0, 300.0),
        pyrmathsteam.InvalidInputError,
        257,
        "rho",
        0,
    ),
    ("region1", (-1.0, 300.0), pyrmathsteam.InvalidInputError, 257, "p", 0),
    ("region2", (3.0, float("nan")), pyrmathsteam.InvalidInputError, 513, "t", 1),
    ("saturation_pressure", (100.0,), pyrmathsteam.OutOfRangeError, 258, "t", 0),
    ("region3", (500.0, 100.0), pyrmathsteam.OutOfRangeError, 514, "t", 1),
)


def _rows() -> list[tuple[str, tuple[float, ...], str]]:
    lines = BITS.strip().splitlines()
    rows = []
    for header, bits in zip(lines[::2], lines[1::2], strict=True):
        name, *args = header.split()
        rows.append((name, tuple(float(a) for a in args), bits))
    return rows


def _bits(value: object, *, single: bool) -> str:
    """Return the fields of a result as hex of their bits, like `BITS`."""
    if isinstance(value, pyrmathsteam.State):
        values = [getattr(value, f.name) for f in dataclasses.fields(value)]
    else:
        values = [value]
    out = ""
    for v in values:
        if single:
            out += f"{struct.unpack('<I', struct.pack('<f', v))[0]:08x}"
        else:
            out += f"{struct.unpack('<Q', struct.pack('<d', v))[0]:016x}"
    return out


@pytest.mark.parametrize(("name", "args", "bits"), _rows())
def test_bits_of_rust_core(name: str, args: tuple[float, ...], bits: str) -> None:
    """Given the C library, when a function runs, then it returns the bits of the Rust core."""
    result = getattr(pyrmathsteam, name)(*args)
    assert _bits(result, single=name.endswith("_f32")) == bits


@pytest.mark.parametrize(
    ("name", "args", "expected"),
    [
        (name, args, (error, status, field, position))
        for name, args, error, status, field, position in ERRORS
    ],
)
def test_error_classes(
    name: str,
    args: tuple[float, ...],
    expected: tuple[type[pyrmathsteam.SteamError], int, str, int],
) -> None:
    """Given an error input, when a function runs, then it raises the class of the C code."""
    error, status, field, position = expected
    for suffix in ("", "_f32"):
        with pytest.raises(error) as caught:
            getattr(pyrmathsteam, name + suffix)(*args)
        assert isinstance(caught.value, ValueError)
        assert caught.value.status == status
        assert caught.value.kind == status & 255
        assert caught.value.name == field
        assert caught.value.reason
        assert caught.value.position == position


def test_keyword_arguments_and_signature() -> None:
    """Given the signature of a function, when called by name, then the parameters match."""
    assert tuple(inspect.signature(pyrmathsteam.region3).parameters) == ("rho", "t")
    assert pyrmathsteam.region3(t=650.0, rho=500.0) == pyrmathsteam.region3(500.0, 650.0)
    assert pyrmathsteam.region3.__name__ == "region3"


def test_stub_matches_signatures() -> None:
    """Given `__all__`, when the stub is read, then every name is there with its parameters."""
    tree = ast.parse(STUB.read_text(encoding="utf-8"))
    stub: dict[str, list[str] | None] = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            names = [a.arg for a in node.args.args + node.args.kwonlyargs]
            if node.args.kwarg is not None:
                names.append(node.args.kwarg.arg)
            stub[node.name] = names
        elif isinstance(node, ast.ClassDef):
            stub[node.name] = None
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            stub[node.target.id] = None
    for name in pyrmathsteam.__all__:
        assert name in stub, name
        obj = getattr(pyrmathsteam, name)
        if stub[name] is not None:
            assert list(inspect.signature(obj).parameters) == stub[name], name


def test_version_is_cargo_version() -> None:
    """Given Cargo.toml, when the package loads, then `__version__` is the crate version."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    assert match
    assert pyrmathsteam.__version__ == match[1]


def test_missing_library_fails_import() -> None:
    """Given a missing library file, when the package is imported, then the import fails."""
    env = os.environ | {"RICEMATH_STEAM_LIB": str(ROOT / "target" / "no-such-library.so")}
    env["PYTHONPATH"] = str(ROOT / "python")
    done = subprocess.run(
        [sys.executable, "-c", "import pyrmathsteam"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert done.returncode != 0
    assert "LibraryNotFoundError" in done.stderr
    assert "no-such-library.so" in done.stderr
