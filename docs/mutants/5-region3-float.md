Mutants not caught before this row: 11; killed by this row: 2; listed as equivalent: 9.

The tool was cargo-mutants 27.1.0. The full tool run was not done for this row (the session had no
permission to start it). Instead each of the 11 mutants was made by hand, `cargo test --offline`
was run and the change was undone: the 2 killed ones fail a new test, the other 9 pass all tests.
The 6 loop mutants were not run; their entries come from reading the code.
Find each place by its function and operator.

## Killed mutants

Row 4 (`4-region3-float.md`) listed these two as equivalent. They are not.

| Location | Mutation | Test that fails with it |
| --- | --- | --- |
| src/region3.rs line 368 `saturated_liquid_region3`, `p - ps < 0.0` | `<` to `<=` | `liquid_scan_passes_a_pressure_equal_to_saturation` in `tests/mutants_5_region3_float.rs`: at its `t` the pressure at 573 kg/m3 equals `ps` bit for bit. |
| src/region4.rs line 192 `Dd::decimal`, `fabs(x) * scale < 1e13` | `<` to `<=` | `region4::tests::dd_decimal_stops_when_the_scaled_value_equals_the_limit`: for `x = 1e-9` the extra step makes the scale `10^23`, which is not exact in `f64`. |

## Equivalent mutants

| Location | Mutation | Why no test can tell |
| --- | --- | --- |
| src/float.rs line 47 `<impl Float for f32>::from_f64`, `0x7f80_0000 \| if ...` | `\|` to `^` | The right operand is at most `0x007f_ffff`, so it shares no bit with `0x7f80_0000`. |
| src/float.rs line 64 `<impl Float for f32>::from_f64`, `(1_u64 << 52) \| fraction` | `\|` to `^` | `fraction` is masked to bits 0 to 51, so it never has bit 52. |
| src/float.rs line 72 `<impl Float for f32>::from_f64`, `sign \| magnitude` | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7f80_0000`, also after the rounding carry. |
| src/region3.rs line 365 `saturated_liquid_region3`, `lo < 322.0` | `<` to `<=` | `lo` starts at 763 and steps down by 2, so it is always odd and never equals 322. |
| src/region3.rs line 365 `saturated_liquid_region3`, `lo < 322.0` | `<` to `==` | The guard acts only when there is no root above 322, and every `t` in 623.15..=647.0 K has one (sampled by `tests/mutants_4_region3_float.rs`). |
| src/region3.rs line 415 `saturated_vapor_region3`, `lo < 322.0` | `<` to `<=` | The extra pass at `lo = 322` is reached only when there is no root below 322, and every `t` in range has one (sampled by the same file). |
| src/region5.rs line 146 `gibbs`, `p / 1.0` | `/` to `*` | IEEE division by 1.0 and multiplication by 1.0 both return `p` exactly. |
| src/select.rs line 500 `wet_phases`, `p < 0.000_611_213` | `<` to `<=` | The two differ only at `p = 0.000611213`, and there the bisection and `region4::saturation_temperature` give the same bits of `t`. |
| src/series.rs line 41 `powi`, `n < 0` | `<` to `<=` | For `n = 0` the loop does not run, `acc` is 1.0, and `1.0 / 1.0` is 1.0. |

## Loops that run more than 120 seconds

None of these loops has an iteration limit. The real code ends each by its comparison. The code is
not changed in this row; the locations are in the answer of the row.

| Location | Mutation | Iteration limit? |
| --- | --- | --- |
| src/region3.rs line 416 `saturated_vapor_region3` | `lo + 1.0` to `lo * 1.0` | No: `lo` stays at 40, so the `while` loop has no end. |
| src/region4.rs line 192 `Dd::decimal` | `fabs(x) * scale` to `fabs(x) / scale` | No: for the coefficients the left side starts below `1e13` and falls, so the loop has no end. |
| src/region4.rs line 193 `Dd::decimal` | `scale *= 10.0` to `scale += 10.0` | No: the loop ends only after about `1e12 / fabs(x)` passes. |
| src/region4.rs line 193 `Dd::decimal` | `scale *= 10.0` to `scale /= 10.0` | No: `scale` falls to 0, so the left side never reaches `1e13`. |
| src/series.rs line 34 `powi` | `e > 0` to `e == 0` | No: with `n = 0`, `e` stays 0, so the loop has no end. |
| src/series.rs line 34 `powi` | `e > 0` to `e >= 0` | No: `e` is a `u32`, so the condition is always true. |
