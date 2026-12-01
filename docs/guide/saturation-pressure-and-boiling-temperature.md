# Compute saturation pressure and boiling temperature

Compute water saturation pressure (MPa), boiling temperature (K) and saturated liquid or vapor states with IAPWS-IF97 region 4 and the saturated-state helpers. Use `saturation_pressure` for a known temperature or `saturation_temperature` for a known pressure.

## Compute boiling temperature and both phases

Run this as a function body returning `Result<(), Error>`, or see `saturation_pressure_and_boiling_temperature_block_1` in [the runnable tests](../../tests/doc_examples.rs).

```rust
use ricemath_steam::{Error, saturated_liquid, saturated_vapor};
use ricemath_steam::{saturation_pressure, saturation_temperature};
use std::io::{self, Write};
let boiling = saturation_temperature(1.0_f64)?; // pressure in MPa; result in K
let pressure = saturation_pressure(boiling)?; // MPa
let liquid = saturated_liquid(boiling)?;
let vapor = saturated_vapor(boiling)?;
assert!(vapor.h > liquid.h); // kJ/kg
assert!((pressure - 1.0).abs() < 1e-9);
writeln!(io::stdout(), "boiling T = {boiling} K; p = {pressure} MPa").unwrap();
writeln!(
    io::stdout(),
    "liquid/vapor h = {}/{} kJ/kg",
    liquid.h,
    vapor.h
)
.unwrap();
Ok::<(), Error>(())
```

## Inputs on the saturation line

| Input and function | Unit | Valid range | Outside it |
|---|---|---|---|
| `t`, `saturation_pressure` | K | 273.15 ≤ t ≤ 647.096 | `InvalidInput` if nonpositive/nonfinite; otherwise `OutOfRange` |
| `p`, `saturation_temperature` | MPa | 0.000611213 ≤ p ≤ 22.064 | `InvalidInput` if nonpositive/nonfinite; otherwise `OutOfRange` |
| `t`, `saturated_liquid`, `saturated_vapor` | K | 273.15 ≤ t ≤ 623.15 | `InvalidInput` if nonpositive/nonfinite; otherwise `OutOfRange` |

The state helpers return the [State fields and units](water-steam-state-from-pressure-temperature.md), including enthalpy and density for the chosen phase.

## Handle errors

Use `?` as above or match `InvalidInput { name, .. }` and `OutOfRange { name, .. }` to correct the named input. The state helpers can also return `NoValue { .. }` for a nonfinite result.
`Error` is non-exhaustive; include a wildcard arm. Do not extend saturated states beyond their temperature limit merely because the saturation curve continues.

## Accuracy at the validated points

Maximum route O errors from the [validation report](../validation-report.json); state rows take the maximum across reported fields:

| Function | f64 worst | f32 worst |
|---|---:|---:|
| `saturation_pressure` | 3.001e1 | 3.690e-1 |
| `saturation_temperature` | 2.739e2 | 3.950e-1 |
| `saturated_liquid` | 1.493e3 | 4.713e-1 |
| `saturated_vapor` | 3.432e2 | 4.254e-1 |

`worst = |result − oracle| / (epsilon × scale)`, not relative error. See the [plan](../../PLAN.md) for fixture scales and bounds. Measurements cover fixture points, not every input.

## Pitfalls at saturation

Pass kelvin, not Celsius, and MPa, not Pa. The curve ends at the critical point, 647.096 K; saturated-state helpers stop at 623.15 K because higher states need region 3 saturation.
`state_pt` selects the liquid side on the saturation line; use these helpers to choose the phase explicitly.
Both types compute in f64 and round results at the end; bounds round to the input type. An f32 input carries less precision near endpoints and region boundaries.
A saturation temperature alone does not select a phase or a mixture quality.

## Related calculations

- [Compute a state away from saturation](water-steam-state-from-pressure-temperature.md).
- [Find an IF97 region](if97-region-and-b23-boundary.md).
- [Saturation specification](../../spec/region4.yaml) and [saturated-state specification](../../spec/select.yaml).
