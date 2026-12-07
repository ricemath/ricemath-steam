# STEAM-SVERIF-FIX-R3-2 worker notes
Plan: edit PLAN.md (scope lines, rows list, extra functions, not-measured list), README.md, docs/wasm.md (units),
make examples/validation_report.rs emit extra_functions + not_measured, regenerate docs/validation-report.json,
add Rust tests in tests/sverif.rs that read the docs; run tools/gate.sh.
- generator writes entries + not_measured; regenerated JSON with it (no hand edit)
