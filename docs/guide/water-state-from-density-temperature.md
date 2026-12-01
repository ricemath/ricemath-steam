# Compute dense water states from density and temperature

Compute dense water pressure (MPa), enthalpy (kJ/kg) and other thermodynamic properties from density (kg/m³) and temperature (K) with the IAPWS-IF97 region 3 Helmholtz equation, `region3`. Density is required here; `state_pt` does not solve region 3 from pressure and temperature.

## Compute pressure from a known density

Run this as a function body returning `Result<(), Error>`, or see `water_state_from_density_temperature_block_1` in [the runnable tests](../../tests/doc_examples.rs).

```rust
use ricemath_steam::{Error, Region, region_of, region3};
use std::io::{self, Write};
let water = region3(500.0_f64, 650.0)?; // kg/m³, K
assert_eq!(region_of(water.p, water.t)?, Region::Three);
assert!(water.cp > water.cv && water.cv > 0.0);
writeln!(io::stdout(), "p = {} MPa; h = {} kJ/kg", water.p, water.h).unwrap();
Ok::<(), Error>(())
```

The result is a [State with all fields and units](water-steam-state-from-pressure-temperature.md). `rho` and `t` are the inputs; `p` is an output.

## Inputs for region 3

| Input | Unit | Valid numeric range | Outside it |
|---|---|---|---|
| `rho` | kg/m³ | Finite, rho > 0; no upper bound checked | `InvalidInput` |
| `t` | K | 623.15 ≤ t ≤ 863.15 | Nonpositive/nonfinite: `InvalidInput`; otherwise `OutOfRange` |

These checks do not establish physical validity: B23, the 100 MPa boundary and two-phase states below the critical temperature are not checked.
Choose a density and temperature known to represent a region 3 state.

## Handle errors

Use `?` as above, or match `Error::InvalidInput { name, .. }` and `Error::OutOfRange { name, .. }` to correct an input. Density is checked before temperature.
`NoValue { .. }` means a result is not finite in the output type; an unstable state can give a nonfinite speed of sound. Recheck physical validity as well as units.
`Error` is non-exhaustive, so include a wildcard arm. A successful call does not prove stability or phase validity.

## Accuracy at the validated points

Maximum route O error across the reported fields in the [validation report](../validation-report.json):

| Function | f64 worst | f32 worst |
|---|---:|---:|
| `region3` | 2.218e6 | 4.719e-1 |

`worst = |result − oracle| / (epsilon × scale)`, not relative error. See the [plan](../../PLAN.md) for fixture scales and bounds. Measurements cover fixture points, not every input.
Region 3 near the critical point is ill-conditioned; fixture rows within 15 K of the critical temperature have their own bounds.

## Pitfalls near the critical point

Do not pass pressure in place of density. Use kg/m³ and kelvin; pressure is returned in MPa and energies in kJ/kg.
The critical temperature is 647.096 K. Prefer f64 near this point for more output precision; both types compute in f64 and round each result at the end.
Bounds round to the input type. Using f32 cannot restore precision lost when the input density or temperature was rounded.
`region_of` can check the region of the returned pressure and temperature, but does not validate density or identify a two-phase mixture.

## Related calculations

- [Select a state from pressure and temperature](water-steam-state-from-pressure-temperature.md) outside region 3.
- [Find the B23 boundary](if97-region-and-b23-boundary.md) between regions 2 and 3.
- [Region 3 specification](../../spec/region3.yaml) and [public API](../../src/region3.rs).
