# ricemath-steam

Water and steam properties in Rust for `f32` and `f64` by IAPWS-IF97: region 1 (liquid), region 2 (vapor),
region 3 (near the critical point, by density and temperature), region 5 (high temperature), the saturation
line, the boundary of regions 2 and 3, the region of a point and the state at a pressure and a temperature;
with the IAPWS viscosity (2008), the thermal conductivity without its critical enhancement (2011) and the
surface tension. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All release 0.1 rows are done. Nothing is on crates.io yet; the crate keeps `publish = false`.
The owner performs the first publish using [the release checklist](docs/release-checklist-0.1.md).

Every function is checked against an mpmath oracle at 60 digits (a second computation at 100 digits must
agree), against the verification values of the IAPWS releases, and by properties. Units are those of IF97:
pressure in MPa, temperature in K, energies in kJ/kg.

```rust
use ricemath_steam::{region1, saturation_temperature, state_pt};

let s = region1(3.0_f64, 300.0).unwrap(); // h = 115.331 kJ/kg
let t = saturation_temperature(0.1_f64).unwrap(); // 372.756 K
let steam = state_pt(1.0_f64, 500.0).unwrap();
assert!(steam.h > steam.u);
```

## Functions

Measured route O errors from [the validation report](docs/validation-report.json):
`worst = |result - oracle| / (epsilon × scale)`, using the epsilon of the result type
and the fixture scale described in `PLAN.md`. These are scaled errors, not relative errors
or fractions of the allowed bound `k`. State functions show the maximum over all reported fields;
`region_of` reports zero for exact region classifications. Measurements cover fixture points,
not every input in the stated range. Region 3 near the critical point is ill-conditioned.

| Function | What it gives | Stated range | Route O f64 | Route O f32 |
|---|---|---|---:|---:|
| `region1` | the state of liquid water in region 1 of IAPWS-IF97 at (p, t) | 0 < p ≤ 100 MPa; 273.15 ≤ t ≤ 623.15 K; saturation side unchecked | `8.791e+02` | `4.853e-01` |
| `region2` | the state of steam in region 2 of IAPWS-IF97 at (p, t) | 0 < p ≤ 100 MPa; 273.15 ≤ t ≤ 1073.15 K; saturation side and B23 unchecked | `2.318e+01` | `4.741e-01` |
| `region3` | the state of water in region 3 of IAPWS-IF97 at (rho, t) | rho > 0; 623.15 ≤ t ≤ 863.15 K; region boundaries unchecked | `2.218e+06` | `4.719e-01` |
| `region5` | the state of steam in region 5 of IAPWS-IF97 at (p, t) | 0 < p ≤ 50 MPa; 1073.15 ≤ t ≤ 2273.15 K | `2.430e+00` | `4.724e-01` |
| `saturation_pressure` | Saturation pressure of water (IF97 region 4) | 273.15 ≤ t ≤ 647.096 K | `3.001e+01` | `3.690e-01` |
| `saturation_temperature` | Saturation temperature of water (IF97 region 4) | 0.000611213 ≤ p ≤ 22.064 MPa | `2.739e+02` | `3.950e-01` |
| `b23_pressure` | Pressure on the boundary of IF97 regions 2 and 3 | 623.15 ≤ t ≤ 863.15 K | `1.597e+01` | `4.496e-01` |
| `b23_temperature` | Temperature on the boundary of IF97 regions 2 and 3 | 16.5291643 ≤ p ≤ 100 MPa | `0.000e+00` | `3.766e-01` |
| `region_of` | IF97 region of a point (p, t) | 0 < p ≤ 100 MPa; 273.15 ≤ t ≤ 2273.15 K; p ≤ 50 MPa above 1073.15 K | `0.000e+00` | `0.000e+00` |
| `state_pt` | State at (p, t) outside region 3 | region_of range outside region 3; region 3 returns Error::OutOfRange | `8.791e+02` | `4.853e-01` |
| `saturated_liquid` | Saturated liquid state | 273.15 ≤ t ≤ 623.15 K | `1.493e+03` | `4.713e-01` |
| `saturated_vapor` | Saturated vapor state | 273.15 ≤ t ≤ 623.15 K | `3.432e+02` | `4.254e-01` |
| `surface_tension` | the surface tension of water against its vapor (N/m) | 273.15 ≤ t ≤ 647.096 K; zero at critical temperature | `2.141e+02` | `3.548e-01` |
| `viscosity` | the viscosity of water and steam (Pa s), IAPWS 2008 for industrial use | rho ≥ 0; 273.15 ≤ t ≤ 1173.15 K; caller checks physical state | `4.867e+01` | `4.038e-01` |
| `thermal_conductivity_background` | the thermal conductivity of water and steam without the critical enhancement (W/(m K)), IAPWS 2011 | rho ≥ 0; 273.15 ≤ t ≤ 1173.15 K; true conductivity larger near critical point | `2.050e+02` | `4.517e-01` |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
