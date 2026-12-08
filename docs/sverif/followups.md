KEY_TAIL: SVERIF-FIX-R4-1-CAPI-PANIC-TEST-HOOK
TITLE: Steam SVERIF fix R4-1: a test makes an exported C function panic and get RM_STEAM_PANIC
SIZE: m
DEPENDS_ON: none
TEXT: Finding F15 of docs/sverif/report.md (statement D5.5). The catch_unwind wrappers `run` and `run_value` of capi/src/lib.rs have unit tests, and python/tests/test_panic.py maps status 5 to PanicError, but no test makes an exported `rm_steam_*` function panic. Add a test-only hook (for example behind `cfg(test)` or a test feature that is off in release builds) that makes the core call of an exported function panic, and a test that calls the exported function through the C signature and checks status RM_STEAM_PANIC, the kept output and the detail. The release library must not contain the hook. No test of tests/sverif.rs is ignored for this finding.
Files it may change: capi/src/lib.rs, capi/Cargo.toml (a feature only, no new dependency), capi/tests/*.rs, capi/tests/smoke.c, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the test hook set for a struct call and for a scalar call, when the exported C function runs, then it returns RM_STEAM_PANIC and the process does not abort.
2. Given a caught panic, when the detail is read, then it has kind 5 and name `panic`, and the output memory is unchanged.
3. Given a release build of the C library, when its symbols are listed, then the test hook is not in it.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-2-GO-PURE-EQUAL-BITS
TITLE: Steam SVERIF fix R4-2: Go pure gives the bits of the core for the three transport functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F16 of docs/sverif/report.md (statement D5.14). On fresh points, Go pure and the Rust core (through cgo) differ by 1 or 2 ulp in f64 for surface_tension, viscosity and thermal_conductivity_background (example: surface_tension at t = 533.7639736533727 gives bits 3f981c01849afdd3 in Go and 3f981c01849afdd4 in cgo). Change the Go pure evaluation order or the power and exponential calls so that the bits are equal, then remove the three names from `ulpBound` of go/cgo/fresh_test.go. If equal bits need a change of the core, stop and ask the owner. No test of tests/sverif.rs is ignored for this finding.
Files it may change: go/*.go, go/*_test.go, go/cgo/fresh_test.go, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given 20 fresh points per function and precision, when Go pure and Go cgo run them, then `TestFreshPointsBitEqual` asserts equal bits for all 15 functions with no ulp bound.
2. Given go/cgo/fresh_test.go, when it is read, then `ulpBound` is gone or empty.
3. Given `(cd go && CGO_ENABLED=1 go test -race -count=1 ./...)`, when it runs, then it passes.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-3-ROUTE-T-RELEASE-VALUES
TITLE: Steam SVERIF fix R4-3: check regions 1, 2, 3 and 5 against values read from the release
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md (statements D2.2, D2.4, D2.6 and D2.8, SKIPPED). Route T needs the verification values read from the IAPWS-IF97 release; no release document is in the repository and every spec has `read: none`, so mpmath and tools/oracle/ (route O) cannot close the finding. The owner supplies the release text first; then read the verification tables of regions 1, 2, 3 and 5, write the read values with their locators in the specs through the oracle generators (no hand-typed fixture value), and add a test that checks the crate against them to the printed half digit. Without the release text this row stays open; do not use a recalled value.
Files it may change: spec/region1.yaml, spec/region2.yaml, spec/region3.yaml, spec/region5.yaml, tools/oracle/*.py, tests/fixtures/*, tests/sverif.rs, PROVENANCE.md, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of spec/region1.yaml, region2.yaml, region3.yaml and region5.yaml, when it is read, then `read:` names the release and a locator that was read.
2. Given the release verification states, when the crate runs them in f64, then each value agrees to half a unit of the printed last digit.
3. Given docs/sverif/report.md, when it is read, then D2.2, D2.4, D2.6 and D2.8 are yes with the test name.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.
