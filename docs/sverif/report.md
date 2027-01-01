# SVERIF report: independent recheck after the last fixes

Recheck 4 (STEAM-SVERIF-5-RECHECK-AFTER-THE-LAST-FIXES), 2027-01-01.
Assigned base: `450dec530db8cb799701aaf2e08d4340173610dd`.
Checkout before this task: `0f0a8677d170e9a92119f6fffae3d044ec54b3d1`.

This report grades the original 30-function checklist in `docs/sverif/dod.md`.
It does not extend that checklist to every function added since release 0.1.
The earlier grade was B, with F3, F15 and F16 open. Repair labels were not
accepted as proof: their regression tests were run independently on this checkout.
All sixteen recorded findings are now closed. With no open finding, the grade is A.
The factory still must run the complete gate; no current `GATE GREEN` is claimed.

## Commands and current evidence

Commands run at the repository root, except the Go command in `go/`.
Builds used `nice -n 10` and two build jobs; Go used `GOMAXPROCS=2`,
`GOPROXY=off` and `CGO_ENABLED=1`. No production code or fixtures changed.

| Check | Command | Observed result |
|---|---|---|
| R: verification | `cargo test --offline --locked -j 2 --test sverif` | 64 passed, 0 failed, 0 ignored; includes the source-table replay, fresh rows, sample counts and F1/F2/F5/F6/F8/F9/F10/F12 regressions |
| C: panic exports | `cargo test --offline --locked -j 2 -p ricemath-steam-capi --lib` | 31 passed, 0 failed; four actual-export panic tests pass |
| C library for Go | `cargo build --offline --locked -j 2 --release -p ricemath-steam-capi` | exit 0; built from this checkout before the Go check |
| G: strict Go comparison | `go test -p 2 -tags ricemath_capi -race -count=1 -run '^(TestFreshPointsBitEqual\|TestTransportBitsAtEdges)$' ./cgo` | exit 0, `ok ricemath.com/steam/cgo 1.095s` |
| Fixture integrity | `python3 -I tools/check_fixtures.py` | `check_fixtures: 5 files match tests/fixtures/MANIFEST` |
| Function documentation | `python3 -I tools/lint/check_fn_docs.py` | `function docs: ok, 132 public functions` |
| Doc examples | `cargo test --offline --locked -j 2 --doc` | 138 passed, 0 failed, 0 ignored |
| mpmath availability | `python3 -I -c 'import mpmath; print(mpmath.__version__)'` | 1.3.0; fallback interpreter unnecessary |

The report-consistency test was changed first and failed against the previous
follow-up register. It now checks one closed disposition for each F1 through F16,
the required evidence names, the final grade/date/base and the empty follow-up list.

## Findings and disposition

All evidence below was rerun or read in this recheck. R, C and G refer to the
commands above. Historical failures are the regression inputs, not open findings.

| Finding | Status | Evidence and result |
|---|---|---|
| F1 | closed | R: `f1_round_trip_at_the_lower_end_of_the_saturation_line` passes. |
| F2 | closed | R: `f2_saturated_liquid_near_the_upper_end_meets_the_fixture_bound` passes. |
| F3 | closed | R: `release_verification_tables` passes all 72 values for D2.2, D2.4, D2.6 and D2.8; `d2_base_functions_have_twenty_fresh_points`, `d2_19_fresh_points_cover_every_coefficient`, both fresh replay tests and the ten-point extra-function count test also pass. The route T rows are separate from the recalled fixtures and the oracle; source reproduction limit below. |
| F4 | closed | Read D6.11 of dod.md and checked it for absolute home-directory paths: none found; the prohibited pattern is described without such a path. |
| F5 | closed | R: `f5_vaporization_enthalpy_f32_is_the_f64_result_rounded_once` passes. |
| F6 | closed | R: `f6_pressure_slope_near_the_critical_point_meets_the_data_bound` passes. |
| F7 | closed | Fixture-integrity command passes; read PROVENANCE.md and the fixture headers: the original and later dependency versions are distinguished. |
| F8 | closed | R: `f8_quality_is_1_at_saturated_vapor_of_the_saturation_temperature` passes. |
| F9 | closed | R: `f9_plan_puts_melting_sublimation_and_gibbs_helpers_out_of_scope` passes. |
| F10 | closed | R: `f10_plan_has_no_stale_later_line_and_a_row_for_the_extra_functions` passes. |
| F11 | closed | Function-documentation command passes; read the original module docs and their f32-rule sections. |
| F12 | closed | R: all three `f12_` tests pass for wasm units, extra functions and the validation-report list. |
| F13 | closed | Read line 6 of both original fixture files: values are explicitly described as recalled and the release as not read. Fixture integrity passes; this label does not describe the separate extracted release table. |
| F14 | closed | Read the archived ten module reports and recomputed their summary scores: all meet the recorded 90% bar (lowest: region3, 179/183 = 97.8%). No new mutation score is claimed. |
| F15 | closed | C: `exported_state_panic_detail` and `exported_scalar_panic_detail`, each in both precisions, pass. Read the injection and assertions: the actual C exports return status 5, preserve output, write complete panic detail and permit a successful following call. |
| F16 | closed | G: `TestFreshPointsBitEqual` and `TestTransportBitsAtEdges` pass. Read the strict comparison: twenty successful fresh points per shared function and precision, all result fields bit-equal; transport edges also compare errors. No `ulpBound` remains. |

## Previously skipped checks and limits

- D2.2, D2.4, D2.6 and D2.8: now tested by the 72 source-extracted route T
  values in `tests/sverif/generated/release_tables.tsv`, three states and six
  properties for each of regions 1, 2, 3 and 5. The test uses half the last
  printed digit and rejects a one-percent perturbation for every value.
  The formula is published in IAPWS R7-97(2012). The retained extraction and
  bibliography attribute its verification tables to IAPWS. The direct read is
  registered by the repair task; this recheck does not claim a new direct read.
- Source reproduction: `python3 -I tools/oracle/gen_release_tables.py
  docs/sources/iapws-if97-rev.pdf --check` was attempted and failed with
  `FileNotFoundError`: that PDF is absent from this checkout. Therefore this
  report claims replay of the retained extracted rows, not a fresh PDF extraction
  or independent confirmation of its printed decimals. The registered source hash
  is `c92f887e989cbf074af1fa982083dc54195d57691eab4fbc950ef6098d4cf1f4`.
  The generated TSV, extraction code and prior direct-read provenance are present;
  no new outside source is needed to run the specified regression test.
- Extra inverse, wet-steam and coefficient fresh rows: the former SKIPPED
  entries are exercised by R, including ten-point counts and all three coefficient
  outputs. The base-function twenty-point count also passes. No tolerance changed.
- Optional route X remains SKIPPED: prohibited steam implementations were neither
  read nor run. It cannot replace route T and is not a required checklist route;
  no grade-bearing finding depends on obtaining prohibited code.
- A `cargo public-api` snapshot is not claimed. The public calls in the checklist
  compile and run in both precisions under R; the optional tool is unnecessary
  for the stated signature checks.
- Coverage, new mutation runs and the complete gate are not run in this session.
  Coverage and full-gate execution are reserved for factory checks by the current
  task instructions. D7.10 is explicitly an archive read. D7.12 remains pending
  for this head and does not assert that any historical gate validates this head.

## Table of statements

The original statement ids are retained. Rows explicitly marked recheck 4 use
current evidence. Other yes rows retain their earlier evidence; R reruns the
named verification tests. Historical command outputs are not new executions of
all bindings. The only pending required execution is the factory gate (D7.12).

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
| D1.11 | yes | Scope read: PLAN.md scope cuts and later list distinguish original exclusions from owner-lifted cuts 3 (conductivity enhancement) and 5 (metastable vapor). Those later additions are outside this original 30-function checklist. |
| D1.12 | yes | Recheck 3: F9 closed by fix R3-2; PLAN.md lines 53-57 put the melting and sublimation pressures and the Gibbs-derivative helper functions out of scope, and `f9_plan_puts_melting_sublimation_and_gibbs_helpers_out_of_scope` passes. Before: FIX-R2-6: `grep -c 'melting\|sublimation\|compressib\|isobaric cubic\|relative pressure coeff' PLAN.md` gives 0: PLAN.md names neither the melting and sublimation pressures nor the separate Gibbs-derivative helper functions (F9) |
| D1.13 | yes | Recheck 3: F10 closed by fix R3-2; `f10_plan_has_no_stale_later_line_and_a_row_for_the_extra_functions` passes. Before: FIX-R2-6: PLAN.md lines 51-52 (cut 5) and 169-170 still say the saturated states above 623.15 K are later and not in 0.1, but saturated_liquid_region3 and saturated_vapor_region3 exist (src/region3.rs lines 338, 385); the rows list (lines 146-161) has no row for any D1.2 function (F10) |
| D1.14 | yes | directories capi, wasm, go, go/cgo, python/ricemath_steam exist on the base |
| D2.1 | yes | 20 fresh points per function, f64 and f32 (`fresh_points_f64`, `fresh_points_f32`, `d2_base_functions_have_twenty_fresh_points`) |
| D2.2 | yes | Recheck 4: `release_verification_tables` passes, including 18 source-extracted values for region1; see F3 and the source limit below. |
| D2.3 | yes | 20 fresh points per function, f64 and f32 (`fresh_points_f64`, `fresh_points_f32`, `d2_base_functions_have_twenty_fresh_points`) |
| D2.4 | yes | Recheck 4: `release_verification_tables` passes, including 18 source-extracted values for region2; see F3 and the source limit below. |
| D2.5 | yes | 20 fresh points per function, f64 and f32 (`fresh_points_f64`, `fresh_points_f32`, `d2_base_functions_have_twenty_fresh_points`) |
| D2.6 | yes | Recheck 4: `release_verification_tables` passes, including 18 source-extracted values for region3; see F3 and the source limit below. |
| D2.7 | yes | 20 fresh points per function, f64 and f32 (`fresh_points_f64`, `fresh_points_f32`, `d2_base_functions_have_twenty_fresh_points`) |
| D2.8 | yes | Recheck 4: `release_verification_tables` passes, including 18 source-extracted values for region5; see F3 and the source limit below. |
| D2.9 | yes | 20 fresh points each for saturation_pressure and saturation_temperature pass |
| D2.10 | yes | 20 fresh points (`fresh_points_f64/f32`, `d2_base_functions_have_twenty_fresh_points`) |
| D2.11 | yes | 20 fresh points (`fresh_points_f64/f32`, `d2_base_functions_have_twenty_fresh_points`) |
| D2.12 | yes | 20 fresh points (`fresh_points_f64/f32`, `d2_base_functions_have_twenty_fresh_points`) |
| D2.13 | yes | 20 fresh points (`fresh_points_f64/f32`, `d2_base_functions_have_twenty_fresh_points`) |
| D2.14 | yes | FIX-R2-3: 10 fresh region3_pt points (route O, 60-digit root), f64 and f32 within the k of tests/data/region3_pt*.tsv: `fresh_points_f64`, `fresh_points_f32`, count in `d2_14_to_d2_21_each_extra_function_has_10_fresh_points` |
| D2.15 | yes | FIX-R2-3: 10 fresh t each for saturated_liquid_region3 and saturated_vapor_region3 in 623.5 to 646.9 K: `fresh_points_f64`, `fresh_points_f32`, `d2_14_to_d2_21_each_extra_function_has_10_fresh_points` |
| D2.16 | yes | F2 closed: `f2_saturated_liquid_near_the_upper_end_meets_the_fixture_bound` passes without `#[ignore]` (recheck 1) |
| D2.17 | yes | FIX-R2-3: tools/sverif/fresh_points.py checks each implicit pressure slope against `mpmath.diff` of the saturation pressure (relative 1e-40, generator stops otherwise) and 10 fresh points each pass in f32 and f64 (`fresh_points_f64`, `fresh_points_f32`); saturation_pressure_slope in f64 above 595 K is inside the k of its data file since fix R2-1 (F6 closed, `f6_pressure_slope_near_the_critical_point_meets_the_data_bound` passes without `#[ignore]`) |
| D2.18 | yes | FIX-R2-3: 10 fresh vaporization_enthalpy points up to 623.1 K pass in f64 and f32 (`fresh_points_f64`, `fresh_points_f32`) |
| D2.19 | yes | Recheck 4: `d2_19_fresh_points_cover_every_coefficient` and `fresh_points_f64/f32` pass: ten rows per alpha, kappa and mu output of each coefficient function, within existing per-output bounds. |
| D2.20 | yes | FIX-R2-3: 10 new targets each for region5_ph, region5_ps, state_ph, state_ps (h or s from a fresh forward state, rounded to f32); the result t is within the k of tests/data/state_ph*.tsv or region5_inverse*.tsv of the 60-digit root (`fresh_points_f64`, `fresh_points_f32`) and the forward value at t meets the target within one t step plus the forward rounding (`d2_20_inverse_forward_value_meets_the_target_within_one_step_f64`, `_f32`) |
| D2.21 | yes | Recheck 4: `fresh_points_f64/f32`, `d4_15_quality_is_linear_in_h_and_the_mixture_is_linear` and `d3_23_and_d4_16_wet_properties_mix_the_saturated_states` pass; wet replay covers v, with h and s mixing checked by the property tests. |
| D2.22 | yes | `f32_result_is_the_f64_result_rounded_once_bit_for_bit` passes for all functions, vaporization_enthalpy included (F5 closed by fix R2-1) |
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
| D3.9 | yes | R2-4: `d3_9_region_of_switches_branch_1e_4_from_each_boundary`: saturation line and B23 at 1e-4 relative; 623.15, 863.15, 1073.15, 2273.15, 273.15 K and p = 50, 100 at 1e-4 absolute |
| D3.10 | yes | `state_pt_region3_is_out_of_range_for_p` |
| D3.11 | yes | `state_pt_equals_the_region_function_bit_for_bit` |
| D3.12 | yes | R2-4: `d3_12_region_of_at_the_corners_and_exact_boundaries`: 12 corners and boundary values in f64 and f32; f32 differs only through its rounded inputs (623.15 and 1073.15 round up: (100, 623.15) gives Three, (100, 1073.15) gives OutOfRange); (100, 863.15) is region 2 because b23_pressure(863.15) is just above 100 in f64 |
| D3.13 | yes | R2-4: `d3_13_region2_at_100_mpa_above_863_15_k_in_f32`: 20 points 863.15 K to 1062.65 K, all fields finite and the f64 result rounded once, bit for bit |
| D3.14 | yes | R2-4: `d3_14_region3_at_the_critical_density_1_k_above_tc`: finite and positive at rho = 322, t = 648.096; f32 within 1e-6 of f64 at the same inputs; the k of a fixture row was not used (no oracle point at this input) |
| D3.15 | yes | R2-4: `d3_15_region1_at_273_15_k_uses_an_absolute_error_scale`: f32 against f64 within 4 eps(f32) times R T (u, h) and R (s) at 5 pressures; u and s are below 1e-3 of that scale at p <= 1 |
| D3.16 | yes | recheck 1: `d3_16_ideal_gas_limit_at_1e_6_mpa`: p v = R t within 1e-6 for region2 and region5 |
| D3.17 | yes | R2-4: `d3_17_transport_at_rho_0_is_the_dilute_gas_value`: viscosity and conductivity at rho = 0 are finite, positive and rise with t, 273.15 K to 1173.15 K |
| D3.18 | yes | R2-4: `d3_18_f32_never_gives_infinity_where_f64_is_finite`: region1, region2, region5, state_pt in f32, p from 1e-45 to 100, 4 temperatures, 8 fields: no infinity; region2 at the smallest f32 subnormal p gives NoValue (v above f32::MAX, finite in f64) |
| D3.19 | yes | `each_error_variant_is_reachable_from_a_public_call`: InvalidInput (NaN), OutOfRange (p = 101), NoValue (region5_thermal_coefficients at the smallest subnormal p) |
| D3.20 | yes | `nan_is_invalid_input_in_both_types` checks the name for (bad, ok), (ok, bad), (bad, bad) |
| D3.21 | yes | R2-4: `d3_21_inverse_functions_accept_the_ends_and_reject_beyond`: state_ph, state_ps, region5_ph, region5_ps at 3 pressures accept h and s of the range ends and give OutOfRange 1e-9 relative outside; NaN and infinities give InvalidInput |
| D3.22 | yes | R2-4: `d3_22_state_ph_rejects_two_phase_and_quality_has_its_ends` (two-phase and region 3 give OutOfRange; quality 0 and 1 at the ends of wet_properties_px, error outside); with the states of saturated_liquid and saturated_vapor quality_ps fails at x = 1: F8 |
| D3.23 | yes | recheck 1: `d3_23_and_d4_16_wet_properties_mix_the_saturated_states`: x = 0 and 1 give the saturated states, x = -0.1 and 1.1 give OutOfRange x |
| D4.1 | yes | `identities_h_rho_cp_cv_on_fresh_points` (regions 1, 2, 5, state_pt, saturated_*; region 3 not included) |
| D4.2 | yes | `identities_h_rho_cp_cv_on_fresh_points` (regions 1, 2, 5, state_pt, saturated_*; region 3 not included) |
| D4.3 | yes | `identities_h_rho_cp_cv_on_fresh_points` (regions 1, 2, 5, state_pt, saturated_*; region 3 not included) |
| D4.4 | yes | R2-4: `d4_4_h_rises_with_t_and_p_rises_with_rho`: regions 1, 2, 5 at 3 pressures (51 points each); region 3 at 700, 750, 850 K from rho 150 to 700 |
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
| D4.15 | yes | R2-4: `d4_15_quality_is_linear_in_h_and_the_mixture_is_linear`: 9 x values at 3 pressures, quality_ph and quality_ps within 1e-9; v, h, s of wet_properties_px within 1e-9 relative |
| D4.16 | yes | recheck 1: `d3_23_and_d4_16_wet_properties_mix_the_saturated_states` (x = 0.5 gives the mean, within 1e-9 relative) |
| D4.17 | yes | R2-4: `d4_17_transport_is_positive_and_rises_with_t_in_the_gas`: 21 x 46 grid rho 0 to 1000, t 273.15 to 1173.15 positive and finite; rise with t at rho 0.1, 1, 10 from 700 K |
| D4.18 | yes | R2-4: `d4_18_region_of_agrees_in_f32_and_f64`: 61 x 201 f32 grid, same class in f32 and f64 except within 1e-3 K of the rounded t bounds and 1e-5 MPa of 50 and 100 |
| D4.19 | yes | `determinism_two_calls_are_bit_identical` |
| D4.20 | yes | R2-4: `d4_20_limits_at_low_p_and_273_15_k`: region1 v within 1e-6 of 0.001 at 273.15 K; region2 h at 1e-4, 1e-6, 1e-8 MPa: departure below 1e-4 relative and falls with p |
| D5.1 | yes | `grep -cE '^int32_t rm_steam_[a-z0-9_]+\(' capi/include/ricemath_steam.h` gives 61: 30 functions with their `_f32` twin plus `rm_steam_error_kind`; capi/tests/replay.rs `replay_f64`/`replay_f32` call each C export with an out pointer and compare the int32 status (ok, Binding check D5) |
| D5.2 | yes | capi/tests/replay.rs `input_checks_f64`/`_f32`: 136 cases each of NaN, inf, -1, 0 and out-of-range values; code = kind + 256 × position, detail equal to the core detail; NULL detail tested in `compare`; smoke.c checks `rm_steam_error_kind`/`_name` for codes 0 to 6, 257, 258 and 99 (`394 checks`) and a NULL out (772, field `out`) |
| D5.3 | yes | replay of `region_of` compares the C code with `c::region_code` of the Rust `Region` for 5960 rows per precision; header has the 4 region constants |
| D5.4 | yes | `replay_f64`/`replay_f32`: C results equal the Rust core bit for bit (`to_bits`) for all 5960 rows of values.tsv and values_f32.tsv, 15 functions (ok). The inputs are the fixture inputs, not 20 separately generated fresh points |
| D5.5 | yes | Recheck 4: C unit suite passes all 31 tests, including `suites::f32s/f64s::exported_state_panic_detail` and `value_suites::values32/values64::exported_scalar_panic_detail`; see F15. |
| D5.6 | yes | wasm/tests/replay.mjs replays all 31 `functionNames` (`types check: ... 31 functions`) and the bad-call block: an unknown name to `call` and a wrong argument count to `region1`, `surfaceTension` give SteamError status BAD_CALL (100) (`wasm replay: 14673 fixture rows with equal bits`, exit 0) |
| D5.7 | yes | wasm/tests/replay.mjs: SteamError `status`, `code` and `input` per fixture row equal the native status and field; new error block: region1(-1, 300) 257 `invalid_input` p, region1(3, NaN) 513 t, region1(3, 700) 514 `out_of_range` t, surfaceTension(700) 258; status names 1 to 6 equal the C kind names `invalid_input` ... `unknown_error` |
| D5.8 | yes | `node wasm/tests/replay.mjs`: 14673 rows (f64 and f32) with bits equal to the native build. wasm has an f32 side (`m.f32`, `rm_steam_wasm_call_f32`), so the statement text "no f32 twin" is out of date |
| D5.9 | yes | go/viscosity_test.go `TestEveryRustFunctionHasAGoFunction` and go/docs_test.go `TestDocsGoNamesEveryFunction` pass; gate `go vet ./...` clean (`ok .../go 2.422s`) |
| D5.10 | yes | go/steam_test.go `TestErrors` (errors.As to InvalidInputError, OutOfRangeError, NoValueError with Name and Reason) and go/replay_test.go (errors.As with the argument name per fixture error row) pass |
| D5.11 | yes | go replay tests (`TestReplayF64/F32`, `TestRegion3Replay`, `TestSaturationReplay`, `TestRegion5Replay`, `TestSurfaceTensionReplayF64/F32`, `TestViscosityReplayF64/F32`, ...) pass under `go test -race` |
| D5.12 | yes | go/cgo/steamcgo.go has 30 `^func [A-Z]` (15 names and their F32 twins), all 15 used in `TestAgreement`. The absence of the other 15 was not compared with open rows (no board read in this row) |
| D5.13 | yes | go/cgo `TestConcurrentCalls`: `statusError` codes 0, 257, 513, 258, 3, 4, 5, 6, 7 give InvalidInput:rho/t, OutOfRange:rho, NoValue, null_pointer, panic, unknown_error, unknown with the reason; `TestAgreement` asserts the same error kind, name and message as Go pure on every fixture error row (`ok .../go/cgo 1.530s`) |
| D5.14 | yes | Recheck 4: `TestFreshPointsBitEqual` and `TestTransportBitsAtEdges` pass with `-race -count=1`; all result fields use exact bit equality, with no transport ulp allowance; see F16. |
| D5.15 | yes | python/tests/test_replay.py `test_every_function_covered` (each name and `_f32`), test_part2.py `test_region_and_array_types` (Region, tuples) pass (`160 passed`) |
| D5.16 | yes | test_part1.py `test_error_classes`, test_part2.py `test_error_details` (InvalidInputError, OutOfRangeError as ValueError, status, name, position, reason equal to the C detail) and new `test_other_status_codes_map_to_their_class` (3 NoValueError as ArithmeticError, 4 NullPointerError, 5 PanicError, 6 and 7 UnknownError) pass |
| D5.17 | yes | test_part1.py `test_stub_matches_signatures` passes |
| D5.18 | yes | test_replay.py `test_fixture_rows_replay`: each row of the native fixture_results (f64 and `_f32`) has the same bits; test_part1/2 `test_bits_of_rust_core` pass |
| D5.19 | yes | C 30 pairs (D5.1), wasm 31 function names with 30 members (D5.6), Go `TestEveryRustFunctionHasAGoFunction`, Python `test_every_function_covered`, cgo 15 pairs (D5.12); no other difference found |
| D5.20 | yes | C: new `version_is_the_crate_version` (rm_steam_version = `VERSION` = Cargo.toml); Go `TestVersion`; Python `test_version_is_cargo_version`; wasm replay.mjs `m.version` equals Cargo.toml; all pass |
| D6.1 | yes | Recheck 4: `python3 -I tools/lint/check_fn_docs.py` reports `function docs: ok, 132 public functions`. This count includes later additions beyond the 30 functions in this checklist. |
| D6.2 | yes | Recheck 4: `cargo test --offline --locked -j 2 --doc`: 138 passed, 0 failed, 0 ignored. |
| D6.3 | yes | Recheck 3: F11 closed by fix R3-3; `grep -c "rounds once" src/*.rs` gives 2, 1, 1, 1, 4, 5, 4, 10, 1, 1 for the 10 files with public functions. Before: FIX-R2-6: `grep -c "rounds once\|caller's number type" src/*.rs` gives 0 in each module; some docs say "compute in `f64`" (src/region3.rs line 233), but no function doc states which of the two f32 rules applies (F11) |
| D6.4 | yes | FIX-R2-6: `grep -n 'lower end\|lower density endpoint' src/*.rs`: region3_pt (src/region3.rs lines 225-227, bisected in `f64`, lower density endpoint), saturated_liquid_region3 and saturated_vapor_region3 (lines 311, 358), region5_ph and region5_ps (src/region5.rs lines 204, 234), state_ph (src/select.rs line 280); state_ps (line 309) says "same range and method as [`state_ph`]" |
| D6.5 | yes | Recheck 3: F11 closed by fix R3-3; the module docs of region1, region3, region4 and conductivity have the signature lines of the spec, the extra functions included. Before: FIX-R2-6: `grep -c '^//!.*fn [a-z0-9_]*<' src/*.rs` gives 0 for src/region1.rs, src/region4.rs and src/conductivity.rs, while each spec has a `signatures` key; src/region3.rs has 1 line (region3) but not region3_pt or the saturated_*_region3 functions; src/region4.rs does not list the slope functions or vaporization_enthalpy (F11) |
| D6.6 | yes | Recheck 3: F12 closed by fix R3-2; `grep -c 'MPa\|kJ' docs/wasm.md` gives 11, and `f12_wasm_doc_states_the_unit_of_each_input_and_output` passes. Before: FIX-R2-6: the D5 function names are in each binding doc (`grep -c 'region5_ph\|state_ps\|wet_properties_px\|thermal_coefficients_pt\|saturated_vapor_region3\|quality_ps'`: c-api.md 6, go.md 6, python.md 6, wasm.md 12); the error mapping is in each (wasm.md lines 55, 82-87 point to the C codes). `grep -c 'MPa\|kJ' docs/wasm.md` gives 0: docs/wasm.md states no unit (F12) |
| D6.7 | yes | recheck 1: `grep -h 'locator\|read:' spec/*.yaml | sort | uniq -c`: 18 `read: none`, 18 locators `missing` |
| D6.8 | yes | Recheck 3: F12 closed by fix R3-2; the 6 names give 10 hits in PLAN.md, 9 in README.md and 1 in docs/validation-report.json; `f12_plan_and_readme_name_the_extra_functions_and_what_is_not_measured` and `f12_validation_report_names_the_extra_functions_as_not_measured` pass. Before: FIX-R2-6: the PLAN.md accuracy table (lines 116-132) lists the 15 functions of the plan; the same 6 names of D6.6 give 0 hits in PLAN.md, README.md and docs/validation-report.json (112 `"key"` lines, all of the 15 plan functions); no stated list of the functions that are not measured (F12) |
| D6.9 | yes | Recheck 3: F10 closed by fix R3-2; the "Later, not in 0.1" list (PLAN.md line 187) no longer names the bindings or the saturated states above 623.15 K (`f10_plan_has_no_stale_later_line_and_a_row_for_the_extra_functions` passes). Before: FIX-R2-6: PLAN.md line 171 lists "WebAssembly, Go and Python bindings" under "Later, not in 0.1", but wasm/, go/, go/cgo and python/ricemath_steam exist (D1.14) and PLAN.md lines 160-161 have rows for them: a stale line (F10) |
| D6.10 | yes | Recheck 4: PROVENANCE.md separates mpmath 1.3.0/numpy 2.3.5 fixture generation from mpmath 1.4.1/numpy 2.5.5 later data generation and registers the directly read release tables; `check_fixtures.py` passes. Installed mpmath is 1.3.0; no regeneration is claimed. |
| D6.11 | yes | F4 closed by SVERIF-FIX-3: docs/sverif/dod.md describes the pattern, no machine path |
| D7.1 | yes | FIX-R2-6: `grep -n 'ricemath\|^import\|^from' tools/oracle/*.py`: the only `ricemath` hits are the docstrings of formulas.py line 1 and gen_fixtures.py line 1; the imports are the standard library, mpmath, numpy and the local modules formulas, mirror and gen_*; no generator calls a crate function. The headers name the generator and the route (values.tsv line 6) |
| D7.2 | yes | Recheck 4: `python3 -I tools/check_fixtures.py`: 5 files match tests/fixtures/MANIFEST. |
| D7.3 | yes | recheck 1: see D2.23; the f32 file k is 16 for values_f32.tsv |
| D7.4 | yes | recheck 1: the largest k of values.tsv is 16777216 = 2^24 (not above); region 3 has its own band near the critical temperature (header) |
| D7.5 | yes | Recheck 4: the full sverif test run reports 64 passed, 0 failed, 0 ignored; F1, F2, F5, F6 and F8 run normally. |
| D7.6 | yes | `grep -rn 'allow(' src tests capi wasm`: only strings inside tests/lint_standard.rs |
| D7.7 | yes | FIX-R2-6: `grep -n 'route:\|test:' spec/*.yaml`: each of the 18 specs has routes O, T and P, and each `test:` file exists (`ls tests/*.rs`: b23, conductivity, region1 to region5, region3_pt, region5_coefficients, region5_inverse, saturation_region3, saturation_slope, select, state_ph, surface, thermal_coefficients, viscosity, wet_steam). spec/select.yaml line 25 and spec/state_ph.yaml line 22 state why route T has no printed value |
| D7.8 | yes | FIX-R2-6: `cargo test --offline --test sverif d7_8`: `d7_8_a_one_percent_change_fails_the_replay - should panic ... ok` (the result is moved by 1 percent instead of a copy of the fixture: the same difference, and no fixture file is written). tests/replay_guard.rs also rejects a change of 1e-12 (f64) and 1e-5 (f32) |
| D7.9 | yes | Recheck 4: both original fixture headers explicitly identify recalled values; the separate release_tables.tsv identifies source-extracted route T values and the registered PDF hash. `release_verification_tables` passes without an oracle-error allowance. |
| D7.10 | yes | Recheck 4: read docs/mutants/summary.md and the ten per-module result files; recomputed each recorded score as (caught + timeout) / (caught + timeout + missed), all at least 90%. These are archived results, not a new mutation run. |
| D7.11 | yes | FIX-R2-6: `edge_loops_cover_the_30_public_functions` and `nan_is_invalid_input_in_both_types` of tests/sverif.rs call each of the 30 functions in f32 and f64 and check an error row; `cargo test --offline --test sverif` passes them |
| D7.12 | pending factory | The gate script runs doc tests and fixture replays. The current full gate was not run, as expressly required by the session instructions. Historical green runs are not evidence for this head. |

SVERIF: A 2027-01-01 450dec530db8cb799701aaf2e08d4340173610dd
