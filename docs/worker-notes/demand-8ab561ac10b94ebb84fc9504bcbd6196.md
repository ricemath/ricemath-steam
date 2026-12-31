I will inspect the COBOL API declarations, generated uncertain forms, and existing replay tests.
I will add the missing CALL documentation or copybook declarations using the existing generators where applicable.
I will regenerate only the COBOL gap list and run focused language and coverage checks.
The full gate is reserved for the factory by the session instructions.
Existing uncertainty examples already replay region1/2/5, saturation and conductivity propagation. Six measured-record-by-value calls need a GnuCOBOL ABI exception; plain state-pair, ionization and bulk calls need new replay coverage.
The new Rust documentation regression failed on call_batch as expected. Added explicit plain and propagation CALL signatures and six measured-struct ABI reasons; implementing bulk records and fixture-driven replay next.
Both new COBOL programs pass fixed-format syntax checking; all 40 requested names have left the generated COBOL gap file. Release C library built successfully. Next: run fixture replay and bulk ABI checks, then formatting and focused lint.
New replay passed: 448 scalar/state checks and three bulk registry/statistics cases. A sampled single-phase hs root was outside the solver's supported domain; replay now selects wet and supported vapor states explicitly. mw-test rejected --collect-only, so the Rust regression was run directly with cargo and passed.
Existing COBOL checks all passed: four-function replay, 933 missing-function checks, and uncertainty programs (6/168/184 table rows). COBOL lint and Rust clippy passed. Updating the public function page and strengthening bulk edge checks before final verification.
Public pages and bulk documentation checks passed. Added exact version checking, broadcast/null/length cases and a compile-time proof of the measured-struct ABI restriction. A new bulk edge assertion failed; isolating that assertion before the final rerun.
