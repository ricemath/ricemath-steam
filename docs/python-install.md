# Install pyrmathsteam

## Python version

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
Each wheel has the tag `cp311-abi3-<platform>`.
Thus, one wheel for each platform serves CPython 3.11 and later.
The [wheel notes](python-wheels.md) list the platforms.

## Install from PyPI

Use a virtual environment.

On Linux and macOS, enter these commands:

```sh
python3 -m venv .venv
source .venv/bin/activate
python -m pip install --upgrade pip
pip install pyrmathsteam
```

On Windows, enter these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install --upgrade pip
pip install pyrmathsteam
```

## Check the installation

Run this command:

```sh
python -c "import pyrmathsteam as steam; print(steam.saturation_temperature(1.0))"
```

The command prints the boiling temperature at 1 MPa in K, about 453.036.

## Build from source

Use this procedure when no wheel matches your platform.
The release workflow builds wheels only.
It does not build a source distribution.

You need Git, Python 3.11 or later, and maturin 1.9 or later, but earlier than 2.
You need Rust from the `stable` channel, which `rust-toolchain.toml` sets (the crates need 1.85 or later).

The gate of the repository builds the wheel with these commands on Linux.
The gate also passes `--offline` to Cargo, so download the Rust dependencies first.

```sh
# Get the source code and the Rust dependencies.
git clone https://github.com/ricemath/ricemath-steam
cd ricemath-steam
cargo fetch --locked
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
# Build the C library and copy it into the package.
cargo build --offline --locked --release -p ricemath-steam-capi
mkdir -p python/pyrmathsteam/_lib
cp target/release/libricemath_steam_capi.so python/pyrmathsteam/_lib/
# Build the wheel and install it.
cd python
maturin build --release --offline --target-dir ../target/pyo3-wheel --out ../target/wheels -i python3
python3 -m pip install ../target/wheels/pyrmathsteam-*.whl
```

On macOS, the library file is `libricemath_steam_capi.dylib`.
On Windows, the library file is `ricemath_steam_capi.dll`.

## Use a C library that you built

The installed wheel uses its compiled module.
The compiled module does not load a separate C library.

The package uses its `ctypes` layer only when the compiled module is missing.
A source checkout on `PYTHONPATH` is an example.
The environment variable `RICEMATH_STEAM_LIB` then gives the path of the C library.

Run these commands in the repository root:

```sh
cargo build --release --locked -p ricemath-steam-capi
export PYTHONPATH="$PWD/python"
export RICEMATH_STEAM_LIB="$PWD/target/release/libricemath_steam_capi.so"
python3 -c "import pyrmathsteam; print(pyrmathsteam.__version__)"
```

Without the variable, the layer searches `pyrmathsteam/_lib/` first.
Then it searches `target/release/` of the checkout.
If the variable is set, the layer searches only that path.

If the layer finds no library, the import fails with `LibraryNotFoundError`, a subclass of `OSError`.
The last line of the error has this form:

```text
pyrmathsteam._types.LibraryNotFoundError: C library not found: RICEMATH_STEAM_LIB=<value>; wheel place <path>; default place <path>
```

## Uninstall

```sh
pip uninstall pyrmathsteam
```
