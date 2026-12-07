# Copyright (c) 2026 Kevin J. Rice
"""Build the platform wheel `pyrmsteam`: compile the Rust C library and put it in `pyrmsteam/_lib/`.

The metadata is in `pyproject.toml`. This file adds the Cargo build and the platform tag only.
"""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
TARGET = ROOT / "target"


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_steam_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_steam_capi.dylib"
    return "libricemath_steam_capi.so"


def release_dir() -> Path:
    """Return the Cargo release folder, under `target/<triple>/` if `CARGO_BUILD_TARGET` is set."""
    triple = os.environ.get("CARGO_BUILD_TARGET")
    return TARGET / triple / "release" if triple else TARGET / "release"


class BuildPyWithLibrary(build_py):
    """Run the release build of the C library and copy it into the build copy of `_lib/`."""

    def run(self) -> None:
        """Build the Python files, then the C library, and copy the library into the build."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            msg = "cargo is not on PATH: the wheel needs the Rust C library"
            raise RuntimeError(msg)
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [
                cargo,
                "build",
                "--release",
                "--locked",
                "--manifest-path",
                manifest,
                "-p",
                "ricemath-steam-capi",
            ]
        )
        source = release_dir() / library_name()
        if not source.is_file():
            msg = f"the Cargo build made no {source}"
            raise FileNotFoundError(msg)
        destination = Path(self.build_lib) / "pyrmsteam" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: any Python 3, no CPython ABI, one platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag of the build and replace the Python and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution that holds a native library, so the wheel is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Return True: the package holds a compiled C library."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
    options={
        "build": {"build_base": str(TARGET / "python-build")},
        "egg_info": {"egg_base": str(TARGET / "python-build")},
    },
)
