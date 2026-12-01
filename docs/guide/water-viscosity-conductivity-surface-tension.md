# Compute water viscosity, thermal conductivity and surface tension

Compute water and steam dynamic viscosity (Pa s), background thermal conductivity (W/(m K)) and water–vapor surface tension (N/m) with the IAPWS 2008, 2011 and R1-76(2014) correlations. Use density (kg/m³) and temperature (K) for transport properties, or temperature alone for surface tension.

## Compute transport properties from a water state

Run this as a function body returning `Result<(), Error>`, or see `water_viscosity_conductivity_surface_tension_block_1` in [the runnable tests](../../tests/doc_examples.rs).

```rust
use ricemath_steam::{Error, state_pt, surface_tension};
use ricemath_steam::{thermal_conductivity_background, viscosity};
use std::io::{self, Write};
let water = state_pt(3.0_f64, 300.0)?; // MPa, K
let mu = viscosity(water.rho, water.t)?; // Pa s
let lambda = thermal_conductivity_background(water.rho, water.t)?; // W/(m K)
let sigma = surface_tension(water.t)?; // N/m, water against its vapor
assert!(mu > 0.0 && lambda > 0.0 && sigma > 0.0);
writeln!(io::stdout(), "mu = {mu} Pa s; lambda = {lambda} W/(m K)").unwrap();
writeln!(io::stdout(), "sigma = {sigma} N/m").unwrap();
Ok::<(), Error>(())
```

The transport properties use the selected state's density. Surface tension describes the water–vapor interface at the given temperature; it is not a bulk property of that pressurized state.

## Inputs for transport and surface correlations

| Input and function | Unit | Valid numeric range | Outside it |
|---|---|---|---|
| `rho`, `viscosity`, `thermal_conductivity_background` | kg/m³ | Finite, rho ≥ 0; no upper bound checked | `InvalidInput` |
| `t`, `viscosity`, `thermal_conductivity_background` | K | 273.15 ≤ t ≤ 1173.15 | Nonpositive/nonfinite: `InvalidInput`; otherwise `OutOfRange` |
| `t`, `surface_tension` | K | 273.15 ≤ t ≤ 647.096 | Nonpositive/nonfinite: `InvalidInput`; otherwise `OutOfRange` |

Zero density gives the dilute-gas limit of the transport correlations. The caller must establish the physical validity of a density–temperature pair.

## Handle errors

Use `?` as above or match `Error::InvalidInput { name, .. }` and `Error::OutOfRange { name, .. }` to correct the named input. Transport functions check density before temperature.
`NoValue { .. }` means the computed result is not finite in the output type. `Error` is non-exhaustive; include a wildcard arm when matching it.

## Accuracy at the validated points

Route O errors from the [validation report](../validation-report.json):

| Function | f64 worst | f32 worst |
|---|---:|---:|
| `viscosity` | 4.867e1 | 4.038e-1 |
| `thermal_conductivity_background` | 2.050e2 | 4.517e-1 |
| `surface_tension` | 2.141e2 | 3.548e-1 |

`worst = |result − oracle| / (epsilon × scale)`, not relative error. See the [plan](../../PLAN.md) for scales and bounds. Measurements cover fixture points, not every input, and validate the implemented forms below.

## Pitfalls near the critical point

Viscosity uses the IAPWS R12-08 industrial form with critical enhancement factor `mu2 = 1`.
Conductivity uses IAPWS R15-11 background terms only; it omits the critical enhancement `lambda2`. Near the critical point the true conductivity is larger.
Surface tension uses IAPWS R1-76(2014) and is zero at the critical temperature, 647.096 K. Do not extrapolate it above that temperature.
Use kelvin, not Celsius, and density, not pressure, for the transport inputs. Dynamic viscosity is not kinematic viscosity.
Both float types compute in f64 and round at the end; bounds round to the input type. The rounded f32 critical-temperature input also returns zero surface tension.

## Related calculations

- [Compute a density from pressure and temperature](water-steam-state-from-pressure-temperature.md) or [use a known region 3 density](water-state-from-density-temperature.md).
- [Find saturation pressure and saturated phases](saturation-pressure-and-boiling-temperature.md).
- [Viscosity specification](../../spec/viscosity.yaml), [conductivity specification](../../spec/conductivity.yaml) and [surface tension specification](../../spec/surface.yaml).
- [Choose another calculation](index.md).
