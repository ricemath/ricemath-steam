Implement the Ada fixture reader, float helpers, and replay support.
Read the plan and existing Rust and Go helpers before choosing interfaces.
Write failing Ada tests first, then implement within ada/.
Run focused tests and the declared project gate; record results here.
Confirmed TSV schema, Rust O/T/P checks, and Go row loader; Ada tools and AUnit are installed. The current gate has no Ada step, so run the harness directly as well.
Added failing AUnit checks first, then wrote the tagged-number TSV reader, O/T/P replay, and generic float helpers. First build found one Ada style rule; fixed it and rerun focused checks.
Focused replay guards now pass. Corrected the conversion assertion: Ada static universal-real folding differs from a stored Float. The full gate fails four existing workflow prerequisite tests before Ada checks.
Expanded guards to cover wrong release values, argument names, error kinds, empty replay, state field selection, monotonic direction and independent groups. Keep changes confined to Ada and the required notes.
The monotonic test exposed a test setup error: only the first row changed direction, so the second still checked increasing order. Use reversed values with exact oracle matches to isolate route P.
Added f32-specific replay bounds and argument rounding, tie-to-even conversion checks, and elementary-function identities over all positive valid fixture inputs using each row tolerance.
All 10 prior AUnit checks pass, including both numeric types and f32 replay; Go fixture tests also pass. Add malformed-header and required-number diagnostics before final validation.
Final checks: fixture MANIFEST unchanged; reader documents numeric tags and replay callback usage. Full gate still exits 1 in four workflow prerequisite regression tests, with no Ada step present in the existing gate.
Fixed the last edge-test harness issue: Ada declaration exceptions must be caught in an enclosing block. Added passing and failing checks for decreasing monotonic groups. Final AUnit run follows.
Finished: all 11 AUnit tests pass in 1.15 seconds; Go fixture tests pass; all 5 MANIFEST entries match; whitespace check passes. The unchanged project gate stops at four existing workflow prerequisite failures, so GATE GREEN was not reached.
