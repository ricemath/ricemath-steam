Mutants not caught before this row: 35; killed by this row: 24; listed as equivalent: 11 (cargo-mutants 27.1.0 generates 1063 mutants for these files, too many for one session; each listed mutant was made by hand in the code, tested with the new tests and undone).

Line numbers are those of the list in the task (commit c6a123b189); find each place by its function and operator.

## Mutants killed

| Location | Mutation | Test |
| --- | --- | --- |
| src/float.rs line 50 `from_f64`, `(fraction >> 29) \| 0x0040_0000` | `>>` to `<<`, `\|` to `^` | `from_f64_nan_keeps_the_top_payload_bits`, `from_f64_default_nan_stays_nan`, `from_f64_signaling_nan_is_quieted` in `tests/mutants_3_region4_float.rs` |
| src/region4.rs line 134 `saturation_pressure_slope`, `t > DD_SLOPE_ABOVE` | `>` to `>=` | `region4::tests::slope_at_the_path_limit` |
| src/region4.rs line 192 `Dd::decimal`, `fabs(x) * scale` | `*` to `+` | `region4::tests::dd_decimal_recovers_the_decimal` |
| src/region4.rs lines 208 to 210 `Dd::add` | `-` to `/`; `+` to `*`; `+` to `-`; `+` to `*` | `region4::tests::dd_add_keeps_low_parts` |
| src/region4.rs line 214 `Dd::sub` | delete `-` of `-y.1` | `region4::tests::dd_sub_negates_the_low_part` |
| src/region4.rs lines 218 and 220 `Dd::mul` | `*` to `+`; four `+` to `*` / `-` | `region4::tests::dd_mul_is_exact_for_short_products` |
| src/region4.rs lines 224, 226, 228 `Dd::div` | six `/` to `%` / `*` | `region4::tests::dd_div_one_third`, `region4::tests::dd_div_round_trip` |
| src/region4.rs line 234 `Dd::sqrt`, `2.0 * s` | `*` to `+` | `region4::tests::dd_sqrt_squares_back` |
| src/select.rs line 378 `inverse_state`, `p < pressure(273.15)` | `<` to `<=` | `select::tests::state_ph_at_the_lowest_saturation_pressure` |
| src/select.rs line 544 `wet_quality`, both band limits | `<` to `<=`; `>` to `>=` | `select::tests::wet_quality_accepts_the_exact_tolerance_limits` |

## Equivalent mutants

| Location | Mutation | Why no test can tell |
| --- | --- | --- |
| src/float.rs line 47 `from_f64`, `0x7f80_0000 \| if ...` | `\|` to `^` | The right operand is at most `0x007f_ffff` (`fraction >> 29` has 23 bits, plus bit 22), so it shares no bit with `0x7f80_0000` and `^` equals `\|`. |
| src/float.rs line 64 `from_f64`, `(1_u64 << 52) \| fraction` | `\|` to `^` | `fraction` is masked to bits 0 to 51, so it never has bit 52 and `^` equals `\|`. |
| src/float.rs line 72 `from_f64`, `sign \| magnitude` | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7f80_0000` (bits 0 to 30), so `^` equals `\|`. |
| src/region3.rs line 365 `saturated_liquid_region3`, `lo < 322.0` | `<` to `<=` | `lo` starts at 763 and steps down by 2, so it is always odd and never equals 322. |
| src/region3.rs line 365 `saturated_liquid_region3`, `lo < 322.0` | `<` to `==` | The guard acts only on the no-root path, and for every `t` in 623.15..=647.0 K the scan finds `p - ps < 0` at an odd density above 322 first, so the guard never returns. |
| src/region3.rs line 368 `saturated_liquid_region3`, `p - ps < 0.0` | `<` to `<=` | The result differs only if the pressure at an odd integer density equals `ps` bit for bit; a test cannot set `ps`, and no input is known that does it. |
| src/region3.rs line 415 `saturated_vapor_region3`, `lo < 322.0` | `<` to `<=` | The extra pass at `lo = 322` is reached only when no sign change exists below 322, and for every `t` in range the vapor root is below 322. |
| src/region4.rs line 192 `Dd::decimal`, `fabs(x) * scale < 1e13` | `<` to `<=` | At equality `x * scale` rounds to `1e13`, so the next scale gives `m` ten times larger and an exact residual ten times larger, and `rest / scale` rounds the same real number. |
| src/region5.rs line 146 `gibbs`, `p / 1.0` | `/` to `*` | IEEE division by 1.0 and multiplication by 1.0 both return `p` exactly. |
| src/select.rs line 500 `wet_phases`, `p < 0.000_611_213` | `<` to `<=` | The two differ only at `p = 0.000611213` exactly, and there the bisection gives the same bits of `t` as `region4::saturation_temperature` (`select::tests::wet_phases_at_the_gap_limit_take_the_inverse_temperature` passes with both). |
| src/series.rs line 41 `powi`, `n < 0` | `<` to `<=` | For `n = 0` the loop does not run, `acc` is 1.0, and `1.0 / 1.0` is 1.0. |

## Loops that run more than 120 seconds

| Location | Mutation | Iteration limit? |
| --- | --- | --- |
| src/region3.rs line 416 `saturated_vapor_region3` | `lo + 1.0` to `lo * 1.0` | No counter: the real loop ends because `lo` grows by 1 up to 322; with `lo * 1.0`, `lo` stays at 40 and the `while` loop has no limit. Code not changed. |
| src/region4.rs line 192 `Dd::decimal` | `fabs(x) * scale` to `fabs(x) / scale` | No counter: the real loop ends when `fabs(x) * scale` reaches `1e13`; with `/` the left side falls toward 0 (and is 0 once `scale` is infinite), so the loop has no end. Code not changed. |
| src/region4.rs line 193 `Dd::decimal` | `scale *= 10.0` to `scale += 10.0` | No counter: the loop still ends, but `scale` grows by 10 per pass, so it needs about `1e12 / fabs(x)` passes. Code not changed. |
| src/region4.rs line 193 `Dd::decimal` | `scale *= 10.0` to `scale /= 10.0` | No counter: `scale` falls to 0, `fabs(x) * scale` stays below `1e13`, and the loop has no end. Code not changed. |
| src/series.rs line 34 `powi` | `e > 0` to `e == 0` | No counter: with `n = 0`, `e` stays 0 and the loop has no end (the test `integer_powers` calls `powi(7.5, 0)`). Code not changed. |
| src/series.rs line 34 `powi` | `e > 0` to `e >= 0` | No counter: `e` is a `u32`, so `e >= 0` is always true and the loop has no end. Code not changed. |
