# Copyright (c) 2026 Kevin J. Rice
"""The maturin wheel: the compiled pyo3 module, parity with ctypes, build files and docs.

The tests marked `installed` need the wheel installed in a fresh virtual environment, and run
when `PYRMATHSTEAM_WHEEL=1` (the wheel step of `tools/gate.sh` sets it). The file tests run always.
"""

import importlib
import inspect
import os
import re
import sys
import tomllib
from collections.abc import Callable
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
ERRORS = (
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "OutOfRangeError",
    "PanicError",
    "SteamError",
    "UnknownError",
)
PLATFORMS = (
    ("ubuntu-24.04", "x86_64"),
    ("ubuntu-24.04-arm", "aarch64"),
    ("macos-15-intel", "x86_64"),
    ("macos-15", "arm64"),
    ("windows-2022", "AMD64"),
)
installed = pytest.mark.skipif(
    os.environ.get("PYRMATHSTEAM_WHEEL") != "1",
    reason="needs the installed wheel (PYRMATHSTEAM_WHEEL=1)",
)


@installed
def test_installed_wheel_uses_the_compiled_module() -> None:
    """Scenario 'installed wheel uses the compiled module'."""
    steam = importlib.import_module("pyrmathsteam")
    native = importlib.import_module("pyrmathsteam._native_pyo3")
    assert steam.__file__ is not None
    assert native.__file__ is not None
    package = Path(steam.__file__).resolve().parent
    native_file = Path(native.__file__)
    assert not package.is_relative_to(ROOT / "python"), package
    assert native_file.resolve().parent == package
    assert native_file.suffix in {".so", ".pyd"}, native_file
    assert vars(steam)["_impl"] is native
    for name in steam.NAMES:
        assert getattr(steam, name) is getattr(native, name), name
    assert steam.__version__ == native.__version__


@installed
def test_replay_through_pyo3_has_equal_bits() -> None:
    """Scenario 'replay through pyo3 has equal bits': every R line, f64 and f32."""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    replay = importlib.import_module("test_replay")
    native = importlib.import_module("pyrmathsteam._native_pyo3")
    rows, end = replay.load_results()
    assert len(rows) == end
    assert {row.precision for row in rows} == {"f64", "f32"}
    for name, (function, _) in replay.FUNCTIONS.items():
        assert function is getattr(native, name), name
    differences = [d for row in rows if (d := replay.compare_call(row)) is not None]
    assert not differences, "\n".join(differences[:10])


@installed
def test_installed_wheel_keeps_parity() -> None:
    """Scenario 'installed wheel keeps parity': names, signatures and error classes."""
    native = importlib.import_module("pyrmathsteam._native_pyo3")
    functions = importlib.import_module("pyrmathsteam._functions")
    errors = importlib.import_module("pyrmathsteam._errors")
    names = importlib.import_module("pyrmathsteam._types").NAMES
    assert sorted(functions.FUNCTIONS) == sorted(names)

    def key(function: Callable[..., object]) -> list[tuple[str, object, object]]:
        parameters = inspect.signature(function).parameters.values()
        return [(p.name, p.kind, p.default) for p in parameters]

    for name, function in functions.FUNCTIONS.items():
        assert key(function) == key(getattr(native, name)), name
    for name in ERRORS:
        ours, theirs = getattr(native, name), getattr(errors, name)
        assert [c.__name__ for c in ours.__mro__] == [
            c.__name__ for c in theirs.__mro__
        ], name
    for args in ((-1.0, 300.0), (3.0, -1.0), (float("nan"), 300.0), (1e9, 300.0)):
        outcomes = []
        for function in (functions.FUNCTIONS["region1"], native.region1):
            try:
                function(*args)
                outcomes.append(("ok",))
            except (native.SteamError, errors.SteamError) as error:
                outcomes.append((type(error).__name__, str(error)))
        assert outcomes[0] == outcomes[1], (args, outcomes)


def test_pyproject_builds_with_maturin() -> None:
    """Scenario 'pyproject builds with maturin'."""
    data = tomllib.loads((ROOT / "python/pyproject.toml").read_text(encoding="utf-8"))
    assert data["build-system"]["build-backend"] == "maturin"
    maturin = data["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmathsteam._native_pyo3"
    assert "pyo3/abi3-py311" in maturin["features"]
    assert maturin["python-packages"] == ["pyrmathsteam"]
    assert {"path": "pyrmathsteam/_lib/*", "format": "wheel"} in maturin["include"]
    assert (ROOT / "python" / maturin["manifest-path"]).is_file()
    for layer in ("_functions.py", "_native.py", "_errors.py", "_types.py"):
        assert (ROOT / "python/pyrmathsteam" / layer).is_file(), layer
    cargo = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    assert "abi3-py311" in cargo["dependencies"]["pyo3"]["features"]
    assert not (ROOT / "python/setup.py").exists()


def test_wheels_workflow_publishes_only_on_py_tag() -> None:
    """Scenario 'wheels workflow publishes only on a py-v tag'.

    The owner order of 2026-12-08 adds a publish job gated to py-v* tags with PyPI trusted
    publishing. The build jobs keep their platforms; no secret or token is used.
    """
    text = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    assert re.search(r"uses: PyO3/maturin-action@[0-9a-f]{40} ", text)
    pairs = re.findall(r"- os: (\S+)\n\s+archs?: (\S+)", text)
    assert tuple(pairs) == PLATFORMS, pairs
    assert "secrets." not in text
    assert 'tags: ["py-v*"]' in text
    assert "refs/tags/py-v" in text
    assert "url: https://pypi.org/p/pyrmathsteam" in text
    assert text.count("id-token: write") == 1
    publish = text[text.index("\n  publish:") :]
    assert "id-token: write" in publish
    assert "pypa/gh-action-pypi-publish@" in publish


def test_musllinux_wheels_are_built_for_the_musl_target() -> None:
    """The Linux step names its target, builds for musl and checks the NEEDED lines."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    assert "          target: ${{ matrix.archs }}\n" in text
    assert (
        "--target ${{ matrix.archs }}-unknown-linux-musl --target-dir ../target/musllinux"
        in text
    )
    assert 'RUSTFLAGS="-C target-feature=-crt-static" cargo build' in text
    assert (
        "target/musllinux/${{ matrix.archs }}-unknown-linux-musl/release/libricemath_steam_capi.so"
        in text
    )
    glibc_build = "cargo build --release --locked -p ricemath-steam-capi"
    assert glibc_build + " --target-dir ../target/${{ matrix.kind }}" in text
    check = text[
        text.index("- name: Check that the musllinux wheel objects") : text.index(
            "- name: macOS and Windows wheel"
        )
    ]
    assert "matrix.kind == 'musllinux'" in check
    assert "readelf -d" in check
    assert "libc" in check
    assert "ld-linux" in check
    assert "| while" not in check
    assert "Check the musllinux wheel file name" in text
    mac = text[
        text.index("- name: macOS and Windows wheel") : text.index(
            "- name: Replay and parity"
        )
    ]
    assert "target:" not in mac


def test_docs_describe_the_compiled_module() -> None:
    """Scenario 'docs describe the compiled module'."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    assert "the wheel uses the compiled pyo3 module" in text.lower()
    assert "## ctypes and pyo3 call overhead" in text.lower()
    assert re.search(r"\| ctypes \| [0-9.]+ ", text)
    assert re.search(r"\| pyo3 \| [0-9.]+ ", text)
