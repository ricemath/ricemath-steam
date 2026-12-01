# Find an IF97 region and the B23 boundary

Find the IAPWS-IF97 water or steam region from pressure (MPa) and temperature (K) with `region_of`, or compute the B23 boundary pressure (MPa) and temperature (K) between regions 2 and 3. `region_of` returns `Region::One`, `Two`, `Three` or `Five`; region 4 is the saturation line, not a state variant.

## Compute a region and a boundary point

Run this as a function body returning `Result<(), Error>`, or see `if97_region_and_b23_boundary_block_1` in [the runnable tests](../../tests/doc_examples.rs).

```rust
use ricemath_steam::{Error, Region, b23_pressure, b23_temperature, region_of};
use std::io::{self, Write};
let region = region_of(3.0_f64, 300.0)?; // MPa, K
assert_eq!(region, Region::One);
let boundary_p = b23_pressure(650.0_f64)?; // K -> MPa
let boundary_t = b23_temperature(boundary_p)?; // MPa -> K
assert!((boundary_t - 650.0).abs() < 1e-9);
writeln!(
    io::stdout(),
    "region = {region:?}; B23 p = {boundary_p} MPa"
)
.unwrap();
writeln!(io::stdout(), "B23 T = {boundary_t} K").unwrap();
Ok::<(), Error>(())
```

## Inputs for classification and B23

| Input and function | Unit | Valid range | Outside it |
|---|---|---|---|
| `p`, `region_of` | MPa | 0 < p ≤ 100; p ≤ 50 when t > 1073.15 K | Nonpositive/nonfinite: `InvalidInput`; otherwise `OutOfRange` |
| `t`, `region_of` | K | 273.15 ≤ t ≤ 2273.15 | Nonpositive/nonfinite: `InvalidInput`; otherwise `OutOfRange` |
| `t`, `b23_pressure` | K | 623.15 ≤ t ≤ 863.15 | Nonpositive/nonfinite: `InvalidInput`; otherwise `OutOfRange` |
| `p`, `b23_temperature` | MPa | 16.5291643 ≤ p ≤ 100 | Nonpositive/nonfinite: `InvalidInput`; otherwise `OutOfRange` |

## Handle errors

Use `?` as above or match `InvalidInput { name, .. }` and `OutOfRange { name, .. }` to correct the named input. Classification checks `p` before `t`, then the high-temperature pressure limit.
`Error` and `Region` are non-exhaustive; include wildcard arms in matches. A region 3 classification succeeds even though `state_pt` cannot compute that state: use `region3` with density.
The B23 functions can report `NoValue { .. }` if a result is nonfinite.

## Accuracy at the validated points

Route O errors from the [validation report](../validation-report.json):

| Function | f64 worst | f32 worst |
|---|---:|---:|
| `region_of` | 0.000e0 | 0.000e0 |
| `b23_pressure` | 1.597e1 | 4.496e-1 |
| `b23_temperature` | 0.000e0 | 3.766e-1 |

`worst = |result − oracle| / (epsilon × scale)`, not relative error; classification is exact at the tested points. See the [plan](../../PLAN.md) for scales and bounds. Measurements cover fixture points, not every input; classification fixtures keep a relative distance of 1e-4 from boundaries.

## Pitfalls on region boundaries

Use MPa and kelvin, not Pa and Celsius. B23 separates dense water and vapor; it is not the boiling curve.
Up to 623.15 K, pressure at least the saturation pressure selects region 1. Above that and through 863.15 K, pressure at least B23 selects region 3. The remaining states below 1073.15 K select region 2; higher temperatures select region 5.
Both types compute in f64 and round results at the end; bounds round to the input type. Region comparisons use the f64 values of inputs. f32 rounding near boundaries can change classification; prefer f64 there.
Request a saturated phase explicitly instead of relying on rounded boundary equality.

## Related calculations

- [Compute properties with automatic selection](water-steam-state-from-pressure-temperature.md) or [density for region 3](water-state-from-density-temperature.md).
- [Compute saturation and choose a phase](saturation-pressure-and-boiling-temperature.md).
- [Selection specification](../../spec/select.yaml) and [B23 specification](../../spec/b23.yaml).
