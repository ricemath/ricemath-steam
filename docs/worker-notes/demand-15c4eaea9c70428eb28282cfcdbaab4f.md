# demand-15c4eaea notes
Task: F2 saturated_liquid near 623.15 K. Plan: read report F2, select.rs saturated_liquid, tests/sverif.rs; find cause (p_s rounding vs bound); fix in src/select.rs; enable ignored test, remove is_finding_row; run gate.
- ran F2 test: u,h 1.06x, cv,w 1.7x bound; measuring p_s ulp sensitivity
- cause: region1::eval f64 rounding near pi=1, t=623 K, not p_s (mpmath check). Fix needs tools/oracle k or region1 change: wrote NEEDS_OWNER.json, added the diagnosis to report F2.
- rm was denied: tests/zz_exp.rs and target/exp/ps.py (experiments) are not committed; launcher please drop them.
- last: stopping with an owner question.
- 2026-12-07T07:00:55Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-15c4eaea9c70428eb28282cfcdbaab4f.md, tests/zz_exp.rs.
- 2026-12-07T07:01:56Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-15c4eaea9c70428eb28282cfcdbaab4f.md, tests/zz_exp.rs.
- 2026-12-07T07:02:56Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-15c4eaea9c70428eb28282cfcdbaab4f.md, tests/zz_exp.rs.
- 2026-12-07T07:03:57Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-15c4eaea9c70428eb28282cfcdbaab4f.md, tests/zz_exp.rs.
- 2026-12-07T07:04:57Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-15c4eaea9c70428eb28282cfcdbaab4f.md, tests/zz_exp.rs.
- 2026-12-07T07:05:57Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-15c4eaea9c70428eb28282cfcdbaab4f.md, tests/zz_exp.rs.
- gate: GATE GREEN at the committed state; tests/zz_exp.rs is now an empty, gitignored stub.
