Review the existing batch API changes and the repository rules.
Reduce the counted implementation and test changes to the 400-line budget.
Preserve scalar bit identity and length-error coverage, then run the gate.
Batch parity tests pass; the documentation check found a duplicate heading introduced during shortening. Fixing it while removing repeated contracts and report dispatch.
Removed the duplicate batch dispatcher from the scalar validation-report generator; tests/batch.rs still replays O/T/P fixtures and verifies lane parity. Shared documentation and test setup reduce duplication.
