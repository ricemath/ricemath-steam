Implement the eleven assigned Ada language gaps using existing C bindings and replay data.
Read the repository and Ada rules, then add focused Ada tests before implementation.
Regenerate only the Ada gap list and run the relevant checks; the full gate is reserved for the factory.
Found existing native ionization names and tests; steam_state is a distinct whole-state C record, so it needs a binding.
Add an optional C ABI package for bulk/registry/whole-state calls, keeping native generic packages independent.
The new C API test failed as expected before its package existed. Added exact C record layouts and imports, with pointer lifetime and size contracts.
- 2027-01-01T01:06:24Z launcher: no commit for 60 s; 217 s elapsed. Files changed so far: ada/src/ricemath_steam-c_api.ads, ada/tests/c_api_replay.adb, ada/tests/c_api_tests.gpr, docs/language-coverage.md, docs/worker-notes/demand-ecec0a31c3fc418daf6ae12ab322e5ce.md.
Added oracle-grid batch replay, chunk summary/statistics merges, distributions, broadcast/setup failure cases and whole-state replay. Fixing strict Ada compilation before running them.
Focused compilation passes; replay reached an expected-status mismatch for the out-of-range temperature. mw-test does not support Ada files here, so use the Ada build and runner directly.
Language parity check and self-test pass; the Ada gap list loses exactly the eleven assigned names. Batch replay and statistics checks pass; constraining whole-state replay to its documented temperature range.
The replay now passes in 5 ms. Added optional API documentation and its own gate part; next run native tests, Ada lint and repository parity tests.
Full Ada lint and focused Rust parity/uncertainty coverage checks are running. The optional C binding leaves the native build project unchanged.
Focused Rust tests passed (6 language-parity and 3 Ada uncertainty coverage); bulk-document checks pass. Extending replay checks for null statistics and whole-state fields while the native suite finishes compiling.
The native Ada test build completed. Running its AUnit suite and the new gate part; final checks will confirm only assigned gaps changed and no whitespace issues remain.
All 32 native AUnit tests passed in 6.8 seconds. The optional API gate step passed, exports match, and the base comparison confirms exactly eleven removals with no new gap.
Complete: eight optional C bindings and three existing Ada name mappings, documentation, generated gap update, and focused gate part are written. Full Ada lint passed; 32 native tests, nine Rust tests and the new replay pass. Whole gate is reserved for the factory as instructed.
