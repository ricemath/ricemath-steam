# Worker notes: STEAM-SVERIF-FIX-R2-3

Plan: extend tools/sverif/fresh_points.py with 10 mpmath points for each extra function of D2.14-D2.20
and the D2.24 critical anchors, regenerate tests/sverif/generated/fresh_points.tsv, add Rust tests in
tests/sverif.rs (f64 and f32, k eps bound from the data file; inverse bracket check), update the report table.

- start: reading generator, tests and report.
- generator: coefficient, inverse, wet and critical rows added; 575 rows; two KeyErrors in wet_k fixed.
- cargo test --test sverif: 37 passed, 2 ignored (F5, F6). Next: report table, then tools/gate.sh.
- 2026-12-07T09:51:57Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-f4e1ee50c4c34e9282ba1fa45ea990f5.md.
