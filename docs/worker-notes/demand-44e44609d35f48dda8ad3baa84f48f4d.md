# demand-44e44609 notes

Plan: fix F5 (vaporization_enthalpy f32 = f64 rounded once) in src/region4.rs, fix/handle F6 slope near critical point, un-ignore f5/f6 tests in tests/sverif.rs, remove is_slope_finding_row and vaporization_enthalpy filter, keep gate green.
- F5: vaporization_enthalpy now evaluates both regions in f64, rounds once
- F6: error is ~20 eps from f64 coefficient rounding + ~15-30 eps arithmetic; plan: double-double slope with exact decimal coefficients
- F6 fixed via double-double slope; tests un-ignored, exceptions removed; running gate
- report.md updated; waiting for gate
- 2026-12-07T09:51:51Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T09:52:52Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T09:53:53Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T09:54:59Z launcher: no commit for 64 s; 368 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T09:56:06Z launcher: no commit for 63 s; 436 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T09:57:07Z launcher: no commit for 60 s; 497 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T09:58:09Z launcher: no commit for 60 s; 558 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T09:59:12Z launcher: no commit for 60 s; 621 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T10:00:13Z launcher: no commit for 60 s; 683 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- gate failed: python/tests/test_part1.py pins old slope bits at 300/373 K (out of scope); dd path now only above 595 K
- 2026-12-07T10:02:15Z launcher: no commit for 61 s; 805 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T10:03:17Z launcher: no commit for 60 s; 866 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T10:04:17Z launcher: no commit for 60 s; 927 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T10:05:20Z launcher: no commit for 61 s; 989 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T10:06:21Z launcher: no commit for 60 s; 1050 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T10:07:24Z launcher: no commit for 62 s; 1113 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T10:08:32Z launcher: no commit for 65 s; 1181 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
- 2026-12-07T10:09:32Z launcher: no commit for 60 s; 1241 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-44e44609d35f48dda8ad3baa84f48f4d.md, src/region4.rs, tests/sverif.rs.
