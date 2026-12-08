# ricemath-steam

Compute water and steam properties in Rust with IAPWS-IF97 and the IAPWS viscosity, thermal conductivity and surface tension releases, for engineers and scientists using pressure (MPa), temperature (K) and density (kg/m³).

## What you can compute

See the [guide index and “Which function do I need?” map](docs/guide/index.md) to choose a calculation.

- [Compute water and steam states from pressure and temperature](docs/guide/water-steam-state-from-pressure-temperature.md): enthalpy, entropy, density, heat capacities and speed of sound.
- [Compute saturation pressure, boiling temperature and saturated states](docs/guide/saturation-pressure-and-boiling-temperature.md): the liquid–vapor saturation line.
- [Compute dense water states from density and temperature](docs/guide/water-state-from-density-temperature.md): IF97 region 3.
- [Find an IF97 region and the B23 boundary](docs/guide/if97-region-and-b23-boundary.md): choose an equation for a pressure and temperature.
- [Compute water viscosity, thermal conductivity and surface tension](docs/guide/water-viscosity-conductivity-surface-tension.md): IAPWS transport and surface correlations.

## Install and compute a water or steam state

Version 0.1.0 is ready for the owner to publish; it is not yet on crates.io and retains `publish = false`.
Use the local checkout now: `ricemath-steam = { path = "path/to/ricemath-steam" }` in your Cargo dependencies.
After publication, use:

```toml
[dependencies]
ricemath-steam = "0.1.0"
```

Compute liquid water and steam states from pressure and temperature. All imports use the crate root.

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

This block is a function body returning `Result<(), Error>`; the matching runnable test is
[`readme_quick_start_block_1`](tests/doc_examples.rs).

## Find a function and its units

Every function exported at the [crate root](src/lib.rs) returns `Result<…, Error>` and accepts
both `f32` and `f64` through `Float`. Units follow IF97: MPa and kJ rather than Pa and J.

A `State<T>` contains pressure `p` (MPa), temperature `t` (K), density `rho` (kg/m³),
specific volume `v` (m³/kg), specific internal energy `u` and enthalpy `h` (kJ/kg),
specific entropy `s` and heat capacities `cp`, `cv` (kJ/(kg K)), and speed of sound `w` (m/s).
Every table entry returning `State` includes all these fields and units.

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

The crate has 15 extra functions (30 public functions in all), called by module path
(for example `ricemath_steam::select::state_ph`):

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

`state_ph`, `state_ps`, `region5_ph` and `region5_ps` solve the forward equations by bisection; they are not the IF97 backward equations.

## Handle errors and choose a float type

[`Error`](src/error.rs) is non-exhaustive. Functions check arguments in signature order:

- `InvalidInput { name, reason }`: NaN, infinity or nonpositive input. Transport density may be zero; negative density is invalid.
- `OutOfRange { name, reason }`: a finite valid argument outside the equation's bounds. `state_pt` also returns this on `p` in region 3; use `region3` with density and temperature.
- `NoValue { reason }`: a computed result is not finite in the output type, for example the speed of sound of an unstable state.

Use `3.0_f64` or `3.0_f32` to select the type; all arguments of one call use that type.
Both types compute in `f64` and round results at the end. Range bounds round to the input type,
so an `f32` equal to the `f32` representation of a bound is accepted.

The direct region equations check their numeric envelopes, not every physical region boundary.
Transport functions leave the physical validity of the density–temperature pair to the caller.
Viscosity uses the industrial form; background conductivity omits the critical enhancement,
so true conductivity is larger near the critical point. `saturated_liquid` and `saturated_vapor` stop at 623.15 K; `saturated_liquid_region3` and `saturated_vapor_region3` cover 623.15 K to the critical temperature.

For `no_std`, set `default-features = false` on the dependency. The core allocates nothing,
forbids unsafe code and uses only `libm`. See [the design and scope](PLAN.md) for limits.

## Understand accuracy and validation

[The validation report](docs/validation-report.json) records 5,960 property rows per type, including 756 error rows for `f64` and 799 for `f32`; these count fields separately, not unique input points.
Route O compares results with an mpmath oracle at 60 digits; route S checks it at 100 digits with separate derivatives or root solves, as described in [the validation plan](PLAN.md).
Route T checks printed IAPWS verification values: 97 checks for `f64` and 65 for `f32`; route P checks monotonicity, thermodynamic identities and round trips in Rust tests.
The report's `worst` is |result − oracle| / (epsilon × scale), not relative error; fixture bounds use `k × epsilon × scale`, with the scale and `k` rules in the plan.
These measurements cover fixture points, not all inputs; region 3 near the critical point is ill-conditioned. Fixtures and generator hashes are checked by the gate.

Not measured by the report:

- The 15 extra functions (`region3_pt`, `saturated_liquid_region3`, `saturated_vapor_region3`, `saturation_pressure_slope`, `saturation_temperature_slope`, `vaporization_enthalpy`, `region5_thermal_coefficients`, `region5_ph`, `region5_ps`, `state_ph`, `state_ps`, `thermal_coefficients_pt`, `quality_ph`, `quality_ps`, `wet_properties_px`) have no fixture key and no route O value in the report; fresh points, round trips and identities in `tests/sverif.rs` check them.
- Inputs between the fixture points, and speed.

## C library

The C library `capi/` gives every function to C in f64 and f32, also without `std`, with the bits of the Rust result.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code. It is not published. See
[docs/c-api.md](docs/c-api.md).

## JavaScript and WebAssembly

The workspace member `wasm/` builds a WebAssembly module with a plain C ABI, and `wasm/js/` is an ES module wrapper for Node and browsers. Neither is published. See [docs/wasm.md](docs/wasm.md).

A pure Go port of every function is in `go/` (package `steam`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
The Perl binding `Math::RiceMath::Steam` uses FFI::Platypus and the C library; see [docs/perl.md](docs/perl.md).
- MATLAB/Octave functions use the C library through a MEX gateway; see [docs/matlab.md](docs/matlab.md).
- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)

## Python

The `python/pyrmathsteam` package uses standard-library ctypes to call the C library in f64 and f32.
Its PyPI package is `pyrmathsteam` (`pip install pyrmathsteam`), a platform wheel. See [docs/python.md](docs/python.md).

## Citations and licence

The following sources are recorded in [the specs](spec/), [provenance](PROVENANCE.md) and [NOTICE](NOTICE).
All release citations have `read: none` and `locator: missing`: coefficients and verification
values were recalled and checked against each other; the source documents were not read.

| Source | Quantity or method | Recorded read state | Locator |
|---|---|---|---|
| IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam | IAPWS-IF97 thermodynamic properties, saturation and B23 | `none` | `missing` |
| IAPWS R12-08, Release on the IAPWS Formulation 2008 for the Viscosity of Ordinary Water Substance | Industrial dynamic viscosity | `none` | `missing` |
| IAPWS R15-11, Release on the IAPWS Formulation 2011 for the Thermal Conductivity of Ordinary Water Substance | Background thermal conductivity | `none` | `missing` |
| IAPWS R1-76(2014), Revised Release on Surface Tension of Ordinary Water Substance | Water–vapor surface tension | `none` | `missing` |

The [NOTICE](NOTICE) also records mpmath and numpy (BSD-3-Clause), used by the fixture generator,
and `libm` (MIT OR Apache-2.0), the Rust dependency.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
