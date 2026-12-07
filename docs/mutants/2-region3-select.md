Mutants not caught before this row: 8; killed by this row: 1; listed as equivalent: 7 (cargo-mutants 27.1.0 is installed, but this session could not run it; each mutant was made by hand in the code, tested and undone).

## Mutants killed

| Location | Mutation | Test |
| --- | --- | --- |
| src/select.rs line 469 `wet_phases`, `pressure(mid) < p` | `<` to `<=` | `select::tests::wet_phases_gap_temperature_not_above_an_exact_pressure_point` (for `p = pressure(m)`, the real bisection keeps `pressure(lo) < p`, so the result is not above `m`; the mutant moves `lo` to `m` and gives the next float above `m`) |

## Equivalent mutants

| Location | Mutation | Why no test can tell |
| --- | --- | --- |
| src/region3.rs line 344 `saturated_liquid_region3`, `lo < 322.0` | `<` to `<=` | `lo` starts at 763 and steps down by 2, so it is always odd and never equals 322. |
| src/region3.rs line 344 `saturated_liquid_region3`, `lo < 322.0` | `<` to `==` | The guard acts only on the no-root path, and for every `t` in 623.15..=647.0 K the scan finds `p - ps < 0` at an odd density above 322 first, so the guard never returns. |
| src/region3.rs line 347 `saturated_liquid_region3`, `p - ps < 0.0` | `<` to `<=` | The result differs only if the pressure at an odd integer density equals `ps` bit for bit; no `t` in the fixtures does it and a test cannot set `ps`, so no input is known that tells the two apart. |
| src/region3.rs line 389 `saturated_vapor_region3`, `lo < 322.0` | `<` to `<=` | The extra pass at `lo = 322` is reached only when no sign change exists below 322, and for every `t` in range the vapor root is below 322. |
| src/region5.rs line 141 `gibbs`, `p / 1.0` | `/` to `*` | IEEE division by 1.0 and multiplication by 1.0 both return `p` exactly. |
| src/select.rs line 465 `wet_phases`, `p < 0.000_611_213` | `<` to `<=` | The two differ only at `p = 0.000611213` exactly, and there the bisection gives the same bits of `t` as `region4::saturation_temperature` (checked by `select::tests::wet_phases_at_the_gap_limit_take_the_inverse_temperature`, which passes with both). |
| src/series.rs line 41 `powi`, `n < 0` | `<` to `<=` | For `n = 0` the loop does not run, `acc` is 1.0, and `1.0 / 1.0` is 1.0. |

The table has 7 rows, one for each of the 7 equivalent mutants.

## Loops that run more than 120 seconds

| Location | Mutation | Iteration limit? |
| --- | --- | --- |
| src/region3.rs line 390 `saturated_vapor_region3` | `lo + 1.0` to `lo * 1.0` | No counter: the real loop ends because `lo` grows by 1 up to 322; with `lo * 1.0`, `lo` stays at 40 and the `while` loop has no limit. Code not changed. |
| src/series.rs line 34 `powi` | `e > 0` to `e == 0` | No counter: the real loop ends because `e` is halved each pass; with `==` and `n = 0`, `e` stays 0 and the loop has no end (the test `integer_powers` calls `powi(7.5, 0)`). Code not changed. |
| src/series.rs line 34 `powi` | `e > 0` to `e >= 0` | No counter: `e` is a `u32`, so `e >= 0` is always true and the loop has no end. Code not changed. |
