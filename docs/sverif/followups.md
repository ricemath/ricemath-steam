KEY_TAIL: SVERIF-FIX-R2-1-REGION4-F32-LATENT-AND-SLOPE
TITLE: Steam SVERIF fix R2-1: vaporization_enthalpy f32 rounding and the pressure slope near the critical point
SIZE: m
DEPENDS_ON: none
TEXT: Findings F5 and F6 of docs/sverif/report.md. F5: vaporization_enthalpy in f32 rounds the vapor and the liquid enthalpy to f32 before the difference, so the result is not the f64 result rounded once. F6: saturation_pressure_slope in f64 at 603 K and 622 K is about 40 eps relative from the oracle, above k = 16 of tests/data/saturation_slope.tsv. Fix the f32 path in src/region4.rs; for F6 improve the f64 evaluation or, with the owner's decision, widen the k in the oracle generator and regenerate. Turn on the ignored tests f5_vaporization_enthalpy_f32_is_the_f64_result_rounded_once and f6_pressure_slope_near_the_critical_point_meets_the_data_bound in tests/sverif.rs, and remove the exceptions is_slope_finding_row and the vaporization_enthalpy filter. Files it may change: src/region4.rs, tests/region4.rs, tests/sverif.rs, tools/oracle/gen_saturation_slope.py, tests/data/saturation_slope.tsv, tests/data/saturation_slope_f32.tsv, tests/fixtures/MANIFEST. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given 5 f64 inputs of vaporization_enthalpy, when the f32 function runs on the same inputs, then its result equals the f64 result rounded to f32 bit for bit.
2. Given the fresh points of saturation_pressure_slope above 595 K, when it runs in f64, then each result is within k eps scale of the oracle value.
3. Given the tests f5_vaporization_enthalpy_f32_is_the_f64_result_rounded_once and f6_pressure_slope_near_the_critical_point_meets_the_data_bound, when `cargo test --offline --test sverif` runs, then they pass without `#[ignore]`.
4. Given `cargo test --offline --test region4`, when it runs, then all tests pass.

KEY_TAIL: SVERIF-FIX-R2-2-FIXTURE-PROVENANCE-VERSIONS
TITLE: Steam SVERIF fix R2-2: the fixture header and PROVENANCE.md name the same oracle versions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F7 of docs/sverif/report.md (statement D6.10). The header of tests/fixtures/values.tsv names mpmath 1.3.0 and numpy 2.3.5; PROVENANCE.md and tests/data/*.tsv name mpmath 1.4.1 and numpy 2.5.5. Regenerate the fixtures with tools/oracle/gen_fixtures.py in the oracle environment (mpmath 1.4.1, numpy 2.5.5), or, if the owner keeps the old values, state the versions used in PROVENANCE.md. Do not type a fixture value. Files it may change: tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv, tests/fixtures/MANIFEST, PROVENANCE.md, docs/sverif/report.md. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the header of tests/fixtures/values.tsv and values_f32.tsv, when it is read, then the mpmath and numpy versions are those of PROVENANCE.md.
2. Given tests/fixtures/MANIFEST, when the gate runs its manifest step, then every fixture hash matches.
3. Given `cargo test --offline`, when it runs, then every replay test passes.

KEY_TAIL: SVERIF-FIX-R2-3-ORACLE-POINTS-EXTRA-FUNCTIONS
TITLE: Steam SVERIF fix R2-3: 10 new oracle points for each extra function
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md, statements D2.14 to D2.20 and D2.24. Add 10 new oracle points (route O, mpmath 60 digits, not fixture inputs) for region3_pt, saturated_liquid_region3, saturated_vapor_region3, saturation_pressure_slope, saturation_temperature_slope (check against `mpmath.diff`), region5_thermal_coefficients, thermal_coefficients_pt, region5_ph, region5_ps, state_ph, state_ps, quality_ph, quality_ps and wet_properties_px, and the critical anchors of D2.24. Update the statement table of the report. Limits: tests only. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given 10 fresh points of each function of D2.14 to D2.21, when they run in f64 and f32, then each result is within k eps scale of the oracle value with the k of its data file.
2. Given the inverse functions at 10 new targets, when the result t runs forward, then the forward value brackets the target within one step.
3. Given t = 647.096 K and rho = 322 kg/m^3, when saturation_pressure and region3 run, then they give 22.064 MPa within the bound.
4. Given docs/sverif/report.md, when it is read, then D2.14 to D2.20 and D2.24 are yes or no with the test name.

KEY_TAIL: SVERIF-FIX-R2-4-HARD-CASES-AND-PROPERTY-RULES
TITLE: Steam SVERIF fix R2-4: tests for the hard cases, edge rules and the open property statements
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md, statements D3.9, D3.12 to D3.15, D3.17, D3.18, D3.21, D3.22, D4.4, D4.15, D4.17, D4.18 and D4.20. Add Rust tests in tests/sverif.rs: the region_of branch switch and corners, region2 at 100 MPa in f32, region 3 near the critical point, region1 at 273.15 K, transport at rho = 0, f32 overflow scan, inverse range ends, state_ph two-phase rejection and quality ends, monotone h and p, quality linearity, transport positivity, region_of agreement in f32 and f64, and the limits of D4.20. A test that fails because of the code gets `#[ignore = "SVERIF F<n>: ..."]` and a new finding. Limits: tests only. Files it may change: tests/sverif.rs, docs/sverif/report.md. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the statements D3.9, D3.12 to D3.15, D3.17, D3.18, D3.21 and D3.22, when `cargo test --offline --test sverif` runs, then a test named for each statement passes or is ignored with a finding id.
2. Given the statements D4.4, D4.15, D4.17, D4.18 and D4.20, when the same command runs, then a test named for each statement passes or is ignored with a finding id.
3. Given each new test, when it runs, then it takes less than 5 seconds.
4. Given docs/sverif/report.md, when it is read, then these statements are yes or no with the test name.

KEY_TAIL: SVERIF-FIX-R2-5-BINDING-ERRORS-AND-BITS
TITLE: Steam SVERIF fix R2-5: binding checks of error variants and bit-for-bit values
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md, statements D5.1 to D5.20 (checked by name only). Read and run the replay tests of capi/tests, go, go/cgo, wasm and python/tests for the error variant mapping and the bit-for-bit equality with the Rust crate; record the command and its output per statement. Add a replay case to a binding test only where a statement has none. Limits: tests only. Files it may change: capi/tests/, go/*_test.go, go/cgo/*_test.go, wasm/tests/, python/tests/, docs/sverif/report.md. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each binding, when its replay test runs, then it passes and the command and output are in the report.
2. Given an error input per variant, when each binding runs it, then the error maps to the variant named in docs of the binding.
3. Given docs/sverif/report.md, when it is read, then D5.1 to D5.20 are yes or no with evidence.

KEY_TAIL: SVERIF-FIX-R2-6-DOC-SCOPE-AND-RELEASE-READS
TITLE: Steam SVERIF fix R2-6: the doc, scope and release-value reads that remain SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md, statements D1.10 to D1.13, D2.2 to D2.8 (route T), D6.3 to D6.6, D6.8, D6.9, D7.1 and D7.7 to D7.11. Do each read and record the command and its output; a route T check needs a release value read from the release, so it stays SKIPPED with the reason when no release is available. Write a doc finding for each statement that is no. Limits: tests only. Files it may change: docs/sverif/report.md, tests/sverif.rs. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each statement of the TEXT, when docs/sverif/report.md is read, then it is yes, no or SKIPPED with a reason and a command or citation.
2. Given a statement that is no, when the report is read, then it has a finding with a grade.
3. Given the last line of the report, when it is read, then it has the form `SVERIF: <grade> <date> <commit>`.
