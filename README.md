# ricemath-steam

This crate calculates the properties of water and steam in Rust.
It is for engineers and scientists.
It uses IAPWS-IF97 and the IAPWS releases for viscosity, thermal conductivity and surface tension.
The inputs include pressure (MPa), temperature (K) and density (kg/m³).

- It supports `no_std`.
- It allocates nothing.
- It has no unsafe code.
- It accepts `f32` and `f64`.
- It gives the same bits on every platform, because all transcendental math uses `libm`.
- Its only dependency is `libm`.

## Install

```sh
cargo add ricemath-steam
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-steam = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.

## Example

This example calculates a liquid water state and a steam state from pressure and temperature.
Import all of these items from the crate root.

```rust
use ricemath_steam::{Error, Region, region_of, saturation_temperature, state_pt};
let water = state_pt(3.0_f64, 300.0)?; // MPa, K
let steam = state_pt(1.0_f64, 500.0)?;
let boiling = saturation_temperature(1.0_f64)?; // K
assert_eq!(region_of(water.p, water.t)?, Region::One);
assert_eq!(region_of(steam.p, steam.t)?, Region::Two);
assert!(water.h > water.u); // kJ/kg
assert!(steam.rho < water.rho); // kg/m³
assert!(boiling < steam.t);
Ok::<(), Error>(())
```

Put this code in a function that returns `Result<(), Error>`.
The test [`readme_quick_start_block_1`](tests/doc_examples.rs) runs the same code.

## What you can calculate

Use the [guide index and “Which function do I need?” map](docs/guide/index.md) to select a calculation.

- [Water and steam states from pressure and temperature](docs/guide/water-steam-state-from-pressure-temperature.md): enthalpy, entropy, density, heat capacities and speed of sound.
- [Saturation pressure, boiling temperature and saturated states](docs/guide/saturation-pressure-and-boiling-temperature.md): the liquid–vapor saturation line.
- [Dense water states from density and temperature](docs/guide/water-state-from-density-temperature.md): IF97 region 3.
- [An IF97 region and the B23 boundary](docs/guide/if97-region-and-b23-boundary.md): select an equation for a pressure and temperature.
- [Water viscosity, thermal conductivity and surface tension](docs/guide/water-viscosity-conductivity-surface-tension.md): IAPWS transport and surface correlations.

## Functions and units

Each function at the [crate root](src/lib.rs) returns `Result<…, Error>`.
Each function accepts `f32` and `f64` through `Float`.
The units follow IF97: MPa and kJ, not Pa and J.

A `State<T>` contains these fields:

- pressure `p` (MPa) and temperature `t` (K)
- density `rho` (kg/m³) and specific volume `v` (m³/kg)
- specific internal energy `u` and enthalpy `h` (kJ/kg)
- specific entropy `s` and heat capacities `cp`, `cv` (kJ/(kg K))
- speed of sound `w` (m/s)

Each `State` in the tables has all of these fields and units.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `region1` | Liquid `State` (units above) | `p` (MPa), `t` (K) | IF97 region 1; 0 < p ≤ 100; 273.15 ≤ t ≤ 623.15; saturation side unchecked. |
| `region2` | Vapor `State` (units above) | `p` (MPa), `t` (K) | IF97 region 2; 0 < p ≤ 100; 273.15 ≤ t ≤ 1073.15; saturation side and B23 unchecked. |
| `region3` | Dense water `State` (units above) | `rho` (kg/m³), `t` (K) | IF97 Helmholtz equation; rho > 0; 623.15 ≤ t ≤ 863.15; region boundaries unchecked. |
| `region5` | High-temperature `State` (units above) | `p` (MPa), `t` (K) | IF97 region 5; 0 < p ≤ 50; 1073.15 ≤ t ≤ 2273.15. |
| `saturation_pressure` | Saturation pressure (MPa) | `t` (K) | IF97 region 4; 273.15 ≤ t ≤ 647.096. |
| `saturation_temperature` | Boiling / saturation temperature (K) | `p` (MPa) | IF97 region 4; 0.000611212 ≤ p ≤ 22.064. |
| `b23_pressure` | Boundary pressure (MPa) | `t` (K) | IF97 regions 2–3 boundary; 623.15 ≤ t ≤ 863.15. |
| `b23_temperature` | Boundary temperature (K) | `p` (MPa) | IF97 regions 2–3 boundary; 16.5291643 ≤ p ≤ 100. |
| `region_of` | `Region` (dimensionless) | `p` (MPa), `t` (K) | 0 < p ≤ 100; 273.15 ≤ t ≤ 2273.15; p ≤ 50 above 1073.15 K. |
| `state_pt` | Selected `State` (units above) | `p` (MPa), `t` (K) | Same input envelope as `region_of`; region 3 returns `OutOfRange` on `p`. |
| `saturated_liquid` | Saturated liquid `State` (units above) | `t` (K) | 273.15 ≤ t ≤ 623.15; evaluates region 1 at saturation pressure. |
| `saturated_vapor` | Saturated vapor `State` (units above) | `t` (K) | 273.15 ≤ t ≤ 623.15; evaluates region 2 at saturation pressure. |
| `surface_tension` | Surface tension (N/m) | `t` (K) | IAPWS R1-76(2014); 273.15 ≤ t ≤ 647.096; zero at the critical temperature. |
| `viscosity` | Dynamic viscosity (Pa s) | `rho` (kg/m³), `t` (K) | IAPWS 2008 industrial form, mu2 = 1; rho ≥ 0; 273.15 ≤ t ≤ 1173.15. |
| `thermal_conductivity_background` | Background conductivity (W/(m K)) | `rho` (kg/m³), `t` (K) | IAPWS 2011 without critical enhancement; rho ≥ 0; 273.15 ≤ t ≤ 1173.15. |

### Extra functions

The crate has 15 extra functions. It has 30 public functions in all.
Call an extra function by its module path, for example `ricemath_steam::select::state_ph`.

| Module | Extra function | Returns (units) | Inputs (units) |
|---|---|---|---|
| `region3` | `region3_pt` | `State` | `p` (MPa), `t` (K) |
| `region3` | `saturated_liquid_region3`, `saturated_vapor_region3` | Saturated `State` above 623.15 K | `t` (K) |
| `region4` | `saturation_pressure_slope` | dp/dT (MPa/K) | `t` (K) |
| `region4` | `saturation_temperature_slope` | dT/dp (K/MPa) | `p` (MPa) |
| `region4` | `vaporization_enthalpy` | kJ/kg | `t` (K) |
| `region5` | `region5_thermal_coefficients` | expansion (1/K), compressibility (1/MPa), Joule–Thomson (K/MPa) | `p` (MPa), `t` (K) |
| `region5` | `region5_ph`, `region5_ps` | `State` | `p` (MPa), `h` (kJ/kg) or `s` (kJ/(kg K)) |
| `select` | `state_ph`, `state_ps` | `State` | `p` (MPa), `h` (kJ/kg) or `s` (kJ/(kg K)) |
| `select` | `thermal_coefficients_pt` | expansion (1/K), compressibility (1/MPa), Joule–Thomson (K/MPa) | `p` (MPa), `t` (K) |
| `select` | `quality_ph`, `quality_ps` | vapor quality (unitless, 0 to 1) | `p` (MPa), `h` (kJ/kg) or `s` (kJ/(kg K)) |
| `select` | `wet_properties_px` | `v` (m³/kg), `u`, `h` (kJ/kg), `s` (kJ/(kg K)) | `p` (MPa), `x` (unitless) |

`state_ph`, `state_ps`, `region5_ph` and `region5_ps` solve the forward equations by bisection.
They are not the IF97 backward equations.

## Errors and number types

[`Error`](src/error.rs) is non-exhaustive. Functions check the arguments in signature order.

- `InvalidInput { name, reason }`: an input is NaN, infinity or not positive. Transport density can be zero. A negative density is invalid.
- `OutOfRange { name, reason }`: a finite, valid argument is outside the bounds of the equation. `state_pt` also returns this on `p` in region 3. In that case, use `region3` with density and temperature.
- `NoValue { reason }`: a result is not finite in the output type. An example is the speed of sound of an unstable state.

Use `3.0_f64` or `3.0_f32` to select the type.
All arguments of one call have that type.
Both types calculate in `f64` and round the results at the end.
Range bounds round to the input type.
Thus the crate accepts an `f32` that equals the `f32` form of a bound.

The direct region equations check their numeric limits.
They do not check every physical region boundary.
For transport functions, you must make sure that the density and temperature pair is physically valid.
Viscosity uses the industrial form.
Background conductivity omits the critical enhancement.
Thus the true conductivity is larger near the critical point.
`saturated_liquid` and `saturated_vapor` stop at 623.15 K.
`saturated_liquid_region3` and `saturated_vapor_region3` cover 623.15 K to the critical temperature.

See [the design and scope](PLAN.md) for the limits.

## Accuracy and validation

[The validation report](docs/validation-report.json) records 5,960 property rows for each type.
These include 756 error rows for `f64` and 799 for `f32`.
The report counts each field separately, not each unique input point.

- Route O compares results with an mpmath oracle at 60 digits.
- Route S checks that oracle at 100 digits, with separate derivatives or root solves. See [the validation plan](PLAN.md).
- Route T checks the printed IAPWS verification values: 97 checks for `f64` and 65 for `f32`.
- Route P checks monotonicity, thermodynamic identities and round trips in Rust tests.

The `worst` value in the report is |result − oracle| / (epsilon × scale).
It is not a relative error.
Fixture bounds are `k × epsilon × scale`. The plan gives the rules for the scale and `k`.
These measurements cover the fixture points, not all inputs.
Region 3 near the critical point is ill-conditioned.
Automatic checks examine the fixtures and the generator hashes.

Not measured by the report:

- The 15 extra functions have no fixture key and no route O value in the report. These are `region3_pt`, `saturated_liquid_region3`, `saturated_vapor_region3`, `saturation_pressure_slope`, `saturation_temperature_slope`, `vaporization_enthalpy`, `region5_thermal_coefficients`, `region5_ph`, `region5_ps`, `state_ph`, `state_ps`, `thermal_coefficients_pt`, `quality_ph`, `quality_ps` and `wet_properties_px`.
- Fresh points, round trips and identities in `tests/sverif.rs` check these functions.
- The report does not measure inputs between the fixture points, or speed.

## Other languages

The C library gives the bits of the Rust result and uses `unsafe` only at the C boundary.

### Python

The repository of this crate also contains a binding over the C library for Python, the `python/pyrmathsteam` package in `f64` and `f32`.
The package uses standard-library ctypes to call the C library.
Its PyPI name is `pyrmathsteam` (`pip install pyrmathsteam`), a platform wheel.
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the C library for C, in `f64` and `f32`, also without `std`.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a complete port for WebAssembly and JavaScript, with a plain C ABI, for Node and browsers.
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).
JavaScript install: `npm install @ricemath/steam` (Node 22 or later).

### Go

The repository of this crate also contains a complete port for Go, in `float32` and `float64`, with the standard library only.
Status: complete, not yet published.
Install: `go get ricemath.com/steam@latest`. Documentation: https://pkg.go.dev/ricemath.com/steam.
See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl, `Math::RiceMath::Steam`, which uses FFI::Platypus.
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a complete port for Excel, as an Office add-in.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

- [Excel add-in](docs/excel.md)

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel, as an XLL add-in.
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave, through a MEX gateway.
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

[The specs](spec/), [provenance](PROVENANCE.md) and [NOTICE](NOTICE) record these sources.
All release citations have `read: none` and `locator: missing`.
The coefficients and verification values came from memory, and were checked against each other.
Nobody read the source documents.

| Source | Quantity or method | Recorded read state | Locator |
|---|---|---|---|
| IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam | IAPWS-IF97 thermodynamic properties, saturation and B23 | `none` | `missing` |
| IAPWS R12-08, Release on the IAPWS Formulation 2008 for the Viscosity of Ordinary Water Substance | Industrial dynamic viscosity | `none` | `missing` |
| IAPWS R15-11, Release on the IAPWS Formulation 2011 for the Thermal Conductivity of Ordinary Water Substance | Background thermal conductivity | `none` | `missing` |
| IAPWS R1-76(2014), Revised Release on Surface Tension of Ordinary Water Substance | Water–vapor surface tension | `none` | `missing` |

The [NOTICE](NOTICE) also records mpmath and numpy (BSD-3-Clause), which the fixture generator uses.
It records `libm` (MIT OR Apache-2.0), the Rust dependency.

Licence: MIT OR Apache-2.0, as [Cargo.toml](Cargo.toml) declares.
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
