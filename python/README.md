# pyrmathsteam

`pyrmathsteam` calculates the properties of water and steam in Python.
It is for engineers and scientists.
It uses IAPWS-IF97 and the IAPWS releases for viscosity, thermal conductivity and surface tension.

## Install

```sh
pip install pyrmathsteam
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The wheel has no runtime dependency.
The wheels are for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux)
- macOS x86_64 and arm64
- Windows AMD64

Read the [install guide](https://github.com/ricemath/ricemath-steam/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-steam/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-steam/blob/main/docs/python-notes.md).
Each wheel holds a compiled module and the C library in `pyrmathsteam/_lib/`.
If the compiled module is missing, the package uses the standard-library `ctypes` module to call the C library.

## Example

This example calculates a liquid water state and a boiling temperature.
It also catches an input that is out of range.

```python
import pyrmathsteam as steam

water = steam.state_pt(3.0, 300.0)  # pressure in MPa, temperature in K
print(f"density: {water.rho:.3f} kg/m^3")
print(f"enthalpy: {water.h:.3f} kJ/kg")
print(f"region: {steam.region_of(3.0, 300.0).name}")
print(f"boiling temperature at 1 MPa: {steam.saturation_temperature(1.0):.3f} K")
try:
    steam.state_pt(200.0, 300.0)
except steam.OutOfRangeError as error:
    print(f"out of range: {error.name}")
```

The example prints this output:

```text
density: 997.853 kg/m^3
enthalpy: 115.331 kJ/kg
region: LIQUID
boiling temperature at 1 MPa: 453.036 K
out of range: p
```

## What you can calculate

The units are: pressure `p` in MPa, temperature `t` in K, density `rho` in kg/m³.
Enthalpy `h` and internal energy `u` are in kJ/kg.
Entropy `s` is in kJ/(kg K).
The quality `x` has no unit.
A `State` has the fields `p`, `t`, `rho`, `v` (m³/kg), `u`, `h`, `s`, `cp`, `cv` (kJ/(kg K)) and `w` (m/s).
Each function also has an `_f32` form, for example `state_pt_f32`.

States from pressure and temperature:

- `state_pt`: the state, with automatic region selection
- `region_of`: the IF97 `Region`
- `thermal_coefficients_pt`: expansion (1/K), compressibility (1/MPa), Joule–Thomson (K/MPa)

States from pressure and enthalpy or entropy:

- `state_ph`, `state_ps`: the state
- `quality_ph`, `quality_ps`: the vapor mass fraction
- `wet_properties_px`: `v`, `u`, `h`, `s` of wet steam

Saturation:

- `saturation_pressure`, `saturation_temperature`: the saturation line
- `saturation_pressure_slope` (MPa/K), `saturation_temperature_slope` (K/MPa): the slopes
- `vaporization_enthalpy`: the enthalpy of vaporization (kJ/kg)
- `saturated_liquid`, `saturated_vapor`: saturated states up to 623.15 K
- `saturated_liquid_region3`, `saturated_vapor_region3`: saturated states from 623.15 K to the critical temperature

IF97 regions and boundaries:

- `region1`, `region2`: liquid and vapor states from `p` and `t`
- `region3`: dense fluid state from `rho` and `t`
- `region3_pt`: dense fluid state from `p` and `t`
- `region5`: high-temperature steam state from `p` and `t`
- `region5_ph`, `region5_ps`: region 5 states from `p` and `h`, or `p` and `s`
- `region5_thermal_coefficients`: expansion, compressibility, Joule–Thomson
- `b23_pressure`, `b23_temperature`: the boundary between regions 2 and 3

Transport and surface properties:

- `viscosity`: dynamic viscosity (Pa s), industrial form
- `thermal_conductivity_background`: conductivity (W/(m K)), without critical enhancement
- `surface_tension`: surface tension (N/m)

The [Python document](https://github.com/ricemath/ricemath-steam/blob/main/docs/python.md) lists the inputs and results of each function.

## Errors and number types

The package converts each argument with `float()`, so you can pass a `float` or an `int`.
The functions without a suffix use double precision (`f64`).
The `_f32` functions use single precision (`f32`) for inputs and outputs.
Numeric results are Python floats.

All calculation errors are subclasses of `SteamError`:

- `InvalidInputError` (also a `ValueError`): the input is not valid, for example NaN.
- `OutOfRangeError` (also a `ValueError`): the input is outside the range of the function.
- `NoValueError` (also an `ArithmeticError`): the calculation gives no value.
- `NullPointerError`: the C library got a null pointer.
- `PanicError`: the library had an internal error.
- `UnknownError`: the error kind is not known.

A `SteamError` has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
It also has the fields `expected`, `found`, `index`, `expected_value` and `found_value`, which can be `None`.
The package raises `LibraryNotFoundError` (an `OSError`) at import when it cannot find the C library.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-steam/blob/main/docs/validation-report.json) measures the Rust core, which does the calculations.
It records 5,960 property rows for each of `f64` and `f32`.
It compares results with an mpmath oracle at 60 digits and checks printed IAPWS verification values.
Its `worst` value is |result − oracle| / (epsilon × scale), which is not a relative error.
The report covers only its fixture points.
It does not measure these 15 functions: `region3_pt`, `saturated_liquid_region3`, `saturated_vapor_region3`,
`saturation_pressure_slope`, `saturation_temperature_slope`, `vaporization_enthalpy`,
`region5_thermal_coefficients`, `region5_ph`, `region5_ps`, `state_ph`, `state_ps`,
`thermal_coefficients_pt`, `quality_ph`, `quality_ps` and `wet_properties_px`.
Other tests of the Rust core check these functions.
Region 3 near the critical point is ill-conditioned.

## Rust core

The package calls the Rust crate [`ricemath-steam`](https://crates.io/crates/ricemath-steam).

## Licence

`MIT OR Apache-2.0`.
The package contains the files `LICENSE-MIT` and `LICENSE-APACHE`.
