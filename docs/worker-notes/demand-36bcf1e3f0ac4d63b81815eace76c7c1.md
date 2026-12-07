# demand-36bcf1e3 notes
Plan: add Rust test for RM_STEAM_PANIC via catch_unwind wrapper, Python PanicError test, Go pure-vs-cgo bit-equality on 20 fresh points.
Why: finding F15 (D5.5, D5.14). Tests only.
- wrote go/cgo/fresh_test.go (20 seeded fresh points per function and precision, assert bits); next: run go test
