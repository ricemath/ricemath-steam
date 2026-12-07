# Worker notes: demand-eda36de9eced40f49e8baa7ffd72efa2

Task: deconflict docs/sverif/report.md (merge of origin/dev-001 into the fixture-provenance-versions branch).
Plan: read each conflict hunk, keep both sides' intent (branch provenance/version rows plus base additions), remove markers.
Then check that no marker is left and that the gate's doc checks still pass.

- Started: located conflict markers in docs/sverif/report.md.
- 2026-12-07T10:34:01Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/worker-notes/demand-eda36de9eced40f49e8baa7ffd72efa2.md, python/tests/test_part2.py, src/region4.rs, tests/region4.rs, tests/sverif.rs, wasm/tests/replay.mjs.
- 2026-12-07T10:35:01Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/worker-notes/demand-eda36de9eced40f49e8baa7ffd72efa2.md, python/tests/test_part2.py, src/region4.rs, tests/region4.rs, tests/sverif.rs, wasm/tests/replay.mjs.
- Resolved the one hunk (report.md, Findings): kept the base's "F5 and F6 (fix R2-1): closed" line and the branch's F7 line with its R2-2 closure text. No marker is left in the tree.
- Ran tools/gate.sh: GATE GREEN. Done; the launcher commits.
