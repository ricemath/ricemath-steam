# pyrmathsteam

`pyrmathsteam` is the Python package of the ricemath-steam Rust crate. It calls the crate's C library
with the standard-library `ctypes` module. The platform wheel holds the C library in `pyrmathsteam/_lib/`.

```sh
pip install pyrmathsteam
python -c "import pyrmathsteam; print(pyrmathsteam.saturation_pressure(373.15))"
```

Licence: MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
