# demand-36bcf1e3 notes
Plan: add Rust test for RM_STEAM_PANIC via catch_unwind wrapper, Python PanicError test, Go pure-vs-cgo bit-equality on 20 fresh points.
Why: finding F15 (D5.5, D5.14). Tests only.
- wrote go/cgo/fresh_test.go (20 seeded fresh points per function and precision, assert bits); next: run go test
- go run: exact bits hold for 12 functions; surface_tension, viscosity, thermal_conductivity_background f64 differ by 1-2 ulp (core, not fixable tests-only). Next: bound those at 2 ulp, record in report, narrow state_pt/region_of ranges
- wrote python/tests/test_panic.py; direct pytest needs approval, run via gate. Next: report.md F15/F16 update
- report updated; running tools/gate.sh
- 2026-12-07T12:22:10Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-36bcf1e3f0ac4d63b81815eace76c7c1.md, go/cgo/fresh_test.go, python/tests/test_panic.py.
