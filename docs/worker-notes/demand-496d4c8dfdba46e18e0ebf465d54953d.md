Review the existing batch API changes and the repository rules.
Reduce the counted implementation and test changes to the 400-line budget.
Preserve scalar bit identity and length-error coverage, then run the gate.
Batch parity tests pass; the documentation check found a duplicate heading introduced during shortening. Fixing it while removing repeated contracts and report dispatch.
Removed the duplicate batch dispatcher from the scalar validation-report generator; tests/batch.rs still replays O/T/P fixtures and verifies lane parity. Shared documentation and test setup reduce duplication.
Focused batch and documentation tests pass. The full gate is running; the unchanged scalar validation report is restored and the counted diff is being checked against 400 lines.
The task diff is below 400 added lines. The gate stopped in prerequisite regression tests before compiling; investigating the command environment, then rerunning.
Prerequisite failures came from the injected grep shim; rerunning the declared gate with system grep and a writable Wine runtime directory, without changing the gate.
System grep resolves all 63 prerequisite tests; clippy, specs, pages and function documentation checks pass. Batch tests retain all fixture, size, invalid-lane and length-error cases.
Rust core and C library suites pass, including batch parity in 0.48 seconds. Final gate stages are still running; the diff is 393 added lines including notes.
The validation report matches, no_std host tests pass, and the microcontroller build passes. Waiting for the remaining binding and XLL checks.
Gate reached Go lint and hit a read-only staticcheck cache. Rerunning with writable checkout-local caches; no gate changes.
