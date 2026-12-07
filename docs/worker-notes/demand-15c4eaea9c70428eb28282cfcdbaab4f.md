# demand-15c4eaea notes
Task: F2 saturated_liquid near 623.15 K. Plan: read report F2, select.rs saturated_liquid, tests/sverif.rs; find cause (p_s rounding vs bound); fix in src/select.rs; enable ignored test, remove is_finding_row; run gate.
- ran F2 test: u,h 1.06x, cv,w 1.7x bound; measuring p_s ulp sensitivity
