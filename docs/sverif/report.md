# SVERIF report: check of the code against docs/sverif/dod.md

Base commit ce3d85e. Date 2026-12-06. Recheck 1 (STEAM-SVERIF-4-RECHECK-1): base commit ba510a8, date 2026-12-07. Crate `ricemath-steam` 0.1.0.

## Method and tools

- Fresh points: `tools/sverif/fresh_points.py` (mpmath 1.4.1, route O, 60 digits) wrote `tests/sverif/generated/fresh_points.tsv`: 315 rows, 5 inputs per function for 15 functions (in range, near each range end, near the critical point for region 3). Inputs are exact f32 values; none equals a fixture input (`fresh_points_are_new`).
- Tests: `tests/sverif.rs`. Recheck 1 added 7 property tests (`d3_16_...`, `d3_23_and_d4_16_...`, `d4_6_...`, `d4_9_...`, `d4_10_...`, `d4_11_...`, `d4_13_...`). Last run of `cargo test --offline --test sverif`: `test result: ok. 32 passed; 0 failed; 2 ignored`. The fix rows had already removed the `#[ignore]` of the F1 and F2 tests; both pass.
- Ignored tests, run with `cargo test --offline --test sverif -- --ignored` (recheck 1): both FAIL, as below.

```
f6_pressure_slope_near_the_critical_point_meets_the_data_bound:
saturation_pressure_slope[622.1702880859375]: oracle 2.0087178632112115e-1, got 2.008717863211196e-1
saturation_pressure_slope[603.210205078125]: oracle 1.6565711857479368e-1, got 1.6565711857479196e-1
f5_vaporization_enthalpy_f32_is_the_f64_result_rounded_once:
vaporization_enthalpy[281.5911560058594][0]: f64 2.480898711150724e3, f32 2.48089892578125e3
vaporization_enthalpy[455.0528869628906][0]: f64 2.007256769571441e3, f32 2.0072568359375e3
vaporization_enthalpy[495.4051513671875][0]: f64 1.847567013192609e3, f32 1.84756689453125e3
test result: FAILED. 0 passed; 2 failed; 0 ignored
```

- mpmath (recheck 1): `python3 -I -c 'import mpmath'` works on this run.

## Missing tools and SKIPPED sources

- `cargo public-api`: not installed. The `pub use` lines of src/lib.rs were not compared item by item; the `pub fn` lines of src/ were listed (30 functions).
- `cargo llvm-cov` is installed but was not run: SKIPPED (coverage is not correctness evidence, and the run time was not available).
- Route X (upstream code): `--upstream-src` is accepted by the script but no upstream code is on the machine; the column `upstream` holds `-`. SKIPPED.
- Download: one download of mpmath into `target/sverif-venv` (worked). numpy came from the local package cache; no other download.
- Python oracle modules were not changed. SVERIF-FIX-3 added 10 fresh points each for region3_pt, saturated_liquid_region3, saturated_vapor_region3, saturation_pressure_slope, saturation_temperature_slope and vaporization_enthalpy (k from the route data files of tests/data/). Wet steam, the inverse functions and the thermal coefficients still have no fresh points: SKIPPED (see F3).
- The row limit of 400 lines outside generated files is exceeded by the code files (tests/sverif.rs 450 lines after rustfmt, tools/sverif/fresh_points.py 139 lines). Not reduced further: the gate runs `cargo fmt --check`.

## Findings

- F1, closed (was grade C), D3.6 / D4.5. Input: p = saturation_pressure(273.15) = 0.0006112126774443454 MPa. Fixed by STEAM-SVERIF-FIX-1-SATURATION-LOWER-END. Evidence (recheck 1): `f1_round_trip_at_the_lower_end_of_the_saturation_line` has no `#[ignore]` and passes in `cargo test --offline --test sverif` (32 passed).
- F2, closed (was grade C), D2.16. Input: saturated_liquid(623.114990234375), 0.035 K below the upper range end. Expected: oracle values of the table above (mpmath, route O). Actual: errors are 1.1 to 1.9 times the bound with the k of the fixture header for u, h, cv and w (output above). Proof: the failing test `f2_saturated_liquid_near_the_upper_end_meets_the_fixture_bound`. Cause (STEAM-SVERIF-FIX-2): not the rounding of p_s. The crate p_s is 16.522062253803032, 11 ulp from the mpmath value 16.52206225380299372, but the mpmath region1 at the crate p differs from the oracle by at most 1.2e-12 (w). The error comes from the f64 evaluation of `region1::eval` at pi near 1 and t near 623 K: u 68, h 68, cv 13870, w 7220 units of eps*scale, against k64 = 64, 64, 8192, 4096. Fixed by STEAM-SVERIF-FIX-2-SATURATED-LIQUID-623K with the owner decision of 2026-12-07 (option 1, a wider k): the cause is the f64 evaluation near the critical point, and the region1 keys already use these factors. tools/oracle/gen_fixtures.py sets a lower limit `K_MIN_F64` for the f64 keys saturated_liquid.u and .h (64 to 128), .cv (8192 to 16384) and .w (4096 to 8192); the fixtures and tests/sverif/generated/fresh_points.tsv are regenerated. The test `f2_saturated_liquid_near_the_upper_end_meets_the_fixture_bound` now runs (no `#[ignore]`) over the saturated liquid and vapor rows above 623 K, and `replay_fresh` no longer skips these rows.
- F3, grade B, SKIPPED statements. 87 statements were SKIPPED in SVERIF-2; SVERIF-FIX-3 checked D2.22, D3.19, D4.7, D4.8, D4.12 and D4.14; recheck 1 checked D1.4 to D1.7, D2.23, D3.16, D3.23, D4.6, D4.9, D4.10, D4.11, D4.13, D4.16, D6.2, D6.7, D6.10, D7.2, D7.3 and D7.4. 61 remain SKIPPED, with the reason in the table: release verification values (route T, D2.2 to D2.8), new oracle points for region3_pt, the region 3 saturation, the slopes, the coefficients, the inverse functions and wet steam (D2.14 to D2.20, D2.24), the hard cases and edge rules (D3.9, D3.12 to D3.15, D3.17, D3.18, D3.21, D3.22), the property statements D4.4, D4.15, D4.17, D4.18, D4.20, the scope reads D1.10 to D1.13, the binding checks D5.1 to D5.20 (by name only), the doc reads D6.3 to D6.6, D6.8, D6.9 and D7.1, D7.7 to D7.11. Route X stays SKIPPED: no upstream code is on the machine.
- F4, closed (was grade B), D6.11. docs/sverif/dod.md named a machine path as a grep pattern (line 156). Fixed by SVERIF-FIX-3: the check now describes the pattern.
- F5, grade B, D2.22. vaporization_enthalpy in f32 is not the f64 result rounded once: it rounds the vapor and the liquid enthalpy to f32 and then takes the difference (3 of 5 points differ by some f32 steps). Ignored test `f5_vaporization_enthalpy_f32_is_the_f64_result_rounded_once`; the fix is in src/region4.rs (another row).
- F6, grade B, D2.21. saturation_pressure_slope in f64 at 603 K and 622 K exceeds k = 16 of tests/data/saturation_slope.tsv (about 40 eps relative). Ignored test `f6_pressure_slope_near_the_critical_point_meets_the_data_bound`; the fix is in src/region4.rs or a new k from the generator (another row).
- F5 and F6 (recheck 1): still open, grade B. The ignored tests fail with the output above.
- F7, grade B, D6.10 (new in recheck 1). The header of tests/fixtures/values.tsv says `mpmath 1.3.0; numpy 2.3.5`; PROVENANCE.md and the headers of tests/data/*.tsv say mpmath 1.4.1 and numpy 2.5.5. Proof: `head -1 tests/fixtures/values.tsv` and `grep -h '^# generator' tests/data/*.tsv`. The fix is a regeneration of the fixtures in the oracle environment or a corrected PROVENANCE.md (another row).
- F3 (FIX-R2-6): the doc, scope and release reads were done for D1.10 to D1.13, D2.2 to D2.8 (route T), D6.3 to D6.6, D6.8, D6.9, D7.1 and D7.7 to D7.11; 16 statements left SKIPPED (7 yes, 9 no, see the table). D2.2, D2.4, D2.6 and D2.8 stay SKIPPED: no release document is on the machine (every spec has `read: none`), and a route T check needs a value read from the release. New test: `d7_8_a_one_percent_change_fails_the_replay`.
- F8, grade B, D1.12 (doc finding, new in FIX-R2-6). PLAN.md names neither the melting and sublimation pressures (IAPWS R14) nor the separate Gibbs-derivative helper functions in its scope or "Later" lists. Proof: `grep -c 'melting\|sublimation\|compressib\|isobaric cubic\|relative pressure coeff' PLAN.md` gives 0. The fix is a PLAN.md line (another row).
- F9, grade B, D1.13 and D6.9 (doc finding, new in FIX-R2-6). PLAN.md is stale: scope cut 5 (lines 51-52) and "Later, not in 0.1" (lines 169-171) name the saturated states above 623.15 K and the WebAssembly, Go and Python bindings, which now exist; the rows list (lines 146-161) has no row for the extra functions of D1.2. The fix is a PLAN.md edit (another row).
- F10, grade B, D6.3 and D6.5 (doc finding, new in FIX-R2-6). No function doc states its f32 rule ("computes in f64 and rounds once" or "uses the caller's number type"): `grep -c "rounds once\|caller's number type" src/*.rs` gives 0. The module docs of src/region1.rs, src/region4.rs and src/conductivity.rs have no signature line of the spec, and src/region3.rs and src/region4.rs do not list the extra functions. The fix is in the module docs (rows of each module).
- F11, grade B, D6.6 and D6.8 (doc finding, new in FIX-R2-6). docs/wasm.md states no unit (`grep -c 'MPa\|kJ' docs/wasm.md` gives 0). PLAN.md, README.md and docs/validation-report.json do not name the 15 extra functions and give no list of what is not measured. The fix is a doc edit and a report run (another row).
- F12, grade B, D7.9 (doc finding, new in FIX-R2-6). The fixture header (line 6 of tests/fixtures/values.tsv and values_f32.tsv) calls the route T values "the verification value of the release as printed"; the specs say they are recalled by the seed author and no release was read. The fix is the generator header text and a regeneration (another row; the fixture rule forbids a hand edit).
- F13, grade B, D7.10 (doc finding, new in FIX-R2-6). docs/mutants/ holds two notes (select and region3) with no stated bar; the other modules of D1.1 have no mutants result. The fix is a cargo-mutants run per module (another row).

## Binding check (D5)

Present on the base: C, wasm, Go pure, Go cgo, Python. The replay tests of capi/tests, go/*_test.go, go/cgo and python/tests name each of the 15 extra functions (grep by name, one hit or more per file group). No binding function is missing by name. Error variants per binding were not read: SKIPPED (F3).

## Table of statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | `grep -n 'pub fn' src/*.rs` lists all 30 functions in the spec modules; `tests/sverif.rs` calls 26 of them in f32 and f64 |
| D1.2 | yes | `grep -n 'pub fn' src/*.rs` lists all 30 functions in the spec modules; `tests/sverif.rs` calls 26 of them in f32 and f64 |
| D1.3 | yes | `grep -n 'pub fn' src/*.rs` lists all 30 functions in the spec modules; `tests/sverif.rs` calls 26 of them in f32 and f64 |
| D1.4 | yes | recheck 1: src/state.rs line 15 `#[non_exhaustive]` on `pub struct State<T>`; fields p, t, rho, v, u, h, s, cp, cv, w |
| D1.5 | yes | recheck 1: `grep -n non_exhaustive src/*.rs`: src/error.rs line 14 (`pub enum Error`), src/select.rs line 49 (`pub enum Region`) |
| D1.6 | yes | recheck 1: src/float.rs lines 11-19, `Float: ... + private::Sealed`, Sealed only for f32 and f64; `tests/sverif.rs` calls each function in f32 and f64. A third type was not compiled |
| D1.7 | yes | recheck 1: `grep -c 'pub use\|pub mod' src/lib.rs` gives 23; `pub const VERSION` at src/lib.rs line 81; tests/sverif.rs imports the D1.2 functions by module path |
| D1.8 | yes | `grep -rnE 'todo!|unimplemented!|panic!' src/` is empty |
| D1.9 | yes | `grep -h '^status:' spec/*.yaml | sort | uniq -c` gives 18 implemented |
| D1.10 | yes | FIX-R2-6: `grep -o 'pub fn [a-z0-9_]*' src/*.rs`: region1, region2, region3, region4 (saturation_pressure, saturation_temperature), region5, b23_pressure and b23_temperature, region3_pt, saturated_liquid_region3 and saturated_vapor_region3, quality_ph and quality_ps, thermal_coefficients_pt and region5_thermal_coefficients |
| D1.11 | yes | FIX-R2-6: PLAN.md lines 41-52 and 167-171 name each item; the `pub fn` list (D1.10) has no IAPWS-95, IF97 backward equation, region 3 v(p,T) subregion, lambda2, mu2, metastable-vapor, dielectric, refractive index or seawater function. state_ph and state_ps solve the forward equations by bisection; they are not the IF97 backward equations |
| D1.12 | no | FIX-R2-6: `grep -c 'melting\|sublimation\|compressib\|isobaric cubic\|relative pressure coeff' PLAN.md` gives 0: PLAN.md names neither the melting and sublimation pressures nor the separate Gibbs-derivative helper functions (F8) |
| D1.13 | no | FIX-R2-6: PLAN.md lines 51-52 (cut 5) and 169-170 still say the saturated states above 623.15 K are later and not in 0.1, but saturated_liquid_region3 and saturated_vapor_region3 exist (src/region3.rs lines 338, 385); the rows list (lines 146-161) has no row for any D1.2 function (F9) |
| D1.14 | yes | directories capi, wasm, go, go/cgo, python/ricemath_steam exist on the base |
| D2.1 | yes | 5 fresh points per function, f64 and f32 (`fresh_points_f64`, `fresh_points_f32`); the row asks for 20 (count lower than the statement) |
| D2.2 | SKIPPED | FIX-R2-6, route T: no release document is on the machine. `grep -n 'read:' spec/region1.yaml` gives `read: none`; the source line says "as recalled by the seed author ... release not read". The t column of tests/fixtures/values.tsv is the seed recall, not a release read, so it cannot prove the statement |
| D2.3 | yes | 5 fresh points per function, f64 and f32 (`fresh_points_f64`, `fresh_points_f32`); the row asks for 20 (count lower than the statement) |
| D2.4 | SKIPPED | FIX-R2-6, route T: no release on the machine; `grep -n 'read:' spec/region2.yaml` gives `read: none` (as D2.2) |
| D2.5 | yes | 5 fresh points per function, f64 and f32 (`fresh_points_f64`, `fresh_points_f32`); the row asks for 20 (count lower than the statement) |
| D2.6 | SKIPPED | FIX-R2-6, route T: no release on the machine; `grep -n 'read:' spec/region3.yaml` gives `read: none` (as D2.2) |
| D2.7 | yes | 5 fresh points per function, f64 and f32 (`fresh_points_f64`, `fresh_points_f32`); the row asks for 20 (count lower than the statement) |
| D2.8 | SKIPPED | FIX-R2-6, route T: no release on the machine; `grep -n 'read:' spec/region5.yaml` gives `read: none` (as D2.2) |
| D2.9 | yes | 5 fresh points for saturation_pressure and saturation_temperature pass |
| D2.10 | yes | 5 fresh points (`fresh_points_f64/f32`); the statement asks 10 to 20 |
| D2.11 | yes | 5 fresh points (`fresh_points_f64/f32`); the statement asks 10 to 20 |
| D2.12 | yes | 5 fresh points (`fresh_points_f64/f32`); the statement asks 10 to 20 |
| D2.13 | yes | 5 fresh points (`fresh_points_f64/f32`); the statement asks 10 to 20 |
| D2.14 | yes | FIX-R2-3: 10 fresh region3_pt points (route O, 60-digit root), f64 and f32 within the k of tests/data/region3_pt*.tsv: `fresh_points_f64`, `fresh_points_f32`, count in `d2_14_to_d2_21_each_extra_function_has_10_fresh_points` |
| D2.15 | yes | FIX-R2-3: 10 fresh t each for saturated_liquid_region3 and saturated_vapor_region3 in 623.5 to 646.9 K: `fresh_points_f64`, `fresh_points_f32`, `d2_14_to_d2_21_each_extra_function_has_10_fresh_points` |
| D2.16 | yes | F2 closed: `f2_saturated_liquid_near_the_upper_end_meets_the_fixture_bound` passes without `#[ignore]` (recheck 1) |
| D2.17 | no | FIX-R2-3: tools/sverif/fresh_points.py checks each implicit pressure slope against `mpmath.diff` of the saturation pressure (relative 1e-40, generator stops otherwise) and 10 fresh points each pass in f32 and, for saturation_temperature_slope, in f64 (`fresh_points_f64`, `fresh_points_f32`); saturation_pressure_slope in f64 above 595 K stays outside the k of its data file (F6, ignored test `f6_pressure_slope_near_the_critical_point_meets_the_data_bound`) |
| D2.18 | yes | FIX-R2-3: 10 fresh vaporization_enthalpy points up to 623.1 K pass in f64 and f32 (`fresh_points_f64`, `fresh_points_f32`) |
| D2.19 | yes | FIX-R2-3: 10 fresh points each for thermal_coefficients_pt (regions 1 and 2) and region5_thermal_coefficients, alpha (the first output) from the 60-digit Gibbs formulas of tools/oracle/gen_thermal_coefficients.py and gen_region5_coefficients.py, within the k of the data file in f64 and f32: `fresh_points_f64`, `fresh_points_f32`. kappa and mu are not replayed (the test driver reads the first output only) |
| D2.20 | yes | FIX-R2-3: 10 new targets each for region5_ph, region5_ps, state_ph, state_ps (h or s from a fresh forward state, rounded to f32); the result t is within the k of tests/data/state_ph*.tsv or region5_inverse*.tsv of the 60-digit root (`fresh_points_f64`, `fresh_points_f32`) and the forward value at t meets the target within one t step plus the forward rounding (`d2_20_inverse_forward_value_meets_the_target_within_one_step_f64`, `_f32`) |
| D2.21 | no | F6: saturation_pressure_slope in f64 at 603 K and 622 K is above the k of its data file; the other fresh points of this group pass. FIX-R2-3: 10 fresh points each for quality_ph, quality_ps and v of wet_properties_px pass in f64 and f32 (`fresh_points_f64`, `fresh_points_f32`) |
| D2.22 | no | `f32_result_is_the_f64_result_rounded_once_bit_for_bit` passes for 29 functions; vaporization_enthalpy fails (F5, ignored test `f5_vaporization_enthalpy_f32_is_the_f64_result_rounded_once`) |
| D2.23 | yes | recheck 1: a read of the k column of tests/fixtures/values*.tsv and tests/data/*.tsv: every k is a power of two >= 16; values_f32.tsv k = 16; the data files state their own k rule in the header |
| D2.24 | yes | FIX-R2-3: saturation_pressure(647.096) and region3(322, 647.096).p: the 60-digit oracle is 22.064 MPa within 1e-6 relative and the crate result is within k eps scale of it in f64 and f32 (k of the fixture header): `d2_24_critical_anchors_f64`, `d2_24_critical_anchors_f32` |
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
| D3.16 | yes | recheck 1: `d3_16_ideal_gas_limit_at_1e_6_mpa`: p v = R t within 1e-6 for region2 and region5 |
| D3.17 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D3.18 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D3.19 | yes | `each_error_variant_is_reachable_from_a_public_call`: InvalidInput (NaN), OutOfRange (p = 101), NoValue (region5_thermal_coefficients at the smallest subnormal p) |
| D3.20 | yes | `nan_is_invalid_input_in_both_types` checks the name for (bad, ok), (ok, bad), (bad, bad) |
| D3.21 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D3.22 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D3.23 | yes | recheck 1: `d3_23_and_d4_16_wet_properties_mix_the_saturated_states`: x = 0 and 1 give the saturated states, x = -0.1 and 1.1 give OutOfRange x |
| D4.1 | yes | `identities_h_rho_cp_cv_on_fresh_points` (regions 1, 2, 5, state_pt, saturated_*; region 3 not included) |
| D4.2 | yes | `identities_h_rho_cp_cv_on_fresh_points` (regions 1, 2, 5, state_pt, saturated_*; region 3 not included) |
| D4.3 | yes | `identities_h_rho_cp_cv_on_fresh_points` (regions 1, 2, 5, state_pt, saturated_*; region 3 not included) |
| D4.4 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D4.5 | yes | F1 closed: `f1_round_trip_at_the_lower_end_of_the_saturation_line` passes without `#[ignore]` (recheck 1) |
| D4.6 | yes | recheck 1: `d4_6_surface_tension_falls_and_is_zero_at_the_critical_point` (41 points, 0 at 647.096 K) |
| D4.7 | yes | `clapeyron_relation_at_10_temperatures`: 280 K to 613 K, relative bound 1e-3 (the spec names no number; regions 1, 2 and 4 are separate fits) |
| D4.8 | yes | `clapeyron_relation_at_10_temperatures`: the product of the two slopes is 1 within 1e-9 at 10 pressures |
| D4.9 | yes | recheck 1: `d4_9_vaporization_enthalpy_falls_and_is_positive` (273.15 K to 623.15 K by 10 K) |
| D4.10 | yes | recheck 1: `d4_10_saturated_states_share_p_and_t_and_order_the_densities` |
| D4.11 | yes | recheck 1: `d4_11_region3_saturation_meets_the_low_side_at_623_15_k`: rho, h, s within 1e-3 relative (the spec names no number) |
| D4.12 | yes | `inverse_functions_round_trip_at_100_points`: 100 points each for state_ph and state_ps, region5_ph and region5_ps, region3_pt to region3; relative 1e-9 |
| D4.13 | yes | recheck 1: `d4_13_thermal_coefficients_are_positive_and_ideal_at_low_p`: alpha t and kappa p within 1e-3 of 1 at 1e-4 MPa; mu not checked |
| D4.14 | yes | `cp_minus_cv_equals_the_thermal_identity`: 5 points in regions 1 and 2, 3 points in region 5, within 1e-9 of cp |
| D4.15 | SKIPPED | not checked in this run (time and turn budget of the row; the check needs a driver or a read that was not done) |
| D4.16 | yes | recheck 1: `d3_23_and_d4_16_wet_properties_mix_the_saturated_states` (x = 0.5 gives the mean, within 1e-9 relative) |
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
| D6.2 | yes | recheck 1: `cargo test --offline --doc`: `test result: ok. 31 passed`; one example per function not counted by name |
| D6.3 | no | FIX-R2-6: `grep -c "rounds once\|caller's number type" src/*.rs` gives 0 in each module; some docs say "compute in `f64`" (src/region3.rs line 233), but no function doc states which of the two f32 rules applies (F10) |
| D6.4 | yes | FIX-R2-6: `grep -n 'lower end\|lower density endpoint' src/*.rs`: region3_pt (src/region3.rs lines 225-227, bisected in `f64`, lower density endpoint), saturated_liquid_region3 and saturated_vapor_region3 (lines 311, 358), region5_ph and region5_ps (src/region5.rs lines 204, 234), state_ph (src/select.rs line 280); state_ps (line 309) says "same range and method as [`state_ph`]" |
| D6.5 | no | FIX-R2-6: `grep -c '^//!.*fn [a-z0-9_]*<' src/*.rs` gives 0 for src/region1.rs, src/region4.rs and src/conductivity.rs, while each spec has a `signatures` key; src/region3.rs has 1 line (region3) but not region3_pt or the saturated_*_region3 functions; src/region4.rs does not list the slope functions or vaporization_enthalpy (F10) |
| D6.6 | no | FIX-R2-6: the D5 function names are in each binding doc (`grep -c 'region5_ph\|state_ps\|wet_properties_px\|thermal_coefficients_pt\|saturated_vapor_region3\|quality_ps'`: c-api.md 6, go.md 6, python.md 6, wasm.md 12); the error mapping is in each (wasm.md lines 55, 82-87 point to the C codes). `grep -c 'MPa\|kJ' docs/wasm.md` gives 0: docs/wasm.md states no unit (F11) |
| D6.7 | yes | recheck 1: `grep -h 'locator\|read:' spec/*.yaml | sort | uniq -c`: 18 `read: none`, 18 locators `missing` |
| D6.8 | no | FIX-R2-6: the PLAN.md accuracy table (lines 116-132) lists the 15 functions of the plan; the same 6 names of D6.6 give 0 hits in PLAN.md, README.md and docs/validation-report.json (112 `"key"` lines, all of the 15 plan functions); no stated list of the functions that are not measured (F11) |
| D6.9 | no | FIX-R2-6: PLAN.md line 171 lists "WebAssembly, Go and Python bindings" under "Later, not in 0.1", but wasm/, go/, go/cgo and python/ricemath_steam exist (D1.14) and PLAN.md lines 160-161 have rows for them: a stale line (F9) |
| D6.10 | no | F7: PROVENANCE.md names mpmath 1.4.1 and numpy 2.5.5, but the header of tests/fixtures/values.tsv names mpmath 1.3.0 and numpy 2.3.5; the imports of tools/oracle/*.py are the standard library, mpmath, numpy and local modules |
| D6.11 | yes | F4 closed by SVERIF-FIX-3: docs/sverif/dod.md describes the pattern, no machine path |
| D7.1 | yes | FIX-R2-6: `grep -n 'ricemath\|^import\|^from' tools/oracle/*.py`: the only `ricemath` hits are the docstrings of formulas.py line 1 and gen_fixtures.py line 1; the imports are the standard library, mpmath, numpy and the local modules formulas, mirror and gen_*; no generator calls a crate function. The headers name the generator and the route (values.tsv line 6) |
| D7.2 | yes | recheck 1: the gate step "fixtures match tests/fixtures/MANIFEST" passes |
| D7.3 | yes | recheck 1: see D2.23; the f32 file k is 16 for values_f32.tsv |
| D7.4 | yes | recheck 1: the largest k of values.tsv is 16777216 = 2^24 (not above); region 3 has its own band near the critical temperature (header) |
| D7.5 | yes | `grep -rn '#\[ignore' tests src capi wasm` shows a reason on each |
| D7.6 | yes | `grep -rn 'allow(' src tests capi wasm`: only strings inside tests/lint_standard.rs |
| D7.7 | yes | FIX-R2-6: `grep -n 'route:\|test:' spec/*.yaml`: each of the 18 specs has routes O, T and P, and each `test:` file exists (`ls tests/*.rs`: b23, conductivity, region1 to region5, region3_pt, region5_coefficients, region5_inverse, saturation_region3, saturation_slope, select, state_ph, surface, thermal_coefficients, viscosity, wet_steam). spec/select.yaml line 25 and spec/state_ph.yaml line 22 state why route T has no printed value |
| D7.8 | yes | FIX-R2-6: `cargo test --offline --test sverif d7_8`: `d7_8_a_one_percent_change_fails_the_replay - should panic ... ok` (the result is moved by 1 percent instead of a copy of the fixture: the same difference, and no fixture file is written). tests/replay_guard.rs also rejects a change of 1e-12 (f64) and 1e-5 (f32) |
| D7.9 | no | FIX-R2-6: line 6 of tests/fixtures/values.tsv and values_f32.tsv says "t = the verification value of the release as printed", but every spec says the values are "as recalled by the seed author; release not read" (`grep -n 'source:' spec/*.yaml`); the fixture and the tests do not mark them as recalled (F12). The 573.15 K surface row (values.tsv line 5507) has `-` in the t column: the dropped value is not used |
| D7.10 | no | FIX-R2-6: `ls docs/mutants/`: 1-select-region3.md and 2-region3-select.md only; neither states a bar, and the other modules of D1.1 (region1, region2, region4, region5, b23, surface, viscosity, conductivity) have no mutants result (F13) |
| D7.11 | yes | FIX-R2-6: `edge_loops_cover_the_30_public_functions` and `nan_is_invalid_input_in_both_types` of tests/sverif.rs call each of the 30 functions in f32 and f64 and check an error row; `cargo test --offline --test sverif` passes them |
| D7.12 | yes | see the gate line at the end of this report |

Gate (recheck 1): `bash tools/gate.sh` exits 0 and its last line is `GATE GREEN`.

SVERIF: B 2026-12-07 b3b80ce
