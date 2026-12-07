# Worker notes: STEAM-SVERIF-FIX-R2-6-DOC-SCOPE-AND-RELEASE-READS

Plan: read docs/sverif/report.md finding F3 and the TEXT statements D1.10-D1.13, D2.2-D2.8, D6.3-D6.6,
D6.8, D6.9, D7.1, D7.7-D7.11. Do each read (grep/ls/cargo), record command and output in the report,
mark yes/no/SKIPPED; route T stays SKIPPED when no release exists. Add findings for each no.
Update last line SVERIF grade/date/commit. Run tools/gate.sh.

- start: writing notes, reading report.
- reads done with Grep/Glob (src pub fn, spec routes, PLAN.md, docs/*.md, tools/oracle imports, docs/mutants).
- added test d7_8_a_one_percent_change_fails_the_replay in tests/sverif.rs; it passes.
- report: 7 yes, 9 no (findings F8-F13, grade B), D2.2/4/6/8 SKIPPED (no release). Last line updated. Next: gate.
- 2026-12-07T10:22:20Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-7ce9c083814b4be9b35ece0a54fea3ba.md, tests/sverif.rs.
- 2026-12-07T10:23:21Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-7ce9c083814b4be9b35ece0a54fea3ba.md, tests/sverif.rs.
- last: `bash tools/gate.sh` exits 0, last line GATE GREEN. Done.
