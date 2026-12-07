# Worker notes: STEAM-SVERIF-FIX-R2-5 (binding errors and bits)

Plan: read docs/sverif/report.md F3 and D5.1-D5.20; run the binding replay tests (capi, go, go/cgo, wasm, python);
record command and output per statement in the report as yes/no with evidence; add a replay case only where a
statement has none. Tests and report only. Keep tools/gate.sh GATE GREEN.

- start: notes written, reading report.
- read tests: C (replay.rs, smoke.c), Go (steam_test, replay_test), cgo (TestAgreement, TestConcurrentCalls) cover kinds;
  gaps: Python had no test for codes 3-7 / NULL out; wasm had none for error kind names, bad calls, version.
- added python/tests/test_part2.py cases (codes 3-7, NULL out) and a wasm/tests/replay.mjs block. Gate running.
- gate 1: GATE GREEN (python 160 passed, wasm replay 14673 rows). Added capi version test (passes); report rows
  D5.1-D5.20 written: 18 yes, D5.5 no (panic path untested), D5.14 no (cgo/Go bits not asserted). Rerunning gate.
- gate 2 failed on cargo fmt (assert! line in capi/tests/replay.rs); reformatted, gate 3 running.
- last: gate 3 exit 0, last line GATE GREEN (wasm replay 14673 rows, python 160 passed, C version test ok). Done.
- 2026-12-07T10:06:53Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-82daebd3c0ec498e84f87f0dafc53d3f.md, python/tests/test_part2.py, wasm/tests/replay.mjs.
- 2026-12-07T10:09:24Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/worker-notes/demand-82daebd3c0ec498e84f87f0dafc53d3f.md, python/tests/test_part2.py, wasm/tests/replay.mjs.
