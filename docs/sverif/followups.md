KEY_TAIL: SVERIF-FIX-R3-1-QUALITY-PS-SATURATED-VAPOR
TITLE: Steam SVERIF fix R3-1: quality_ps gives 1 at the saturated vapor entropy
SIZE: m
DEPENDS_ON: none
TEXT: Finding F8 of docs/sverif/report.md (statement D3.22). quality_ps(p, s) with s of saturated_vapor(saturation_temperature(p)) gives OutOfRange at p = 0.01 MPa instead of 1: saturated_vapor recomputes p from t, and the vapor entropy at that p is some ulp above the bound of wet_properties_px. Accept a tolerance of some ulp at the two ends of the wet range and clamp the quality to 0 and 1 there. Turn on the ignored test f8_quality_is_1_at_saturated_vapor_of_the_saturation_temperature in tests/sverif.rs.
Files it may change: src/select.rs, src/region4.rs, tests/sverif.rs, tests/select.rs, spec/select.yaml.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given p in 0.01, 0.1, 1 and 10 MPa and the saturated liquid and vapor of saturation_temperature(p), when quality_ph and quality_ps run on their h and s, then they give 0 and 1 within 1e-9.
2. Given an entropy 1e-6 relative above the saturated vapor entropy, when quality_ps runs, then it gives OutOfRange.
3. Given the test f8_quality_is_1_at_saturated_vapor_of_the_saturation_temperature, when `cargo test --offline --test sverif` runs, then it passes without `#[ignore]`.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-2-PLAN-SCOPE-AND-DOC-UNITS
TITLE: Steam SVERIF fix R3-2: PLAN.md scope lines, wasm units and the extra functions in the docs
SIZE: m
DEPENDS_ON: none
TEXT: Findings F9, F10 and F12 of docs/sverif/report.md (statements D1.12, D1.13, D6.6, D6.8 and D6.9). PLAN.md names neither the melting and sublimation pressures nor the Gibbs-derivative helper functions; cut 5 (lines 51-52) and the "Later, not in 0.1" list (lines 169-171) name the saturated states above 623.15 K and the WebAssembly, Go and Python bindings, which exist; the rows list has no row for the extra functions. docs/wasm.md states no unit. PLAN.md, README.md and docs/validation-report.json do not name the 15 extra functions and give no list of what is not measured. Edit the docs; regenerate docs/validation-report.json with its generator only.
Files it may change: PLAN.md, README.md, docs/wasm.md, docs/validation-report.json, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when it is read, then it states that the melting and sublimation pressures and the Gibbs-derivative helper functions are out of scope or later.
2. Given PLAN.md, when it is read, then no line says the saturated states above 623.15 K or the WebAssembly, Go and Python bindings are later, and the rows list names the extra functions.
3. Given docs/wasm.md, when it is read, then it states the unit of each input and output (MPa, K, kJ/kg).
4. Given PLAN.md, README.md and docs/validation-report.json, when they are read, then they name the 15 extra functions and list what is not measured.

KEY_TAIL: SVERIF-FIX-R3-3-MODULE-DOCS-F32-RULE
TITLE: Steam SVERIF fix R3-3: module docs state the f32 rule and the spec signatures
SIZE: m
DEPENDS_ON: none
TEXT: Finding F11 of docs/sverif/report.md (statements D6.3 and D6.5). No function doc states its f32 rule ("computes in f64 and rounds once" or "uses the caller's number type"): `grep -c "rounds once\|caller's number type" src/*.rs` gives 0. The module docs of src/region1.rs, src/region4.rs and src/conductivity.rs have no signature line of the spec, and src/region3.rs and src/region4.rs do not list the extra functions. Edit doc comments only; change no code line.
Files it may change: src/*.rs (doc comments only).
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function of src/, when its doc is read, then it states one of the two f32 rules.
2. Given src/region1.rs, src/region3.rs, src/region4.rs and src/conductivity.rs, when the module doc is read, then it has the signature lines of the `signatures` key of its spec, the extra functions included.
3. Given the head, when `git diff` of src/ is compared with the base, then only doc comment lines are changed.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-4-FIXTURE-HEADER-ROUTE-T-TEXT
TITLE: Steam SVERIF fix R3-4: the fixture header says the route T values are recalled, not read
SIZE: m
DEPENDS_ON: none
TEXT: Finding F13 of docs/sverif/report.md (statement D7.9). Line 6 of tests/fixtures/values.tsv and values_f32.tsv says "t = the verification value of the release as printed", but every spec says the values are recalled by the seed author and no release was read. Change the header text in tools/oracle/gen_fixtures.py and regenerate the fixtures with the generator (no hand edit); keep the values; update tests/fixtures/MANIFEST.
Files it may change: tools/oracle/gen_fixtures.py, tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv, tests/fixtures/MANIFEST, PROVENANCE.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given line 6 of tests/fixtures/values.tsv and values_f32.tsv, when it is read, then it says the route T values are recalled by the seed author and the release was not read.
2. Given the regenerated fixtures, when the data rows are compared with the base, then no value is changed.
3. Given tests/fixtures/MANIFEST, when the gate runs its manifest step, then every fixture hash matches.

KEY_TAIL: SVERIF-FIX-R3-5-MUTANTS-RESULT-PER-MODULE
TITLE: Steam SVERIF fix R3-5: a cargo-mutants result with a bar for each module
SIZE: m
DEPENDS_ON: none
TEXT: Finding F14 of docs/sverif/report.md (statement D7.10). docs/mutants/ holds two notes (select and region3) with no stated bar; region1, region2, region4, region5, b23, surface, viscosity and conductivity have no mutants result. Run cargo-mutants per module, state the bar and record the caught and missed counts; add a test only for a missed mutant. Limits: tests only.
Files it may change: docs/mutants/*.md, tests/*.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/mutants/, when it is read, then each module of D1.1 has a result with the command, the caught and missed counts and the date.
2. Given each result, when it is read, then it states the bar and whether the module meets it.
3. Given each new test, when `cargo test --offline` runs, then it passes in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R3-6-BINDING-PANIC-AND-CGO-BITS
TITLE: Steam SVERIF fix R3-6: a test of the panic code and asserted cgo bit equality
SIZE: m
DEPENDS_ON: none
TEXT: Finding F15 of docs/sverif/report.md (statements D5.5 and D5.14). The panic path (RM_STEAM_PANIC) has no test, and the Go cgo test counts equal bits with `t.Logf` but does not assert them, on fixture rows instead of 20 fresh points. Add a test-only hook or a test of the catch_unwind wrapper for the panic code, and assert bit equality of Go pure and cgo on 20 fresh points. Limits: tests only.
Files it may change: capi/tests/*.rs, capi/tests/smoke.c, go/cgo/*_test.go, go/*_test.go, python/tests/*.py.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a panic inside a wrapped call, when the C entry point returns, then the status is RM_STEAM_PANIC and the Python binding raises PanicError.
2. Given 20 fresh points per function, when Go pure and Go cgo run them, then the test asserts equal bits for each result.
3. Given `(cd go && CGO_ENABLED=1 go test -race -count=1 ./...)`, when it runs, then it passes.
