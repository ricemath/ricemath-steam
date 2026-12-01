# Compute water and steam states from pressure and temperature

Compute water or steam enthalpy (kJ/kg), entropy (kJ/(kg K)) and density (kg/m³) from pressure (MPa) and temperature (K) with IAPWS-IF97 `state_pt`.
It selects the liquid, vapor or high-temperature equation for you.

## Compute a state and print its enthalpy

Run this as a function body returning `Result<(), Error>`, or see `water_steam_state_from_pressure_temperature_block_1` in [the runnable tests](../../tests/doc_examples.rs).

```rust
use ricemath_steam::{Error, Region, region_of, state_pt};
use std::io::{self, Write};
let water = state_pt(3.0_f64, 300.0)?; // MPa, K
let steam = state_pt(1.0_f64, 500.0)?;
assert_eq!(region_of(water.p, water.t)?, Region::One);
assert_eq!(region_of(steam.p, steam.t)?, Region::Two);
assert!(steam.h > water.h);
writeln!(io::stdout(), "water h = {} kJ/kg", water.h).unwrap();
writeln!(io::stdout(), "steam rho = {} kg/m³", steam.rho).unwrap();
Ok::<(), Error>(())
```

`State` also returns `p` (MPa), `t` (K), `v` (m³/kg), `u` (kJ/kg), `s`, `cp`, `cv` (kJ/(kg K)) and `w` (m/s).

## Inputs and supported regions

| Input | Unit | Valid range | Outside it |
|---|---|---|---|
| `p` | MPa | 0 < p ≤ 100; p ≤ 50 when t > 1073.15 K | Nonpositive/nonfinite: `InvalidInput`; otherwise `OutOfRange` |
| `t` | K | 273.15 ≤ t ≤ 2273.15 | Nonpositive/nonfinite: `InvalidInput`; otherwise `OutOfRange` |

Within this envelope, region 3 still returns `OutOfRange` on `p`: it needs density and [`region3`](water-state-from-density-temperature.md).

## Handle errors

Use `?` to pass errors to the caller, as above. At an input boundary, match `Error::InvalidInput { name, .. }` and `Error::OutOfRange { name, .. }` to identify the argument to correct.
`p` is checked before `t`. `NoValue { .. }` means a result is not finite in the output type.
`Error` is non-exhaustive; include a wildcard arm when matching it.

## Accuracy at the validated points

The [validation report](../validation-report.json) gives these maximum route O errors across the reported `state_pt` fields:

| Function | f64 worst | f32 worst |
|---|---:|---:|
| `state_pt` | 8.791e2 | 4.853e-1 |

`worst = |result − oracle| / (epsilon × scale)`, not relative error. The [plan](../../PLAN.md) defines the fixture scale and bounds. These measurements cover fixture points, not every input.

## Pitfalls when selecting a state

Pass MPa and kelvin, not Pa and Celsius. Energies use kJ, not J.
At saturation the liquid side wins; request [`saturated_vapor`](saturation-pressure-and-boiling-temperature.md) explicitly for vapor.
Both float types compute in f64 and round at the end. Bounds round to the input type; f32 input rounding near a boundary can change selection. Prefer f64 there.
Direct `region1`, `region2` and `region5` calls check their numeric envelopes but do not select the physical region.

## Related calculations

- [Find the region and B23 boundary](if97-region-and-b23-boundary.md).
- [Compute saturation pressure and boiling temperature](saturation-pressure-and-boiling-temperature.md).
- [Function index and direct region equations](../../README.md#find-a-function-and-its-units); [input specification](../../spec/select.yaml).
