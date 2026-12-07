# Worker notes: STEAM-SVERIF-FIX-R2-3

Plan: extend tools/sverif/fresh_points.py with 10 mpmath points for each extra function of D2.14-D2.20
and the D2.24 critical anchors, regenerate tests/sverif/generated/fresh_points.tsv, add Rust tests in
tests/sverif.rs (f64 and f32, k eps bound from the data file; inverse bracket check), update the report table.

- start: reading generator, tests and report.
