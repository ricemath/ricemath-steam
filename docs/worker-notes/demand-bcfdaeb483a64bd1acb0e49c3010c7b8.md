Port surface tension and viscosity to the existing Ada generic library.
Read the repository plan and module definitions before changing Ada code.
Add fixture replay and Rust-equivalent tests first, then implement the packages.
Run focused Ada checks and the declared repository gate; keep changes within the task scope.
- 2026-12-15T08:57:48Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-bcfdaeb483a64bd1acb0e49c3010c7b8.md.
Tests written first; initial build command needs gprbuild -j2 syntax; rerunning before implementation.
Confirmed tests fail for missing surface and viscosity packages. Added both packages from Rust formulas and shared Ada helpers; next compile and replay.
Ada builds with warnings as errors. Repository gate stops in four existing workflow prerequisite tests (retired-runner check); no task files affect those checks. Running full AUnit suite now.
All 17 AUnit tests passed, including all 228 surface/viscosity fixture rows across both precisions. Added extreme-density No_Value and widened f32 neighbor checks to complete edge coverage.
Final Ada build passed with all configured checks. Changes total 425 new Ada lines plus suite registration, below the 800-line row limit; each subprogram stays below 80 lines.
Finished: final AUnit run passed 17/17 tests in 2.36 seconds, including every surface/viscosity fixture and added edge checks. Gate cannot reach GATE GREEN because four unrelated workflow prerequisite regressions fail; no gate or workflow files changed.
