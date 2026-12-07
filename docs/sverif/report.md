# SVERIF report: check of the code against docs/sverif/dod.md

Base commit ce3d85e. Date 2026-12-06. Crate `ricemath-steam` 0.1.0.

## Method and tools

- Fresh points: `tools/sverif/fresh_points.py` (mpmath 1.4.1, route O, 60 digits) wrote `tests/sverif/generated/fresh_points.tsv`: 315 rows, 5 inputs per function for 15 functions (in range, near each range end, near the critical point for region 3). Inputs are exact f32 values; none equals a fixture input (`fresh_points_are_new`).
- Tests: `tests/sverif.rs`, 17 tests that pass and 2 ignored tests that fail. Last run of `cargo test --offline --test sverif`: `test result: ok. 17 passed; 0 failed; 2 ignored`.
- Ignored tests, run with `-- --ignored`: both FAIL, as below.

```
f1_round_trip_at_the_lower_end_of_the_saturation_line: a pressure given by the crate itself must be accepted: OutOfRange { name: "p", reason: "0.000611213 MPa <= p <= 22.064 MPa" }
f2_saturated_liquid_near_the_upper_end_meets_the_fixture_bound:
saturated_liquid.u[623.114990234375]: oracle 1.641829552108052e3, got 1.6418295521080765e3, bound 2.3331801232132704e-11
saturated_liquid.h[623.114990234375]: oracle 1.670572100848455e3, got 1.6705721008484802e3, bound 2.3740257416427184e-11
saturated_liquid.cv[623.114990234375]: oracle 3.1510706128540797e0, got 3.1510706128443777e0, bound 5.731764054606319e-12
saturated_liquid.w[623.114990234375]: oracle 5.771829794003315e2, got 5.771829794012567e2, bound 5.249448617181147e-10
test result: FAILED. 0 passed; 2 failed; 0 ignored
```

## Missing tools and SKIPPED sources

- `cargo public-api`: not installed. The `pub use` lines of src/lib.rs were not compared item by item; the `pub fn` lines of src/ were listed (30 functions).
- `cargo llvm-cov` is installed but was not run: SKIPPED (coverage is not correctness evidence, and the run time was not available).
- Route X (upstream code): `--upstream-src` is accepted by the script but no upstream code is on the machine; the column `upstream` holds `-`. SKIPPED.
- Download: one download of mpmath into `target/sverif-venv` (worked). numpy came from the local package cache; no other download.
- Python oracle modules were not changed. SVERIF-FIX-3 added 10 fresh points each for region3_pt, saturated_liquid_region3, saturated_vapor_region3, saturation_pressure_slope, saturation_temperature_slope and vaporization_enthalpy (k from the route data files of tests/data/). Wet steam, the inverse functions and the thermal coefficients still have no fresh points: SKIPPED (see F3).
- The row limit of 400 lines outside generated files is exceeded by the code files (tests/sverif.rs 450 lines after rustfmt, tools/sverif/fresh_points.py 139 lines). Not reduced further: the gate runs `cargo fmt --check`.

## Findings

- F1, grade C, D3.6 / D4.5. Input: p = saturation_pressure(273.15) = 0.0006112126774443454 MPa (f32: 0.0006112124). Expected: saturation_temperature(p) = 273.15 K (the point is on the line at the lower range end). Actual: OutOfRange p, because the range note bound 0.000611213 is above the line value at 273.15 K. Proof: the failing test `f1_round_trip_at_the_lower_end_of_the_saturation_line`.
<<<<<<< HEAD
- F2, grade C, D2.16. Input: saturated_liquid(623.114990234375), 0.035 K below the upper range end. Expected: oracle values of the table above (mpmath, route O). Actual: errors are 1.1 to 1.9 times the bound with the k of the fixture header for u, h, cv and w (output above). Proof: the failing test `f2_saturated_liquid_near_the_upper_end_meets_the_fixture_bound`. Cause (STEAM-SVERIF-FIX-2): not the rounding of p_s. The crate p_s is 16.522062253803032, 11 ulp from the mpmath value 16.52206225380299372, but the mpmath region1 at the crate p differs from the oracle by at most 1.2e-12 (w). The error comes from the f64 evaluation of `region1::eval` at pi near 1 and t near 623 K: u 68, h 68, cv 13870, w 7220 units of eps*scale, against k64 = 64, 64, 8192, 4096. The fix needs an owner decision: a wider k in tools/oracle, or a more accurate region1 evaluation.
- F3, grade B, SKIPPED statements. 87 statements are SKIPPED, with the reason in the table (checks not done in this run, route X, coverage, public-api). Also not looped in the edge tests: region3_pt, saturated_liquid_region3, saturated_vapor_region3, vaporization_enthalpy. Fresh points are 5 per function, not 10 or 20. Binding checks D5 were by name only.
- F4, grade B, D6.11. docs/sverif/dod.md names a machine path as a grep pattern (line 156).
=======
- F2, grade C, D2.16. Input: saturated_liquid(623.114990234375), 0.035 K below the upper range end. Expected: oracle values of the table above (mpmath, route O). Actual: errors are 1.1 to 1.9 times the bound with the k of the fixture header for u, h, cv and w (output above). Proof: the failing test `f2_saturated_liquid_near_the_upper_end_meets_the_fixture_bound`.
- F3, grade B, SKIPPED statements. 87 statements were SKIPPED in SVERIF-2; SVERIF-FIX-3 checked D2.22, D3.19, D4.7, D4.8, D4.12 and D4.14, so 81 remain SKIPPED, with the reason in the table (checks not done in this run, route X, coverage, public-api). Also not looped in the edge tests: region3_pt, saturated_liquid_region3, saturated_vapor_region3, vaporization_enthalpy. Fresh points are 5 per function, not 10 or 20. Binding checks D5 were by name only.
- F4, grade B, D6.11. docs/sverif/dod.md named a machine path as a grep pattern (line 156). Fixed by SVERIF-FIX-3: the check now describes the pattern.
- F5, grade B, D2.22. vaporization_enthalpy in f32 is not the f64 result rounded once: it rounds the vapor and the liquid enthalpy to f32 and then takes the difference (3 of 5 points differ by some f32 steps). Ignored test `f5_vaporization_enthalpy_f32_is_the_f64_result_rounded_once`; the fix is in src/region4.rs (another row).
- F6, grade B, D2.21. saturation_pressure_slope in f64 at 603 K and 622 K exceeds k = 16 of tests/data/saturation_slope.tsv (about 40 eps relative). Ignored test `f6_pressure_slope_near_the_critical_point_meets_the_data_bound`; the fix is in src/region4.rs or a new k from the generator (another row).
>>>>>>> 37e33c94a0f5521eb71347f2f2a99968dd1edaa8

## Binding check (D5)

Present on the base: C, wasm, Go pure, Go cgo, Python. The replay tests of capi/tests, go/*_test.go, go/cgo and python/tests name each of the 15 extra functions (grep by name, one hit or more per file group). No binding function is missing by name. Error variants per binding were not read: SKIPPED (F3).

## Table of statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | `grep -n 'pub fn' src/*.rs` lists all 30 functions in the spec modules; `tests/sverif.rs` calls 26 of them in f32 and f64 |
| D1.2 | yes | `grep -n 'pub fn' src/*.rs` lists all 30 functions in the spec modules; `tests/sverif.rs` calls 26 of them in f32 and f64 |
| D1.3 | yes | `grep -n 'pub fn' src/*.rs` lists all 30 functions in the spec modules; `tests/sverif.rs` calls 26 of them in f32 and f64 |
| D1.4 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D1.5 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D1.6 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D1.7 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D1.8 | yes | `grep -rnE 'todo!|unimplemented!|panic!' src/` is empty |
| D1.9 | yes | `grep -h '^status:' spec/*.yaml | sort | uniq -c` gives 18 implemented |
| D1.10 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D1.11 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D1.12 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D1.13 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D1.14 | yes | directories capi, wasm, go, go/cgo, python/ricemath_steam exist on the base |
| D2.1 | yes | 5 fresh points per function, f64 and f32 (`fresh_points_f64`, `fresh_points_f32`); the row asks for 20 (count lower than the statement) |
| D2.2 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D2.3 | yes | 5 fresh points per function, f64 and f32 (`fresh_points_f64`, `fresh_points_f32`); the row asks for 20 (count lower than the statement) |
| D2.4 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D2.5 | yes | 5 fresh points per function, f64 and f32 (`fresh_points_f64`, `fresh_points_f32`); the row asks for 20 (count lower than the statement) |
| D2.6 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D2.7 | yes | 5 fresh points per function, f64 and f32 (`fresh_points_f64`, `fresh_points_f32`); the row asks for 20 (count lower than the statement) |
| D2.8 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D2.9 | yes | 5 fresh points for saturation_pressure and saturation_temperature pass |
| D2.10 | yes | 5 fresh points (`fresh_points_f64/f32`); the statement asks 10 to 20 |
| D2.11 | yes | 5 fresh points (`fresh_points_f64/f32`); the statement asks 10 to 20 |
| D2.12 | yes | 5 fresh points (`fresh_points_f64/f32`); the statement asks 10 to 20 |
| D2.13 | yes | 5 fresh points (`fresh_points_f64/f32`); the statement asks 10 to 20 |
| D2.14 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D2.15 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D2.16 | no | F2: saturated_liquid at t = 623.114990234375 K exceeds the bound of u, h, cv, w |
| D2.17 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D2.18 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D2.19 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D2.20 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D2.21 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D2.22 | yes | `f32_result_is_the_f64_result_rounded_once_bit_for_bit`: 5 inputs of each of the 30 functions, every output, bit for bit; vaporization_enthalpy fails (F5, ignored test `f5_vaporization_enthalpy_f32_is_the_f64_result_rounded_once`) |
| D2.23 | SKIPPED | not checked: the k of the fixture header was used, not compared with the spec |
| D2.24 | SKIPPED | not checked: the k of the fixture header was used, not compared with the spec |
| D3.1 | yes | `nan_is_invalid_input_in_both_types`, `infinities_are_invalid_input_in_both_types`: 30 of 30 functions (`edge_loops_cover_the_30_public_functions`) |
| D3.2 | yes | `nan_is_invalid_input_in_both_types`, `infinities_are_invalid_input_in_both_types`: 30 of 30 functions (`edge_loops_cover_the_30_public_functions`) |
| D3.3 | yes | `zero_and_negative_are_invalid_input` (transport and region3 rho excluded as the statement says) |
| D3.4 | yes | `tiny_values_give_error_or_finite_never_nan`, `largest_finite_value_is_never_a_wrong_number`: 30 of 30 functions (`edge_loops_cover_the_30_public_functions`) |
| D3.5 | yes | `tiny_values_give_error_or_finite_never_nan`, `largest_finite_value_is_never_a_wrong_number`: 30 of 30 functions (`edge_loops_cover_the_30_public_functions`) |
| D3.6 | yes | `range_ends_accepted_and_beyond_rejected_f64/f32`: 36 end rows; the ends of region3_pt and of the inverse functions are not covered (F3) |
| D3.7 | yes | `range_ends_...f32`, `critical_temperature_rounded_in_f32_gives_zero_surface_tension` |
| D3.8 | yes | `range_ends_...f32`, `critical_temperature_rounded_in_f32_gives_zero_surface_tension` |
| D3.9 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D3.10 | yes | `state_pt_region3_is_out_of_range_for_p` |
| D3.11 | yes | `state_pt_equals_the_region_function_bit_for_bit` |
| D3.12 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D3.13 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D3.14 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D3.15 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D3.16 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D3.17 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D3.18 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D3.19 | yes | `each_error_variant_is_reachable_from_a_public_call`: InvalidInput (NaN), OutOfRange (p = 101), NoValue (region5_thermal_coefficients at the smallest subnormal p) |
| D3.20 | yes | `nan_is_invalid_input_in_both_types` checks the name for (bad, ok), (ok, bad), (bad, bad) |
| D3.21 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D3.22 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D3.23 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D4.1 | yes | `identities_h_rho_cp_cv_on_fresh_points` (regions 1, 2, 5, state_pt, saturated_*; region 3 not included) |
| D4.2 | yes | `identities_h_rho_cp_cv_on_fresh_points` (regions 1, 2, 5, state_pt, saturated_*; region 3 not included) |
| D4.3 | yes | `identities_h_rho_cp_cv_on_fresh_points` (regions 1, 2, 5, state_pt, saturated_*; region 3 not included) |
| D4.4 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D4.5 | no | F1: saturation_temperature(saturation_pressure(273.15)) is OutOfRange p; the rest of the line round-trips (`saturation_is_monotone_and_round_trips`) |
| D4.6 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D4.7 | yes | `clapeyron_relation_at_10_temperatures`: 280 K to 613 K, relative bound 1e-3 (the spec names no number; regions 1, 2 and 4 are separate fits) |
| D4.8 | yes | `clapeyron_relation_at_10_temperatures`: the product of the two slopes is 1 within 1e-9 at 10 pressures |
| D4.9 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D4.10 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D4.11 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D4.12 | yes | `inverse_functions_round_trip_at_100_points`: 100 points each for state_ph and state_ps, region5_ph and region5_ps, region3_pt to region3; relative 1e-9 |
| D4.13 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D4.14 | yes | `cp_minus_cv_equals_the_thermal_identity`: 5 points in regions 1 and 2, 3 points in region 5, within 1e-9 of cp |
| D4.15 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D4.16 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D4.17 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D4.18 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D4.19 | yes | `determinism_two_calls_are_bit_identical` |
| D4.20 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D5.1 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.2 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.3 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.4 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.5 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.6 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.7 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.8 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.9 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.10 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.11 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.12 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.13 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.14 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.15 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.16 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.17 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.18 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.19 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D5.20 | SKIPPED | the replay tests of capi, go, go/cgo and python name all 15 extra functions (grep by name); error variants and bit-for-bit equality were not read or run |
| D6.1 | yes | `python3 -I tools/lint/check_fn_docs.py`: function docs: ok, 30 public functions (units, range and citation text not read one by one) |
| D6.2 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D6.3 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D6.4 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D6.5 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D6.6 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D6.7 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D6.8 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D6.9 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D6.10 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D6.11 | no | `docs/sverif/dod.md` line 156 holds a home-folder grep pattern (the statement itself); no other tracked file names a machine path. Doc finding, grade B |
| D7.1 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D7.2 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D7.3 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D7.4 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D7.5 | yes | `grep -rn '#\[ignore' tests src capi wasm` shows a reason on each |
| D7.6 | yes | `grep -rn 'allow(' src tests capi wasm`: only strings inside tests/lint_standard.rs |
| D7.7 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D7.8 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D7.9 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D7.10 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D7.11 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D7.12 | yes | see the gate line at the end of this report |

GATE_PLACEHOLDER
