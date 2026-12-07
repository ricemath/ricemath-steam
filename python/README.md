# pyrmsteam

`pyrmsteam` is the Python package of the ricemath-steam Rust crate. It calls the crate's C library
with the standard-library `ctypes` module. The platform wheel holds the C library in `pyrmsteam/_lib/`.

```sh
pip install pyrmsteam
python -c "import pyrmsteam; print(pyrmsteam.saturation_pressure(373.15))"
```

Licence: MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
