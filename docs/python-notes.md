# pyrmathsteam: notes for Python users

The [Python document](python.md) lists the inputs and results of each function.

## Number types

The package converts each argument with `float()`.
Thus, you can pass a `float`, an `int` or other values that `float()` accepts.
The results are Python floats.

```python
import pyrmathsteam as steam

assert steam.state_pt(3, 300) == steam.state_pt(3.0, 300.0)
```

## Single precision

Each function also has a form with the suffix `_f32`, for example `state_pt_f32`.
That form uses `f32` for the inputs and the calculation.
It returns Python floats, which hold the `f32` values.

```python
import pyrmathsteam as steam

single = steam.saturation_pressure_f32(373.15)
double = steam.saturation_pressure(373.15)
assert type(single) is float
assert single != double
```

## One value for each argument

Each argument is one number.
The functions do not accept a list, a tuple or an array.
Use a loop or a list comprehension for many values.

```python
import pyrmathsteam as steam

boiling = [steam.saturation_temperature(p) for p in (0.1, 1.0, 10.0)]
assert len(boiling) == 3
try:
    steam.saturation_temperature([0.1, 1.0])
except TypeError:
    pass
else:
    raise AssertionError
```

## Result types

A state is a frozen `State` dataclass with ten fields.
`region_of` returns a `Region`, which is an `IntEnum`.
Some functions return a tuple, for example `wet_properties_px` returns `v`, `u`, `h` and `s`.

```python
import dataclasses

import pyrmathsteam as steam

water = steam.state_pt(3.0, 300.0)
assert len(dataclasses.astuple(water)) == 10
assert steam.region_of(3.0, 300.0) is steam.Region.LIQUID
v, u, h, s = steam.wet_properties_px(1.0, 0.5)
```

## NaN and infinity

NaN and infinity are not valid inputs.
The function raises `InvalidInputError`.

```python
import math

import pyrmathsteam as steam

for bad in (math.nan, math.inf):
    try:
        steam.state_pt(bad, 300.0)
    except steam.InvalidInputError as error:
        assert error.name == "p"
    else:
        raise AssertionError
```

## Errors

Each calculation error is a subclass of `SteamError`.
The class agrees with the kind of the C status code, which is `status & 255`.

| Class | Also a | C kind | Rust `Error` |
|---|---|---|---|
| `InvalidInputError` | `ValueError` | 1 | `InvalidInput` |
| `OutOfRangeError` | `ValueError` | 2 | `OutOfRange` |
| `NoValueError` | `ArithmeticError` | 3 | `NoValue` |
| `NullPointerError` | none | 4 | none |
| `PanicError` | none | 5 | none |
| `UnknownError` | none | 6 and other kinds | none |

The error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
`position` is the index of the argument, and the first index is 0.

```python
import pyrmathsteam as steam

try:
    steam.state_pt(200.0, 300.0)
except ValueError as error:
    assert isinstance(error, steam.OutOfRangeError)
    assert (error.kind, error.name, error.position) == (2, "p", 0)
else:
    raise AssertionError
```

## Keyword arguments

You can pass each argument by position or by name.
No argument has a default value.

```python
import pyrmathsteam as steam

assert steam.region3(t=650.0, rho=500.0) == steam.region3(500.0, 650.0)
```

## Threads and the GIL

The compiled module releases the GIL during the calculation.
The `ctypes` layer also releases the GIL while the C function runs.
The conversion of arguments and results holds the GIL.
You can call the functions from more than one thread.

```python
from concurrent.futures import ThreadPoolExecutor

import pyrmathsteam as steam

with ThreadPoolExecutor() as pool:
    results = list(pool.map(steam.saturation_temperature, [1.0] * 8))
assert results == [steam.saturation_temperature(1.0)] * 8
```

## Compiled module or ctypes layer

The package uses the compiled pyo3 module when it is present.
If the module is missing, the package uses the `ctypes` layer over the C library.
Both give the same names, signatures, results and error classes.
The module name of a function shows which one is in use.

```python
import pyrmathsteam as steam

# "pyrmathsteam._native_pyo3" is the compiled module; "pyrmathsteam._functions" is ctypes.
print(steam.region1.__module__)
```

## Version

`pyrmathsteam.__version__` is the version of the Rust crate `ricemath-steam`.

## Differences from the Rust API

The units are the same as in Rust.
These points are different:

- All functions are in one namespace. Rust puts them in modules such as `region4` and `select`.
- Rust functions are generic over `f32` and `f64`. Python has two names, with and without `_f32`.
- Rust returns a `Result`. Python returns the value or raises an exception.
- The Python `Region` names are `LIQUID`, `STEAM`, `DENSE_FLUID` and `HIGH_TEMPERATURE_STEAM`.
  The Rust names are `One`, `Two`, `Three` and `Five`.
- Where Rust returns an array, Python returns a tuple.

```python
import pyrmathsteam as steam

assert [int(region) for region in steam.Region] == [1, 2, 3, 5]
```
