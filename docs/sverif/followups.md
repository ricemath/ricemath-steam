# Verification finding dispositions

This register records repairs and evidence, without assigning a verification grade.
The historical observations remain in `report.md`. The latest open findings there
were F3, F15 and F16. Commands below run from the repository root unless stated.

| Finding | Disposition | Proof or reason |
|---|---|---|
| F1 | repaired | `tests/sverif.rs::f1_round_trip_at_the_lower_end_of_the_saturation_line` |
| F2 | repaired | `tests/sverif.rs::f2_saturated_liquid_near_the_upper_end_meets_the_fixture_bound` |
| F3 | repaired | D2.2, D2.4, D2.6 and D2.8: `tests/sverif.rs::release_verification_tables` checks all 72 printed values (three states, six properties, four regions) from directly read IF97 Tables 5, 15, 33 and 42. `tools/oracle/gen_release_tables.py` extracts the registered PDF without using the core or oracle and derives each bound from half the last printed digit, with no extra oracle allowance. |
| F4 | repaired | `dod.md` D6.11 describes its prohibited-path pattern without a machine path. |
| F5 | repaired | `tests/sverif.rs::f5_vaporization_enthalpy_f32_is_the_f64_result_rounded_once` |
| F6 | repaired | `tests/sverif.rs::f6_pressure_slope_near_the_critical_point_meets_the_data_bound` |
| F7 | repaired | `python3 -I tools/check_fixtures.py`; provenance distinguishes fixture and later data generation versions. |
| F8 | repaired | `tests/sverif.rs::f8_quality_is_1_at_saturated_vapor_of_the_saturation_temperature` |
| F9 | repaired | `tests/sverif.rs::f9_plan_puts_melting_sublimation_and_gibbs_helpers_out_of_scope` |
| F10 | repaired | `tests/sverif.rs::f10_plan_has_no_stale_later_line_and_a_row_for_the_extra_functions` |
| F11 | repaired | `python3 -I tools/lint/check_fn_docs.py`; public function documentation gives the f32 rule. |
| F12 | repaired | The three `tests/sverif.rs::f12_` tests check binding units and extra function coverage. |
| F13 | repaired | `python3 -I tools/check_fixtures.py`; the fixture header explicitly marks recalled verification values. |
| F14 | repaired | `docs/mutants/summary.md` records each module result and the detection bar; this task makes no new mutation-score claim. |
| F15 | repaired | `cargo test --offline --locked -j 2 -p ricemath-steam-capi --lib`: `exported_state_panic_detail` and `exported_scalar_panic_detail`, each in f64 and f32, inject a panic inside the actual exported C function and check status 5, kind name `panic`, complete detail, unchanged output, and a successful next call. The thread-local hook and its calls use `cfg(test)` plus `std`; release builds have no hook. |
| F16 | repaired | `(cd go && go test -p 2 -tags ricemath_capi -race -count=1 ./...)`: `TestFreshPointsBitEqual` asserts equal bits for every result field at 20 fresh points per function and precision; no `ulpBound` remains. `TestTransportBitsAtEdges` adds zero density, range ends, the critical neighbor, and nonfinite-result errors. Go's transport exponential and surface power now follow the locally cached MIT-licensed Rust libm evaluation. |

## Other incomplete checks recorded in the report

- The short sample counts of D2.1, D2.3, D2.5, D2.7 and D2.9 through
  D2.13 are repaired. `tools/sverif/fresh_points.py` now generates at least
  20 distinct inputs for each base function; existing fixture tolerances remain.
  `d2_base_functions_have_twenty_fresh_points`, `fresh_points_f64`,
  `fresh_points_f32` and `fresh_points_are_new` check counts, accuracy and novelty.
- D2.19's first-output-only replay is repaired. The generator writes separate
  alpha, kappa and mu rows using each output's existing data-file bound;
  `d2_19_fresh_points_cover_every_coefficient` checks ten rows per output and
  both fresh-point replay tests check every output.
- Upstream route X stays unavailable: the prohibited steam packages are neither
  read nor run. This is an optional cross-library route, not an independent
  replacement for the directly read release tables.
- The missing `cargo public-api` tool does not prevent the existing Rust tests
  from compiling the public calls. This task makes no public-API snapshot claim.
- Coverage and the full gate remain factory checks, as required by this task's
  execution budget. No coverage result or new gate result is claimed here.
- `tests/sverif.rs` has no ignored test; the prior F1, F2, F5, F6 and F8
  regressions all run normally.

## Regression evidence

Before repair, all four new C-export panic tests returned status 0 instead of 5;
strict Go comparison failed for each of the three transport functions; the
sample-count and coefficient-coverage tests failed against the previous generated
data. `open_findings_have_dispositions_and_evidence` failed against the old
follow-up proposals. The release replay also failed before extraction because
the source-derived rows were absent; its one-percent perturbation check rejects
an incorrect result for every printed value. The focused commands above and
`cargo test --offline --locked -j 2 --test sverif` exercise the repairs.

## Release-table reproduction

`pdftotext` (Poppler) is needed only to regenerate or check the source extraction:
`python3 -I tools/oracle/gen_release_tables.py docs/sources/iapws-if97-rev.pdf --check`.
The generator checks the registered PDF hash, reads all three input states and
six properties per table, and preserves the precision of each printed decimal.
Rust replay uses the generated TSV, so a fresh clone needs neither the source PDF
nor Poppler to run the test. The original recalled fixtures remain unchanged.
The formula is published in IAPWS R7-97(2012); source verification values are
attributed to the International Association for the Properties of Water and Steam.

The release-table generator checks that the decimal exponent is an integer
before computing the half-digit bound. This repairs the retained Pyright
operator error without a lint exception: `pyright tools/oracle/gen_release_tables.py`
reports zero errors, and the extraction `--check` above still matches all 72 values.
