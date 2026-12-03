Mutants not caught before this row: 25; killed by this row: 18; listed as equivalent: 7 (cargo-mutants was not on the machine; each kill was reasoned from the code and checked with the tests, the equivalents were not killable).

## Equivalent mutants

| Location | Mutation | Why no test can tell |
| --- | --- | --- |
| src/region3.rs `saturated_liquid_region3`, guard `lo < 322.0` | `<` to `<=` | `lo` starts at 763 and steps by 2, so it is always odd and never equals 322. |
| src/region3.rs `saturated_liquid_region3`, guard `lo < 322.0` | `<` to `==` | The guard only fires on the no-root path; for every `t` in 623.15..=647.0 the scan finds the sign change above 322 first, so the guard is never reached. |
| src/region3.rs `saturated_liquid_region3`, `p - ps < 0.0` | `<` to `<=` | It differs only if the pressure at an odd integer density equals `ps` bit for bit; no `t` of the fixtures does it and a test cannot set `ps`. |
| src/region3.rs `saturated_vapor_region3`, guard `lo < 322.0` | `<` to `<=` | The extra pass (`lo = 322`) is only reached when no sign change exists below 322, and for every `t` in range the vapor root lies below 322. |
| src/region5.rs `gibbs`, `p / 1.0` | `/` to `*` | IEEE division and multiplication by 1.0 both return `p` exactly. |
| src/select.rs `wet_phases`, `pressure(mid) < p` | `<` to `<=` | It differs only when `pressure(mid)` equals `p` bit for bit at a dyadic midpoint, and then the bracket moves by less than one ulp of the final `t`. |
| src/series.rs `powi`, `n < 0` | `<` to `<=` | For `n = 0` the value is `acc = 1.0`, and `1.0 / 1.0` is `1.0`. |

The table has 7 rows, one for each of the 7 equivalent mutants.

## Mutants killed

| Location | Test |
| --- | --- |
| region3 `region3_pt` `<` to `<=` | `region3::tests::region3_pt_equal_pressure_at_midpoint` |
| region3 `density_bracket` line 286 `<` to `<=`, line 296 `<` to `<=`, line 295 `/=` to `%=` | `region3::tests::density_bracket_equal_pressure_at_the_first_probes` |
| region3 `saturation_root` `<` to `<=` | `region3::tests::saturation_root_equal_pressure_at_midpoint` |
| select `inverse_state` line 348 | `inverse_state_at_the_lowest_saturation_pressure` |
| select `inverse_state` line 383 | `inverse_state_at_the_upper_end_stays_below_the_end` |
| select `wet_phases` lines 465, 468, 469 (`==`, `>`), 475 | `wet_phases_at_the_gap_limit_use_the_saturation_temperature`, `wet_phases_gap_pressures_use_the_bisected_temperature` |

## Loops that run more than 120 seconds

| Location | Mutation | Iteration limit? |
| --- | --- | --- |
| src/region3.rs `saturated_vapor_region3` line 390 | `lo + 1.0` to `lo * 1.0` | No counter. The real loop ends because `lo` grows by 1 to reach 322; with `lo * 1.0`, `lo` stays at 40 and the loop runs with no limit (the fixture tests hang, so the mutant is detected as a timeout). Code not changed. |
| src/series.rs `powi` line 34 | `e > 0` to `e == 0` | No counter. The real loop ends because `e` is halved each pass; with `==` the loop does not end for `n = 0`. The existing `integer_powers` test calls `powi(7.5, 0)`. Code not changed. |
| src/series.rs `powi` line 34 | `e > 0` to `e >= 0` | No counter. `e` is never negative, so the condition is always true and the loop has no end. Code not changed. |
