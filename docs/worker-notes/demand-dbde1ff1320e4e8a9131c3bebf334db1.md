Implement the assigned supercritical region 3 pressure/temperature solver in the permitted file set.
Read the plan and provenance, then add Rust replay and property tests before the implementation.
Generate independent oracle data with the new generator and verify the focused tests and project gate.
Preserve protected files and record progress and any limitations here.
- 2026-12-01T16:41:16Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-dbde1ff1320e4e8a9131c3bebf334db1.md.
Added replay, release round-trip and boundary tests before implementation; generating independent O/S data and checking the expected initial test failure.
Initial focused test failed for the missing region3_pt API as required. Implemented bounded bracketing/bisection and spec; oracle generation is running.
Library clippy and the new generator ruff checks pass. The f64 oracle table is generated; waiting for the f32 table before full replay.
All four focused region3_pt tests pass in 0.14 seconds, including both oracle tables, release round trips, monotonicity and boundary checks. Regenerating with the lint-clean final generator before the full gate.
Review confirmed 175 property rows, 22 error rows and 28 monotonic steps per type; strengthened replay to require these exact counts. Protected paths will be compared with base 9415e0d.
Final oracle regeneration is still running at 60 digits; focused tests and protected-file comparisons passed. Full gate follows generation.
Final generator completed successfully; running the full project gate.
Final generator succeeded; full tools/gate.sh passed with GATE GREEN, including std/no_std Rust tests, lint, docs, fixture integrity and validation report. Protected files match base; implementation and validation complete.
