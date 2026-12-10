# pyrmathsteam wheels

The workflow [`.github/workflows/wheels.yml`](../.github/workflows/wheels.yml) builds the wheels with maturin.

## Platforms

| Operating system | CPU | Wheel platform tag | Python and ABI tag |
|---|---|---|---|
| Linux with glibc | x86_64 | `manylinux` | `cp311-abi3` |
| Linux with glibc | aarch64 | `manylinux` | `cp311-abi3` |
| Linux with musl | x86_64 | `musllinux_1_2` | `cp311-abi3` |
| Linux with musl | aarch64 | `musllinux_1_2` | `cp311-abi3` |
| macOS | x86_64 | `macosx` | `cp311-abi3` |
| macOS | arm64 | `macosx` | `cp311-abi3` |
| Windows | AMD64 | `win_amd64` | `cp311-abi3` |

An `abi3` wheel serves CPython 3.11 and later.

## Minimum system versions

- The musllinux wheels need musl 1.2 or later.
- The macOS wheels are built for macOS 11.0 or later.
- The workflow sets no glibc version. It uses the `auto` setting of maturin for manylinux.
  The file name of each wheel shows its glibc version.
- Each Linux wheel kind (manylinux, musllinux) is built in its own job from a clean checkout, so the
  two build containers never write the same file. The manylinux wheels are installed and tested in
  their job. A musllinux wheel cannot be installed on the glibc runner: its job checks the file
  name, builds the objects for the musl target (`<arch>-unknown-linux-musl`) and runs
  `readelf -d` on each shared object: the job fails when one needs `libc.so.6` or `ld-linux`. It then uploads the wheel.

## Contents

Each wheel holds these parts:

- the compiled pyo3 module `pyrmathsteam._native_pyo3`
- the C library in `pyrmathsteam/_lib/`
- the Python files of the package, which include the `ctypes` layer
- the type stub `__init__.pyi` and the marker file `py.typed`
- the licence files `LICENSE-MIT` and `LICENSE-APACHE`

## Runtime dependencies

The package has no runtime dependency.
It uses only the Python standard library.

## Source distribution

The workflow builds no source distribution.
Refer to [build from source](python-install.md#build-from-source).

## Releases

A release starts when someone pushes a tag `py-v<version>`.
The workflow builds the wheels.
Then it checks that the version in `python/pyproject.toml` agrees with the tag.
Then it publishes the wheels to PyPI with trusted publishing, without a token.
A manual run of the workflow only builds the wheels.
Refer to the [release procedure](python-release.md).
