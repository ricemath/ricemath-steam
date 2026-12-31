I will inspect the COBOL API declarations, generated uncertain forms, and existing replay tests.
I will add the missing CALL documentation or copybook declarations using the existing generators where applicable.
I will regenerate only the COBOL gap list and run focused language and coverage checks.
The full gate is reserved for the factory by the session instructions.
Existing uncertainty examples already replay region1/2/5, saturation and conductivity propagation. Six measured-record-by-value calls need a GnuCOBOL ABI exception; plain state-pair, ionization and bulk calls need new replay coverage.
The new Rust documentation regression failed on call_batch as expected. Added explicit plain and propagation CALL signatures and six measured-struct ABI reasons; implementing bulk records and fixture-driven replay next.
