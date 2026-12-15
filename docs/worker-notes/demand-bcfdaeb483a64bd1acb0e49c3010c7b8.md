I will review the Ada surface and viscosity implementation and the repository rules.
I will reduce the reported 427 lines to the 400-line budget while preserving behavior and coverage.
I will run the focused Ada checks and the declared project gate.
The base task adds 427 lines. I found repeated test error assertions and generic-package scaffolding that can be shared without changing coverage.
The initial AUnit run passed all 17 tests. The gate still fails four prerequisite regression tests outside the Ada scope; the refactor is being checked with GNAT warnings and style checks enabled.
Shared error assertions now check kind, input name and reason for both functions. The overflow test now covers both precisions; GNAT compilation and style checks pass.
The expanded f32 overflow assertion failed: its largest density can return zero. I restored the original f64-only overflow assertion; the f32 fixture and edge coverage is unchanged.
Finished: 398 added lines including this record, all 17 AUnit tests pass, and diff whitespace checks pass. The gate stops at four existing prerequisite failures; gnatcheck is unavailable.
