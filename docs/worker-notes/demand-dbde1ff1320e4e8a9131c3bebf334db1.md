Review the existing region 3 pressure-temperature changes and the repository plan.
Reduce the row to at most 400 added lines by reusing existing oracle helpers.
Keep generated data and numerical coverage, then run focused Rust tests and the full gate.
Focused region3_pt tests pass (4 tests, 0.15 s). The finding counts 414 generated data lines despite the explicit tests/data exclusion; checking the full gate and original diff before owner resolution.
Full gate ended GATE GREEN, including clippy, Python lint, all Rust tests, no_std tests, docs and microcontroller build. Protected files equal the task base.
Final: confirmed 769 = 355 non-data + 414 generated-data lines; no code reduction can meet a 400 total-line check with the required tables. Recorded the conflicting budget interpretations in NEEDS_OWNER.json; implementation and generated data preserved.
