KEY_TAIL: SVERIF-FIX-1-SATURATION-LOWER-END
TITLE: Steam SVERIF fix 1: accept the saturation pressure of 273.15 K in saturation_temperature
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. saturation_temperature(saturation_pressure(273.15)) returns OutOfRange p because the lower bound 0.000611213 MPa is above the line value 0.0006112126774443454 MPa. Turn on the ignored test f1_round_trip_at_the_lower_end_of_the_saturation_line in tests/sverif.rs (remove the `#[ignore]`). Files it may change: src/region4.rs, spec/region4.yaml, tests/region4.rs, tests/sverif.rs, and the C, Go, wasm and Python replay tests only if a range text changes. Keep the range notes in all bindings and docs in line. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given p = saturation_pressure(273.15) in f64 and in f32, when saturation_temperature(p) runs, then it returns Ok and the value is 273.15 within 1e-9 relative.
2. Given p = 0.0006 MPa (below the line value at 273.15 K), when saturation_temperature(p) runs, then it returns OutOfRange with name p.
3. Given the test f1_round_trip_at_the_lower_end_of_the_saturation_line, when `cargo test --offline --test sverif` runs, then it passes and no ignored test names F1.
4. Given the range note of saturation_temperature in spec/, src/ and the binding docs, when they are read, then they state the same lower bound.

KEY_TAIL: SVERIF-FIX-2-SATURATED-LIQUID-623K
TITLE: Steam SVERIF fix 2: saturated_liquid near 623.15 K meets the fixture bound
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md. saturated_liquid(623.114990234375) has errors of 1.1 to 1.9 times the bound of u, h, cv and w (route O). Find the cause (the rounding of p_s in the call of region1, or a bound that is too tight) and either improve the code in src/select.rs or, with the owner's decision, widen the k of the key in the oracle generator. Turn on the ignored test f2_saturated_liquid_near_the_upper_end_meets_the_fixture_bound in tests/sverif.rs and remove the exception is_finding_row. Files it may change: src/select.rs, tests/select.rs, tests/sverif.rs. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given saturated_liquid at the t of the rows of fresh_points.tsv above 623.0 K, when it runs in f64, then u, h, cv and w are within k eps scale of the oracle value.
2. Given saturated_vapor at the same t, when it runs, then it stays within its bound.
3. Given the test f2_saturated_liquid_near_the_upper_end_meets_the_fixture_bound, when `cargo test --offline --test sverif` runs, then it passes without `#[ignore]`.

KEY_TAIL: SVERIF-FIX-3-SKIPPED-CHECKS-TESTS
TITLE: Steam SVERIF fix 3: tests for the statements that SVERIF-2 left SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Findings F3 and F4 of docs/sverif/report.md. Add tests in tests/sverif.rs for the statements marked SKIPPED in the report that need only Rust: the edge loops for region3_pt, saturated_liquid_region3, saturated_vapor_region3 and vaporization_enthalpy (D3.1 to D3.5), the bit-for-bit f32 rule (D2.22), the Clapeyron and thermal identities (D4.7, D4.8, D4.14), the round trips of the inverse functions (D4.12) and the three error variants (D3.19). Add fresh points for the extra functions in tools/sverif/fresh_points.py and tests/sverif/generated/fresh_points.tsv. Remove the grep pattern with a machine path from docs/sverif/dod.md. Limits: tests only. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each of the 30 public functions, when NaN, an infinity, zero, f64::MAX and a subnormal are passed in f32 and f64, then the error variant and the argument name are those of the statements D3.1 to D3.5.
2. Given 5 f64 inputs per function, when the f32 function runs on the same inputs, then its result equals the f64 result rounded to f32 bit for bit.
3. Given 10 fresh points of each extra function, when they run, then they are within the route tolerances.
4. Given the Clapeyron relation at 10 temperatures, when the slope and vaporization_enthalpy run, then they agree within the spec tolerance.
