I will resolve the retained Excel page wording failure against the repository's canonical function descriptions.
I will inspect the existing implementation and the focused page and Excel gate checks before making a narrow fix.
I will preserve the eleven-function coverage work and verify the affected checks without running the full gate.
Reproduced check_pages failure for thermal_conductivity; added its canonical plain-words paragraph and removed stale unavailable-function entries. Next: focused page checks and Excel replay tests.
Page checker and self-test now pass; language checker passes with no gap-list changes. Preserved the existing change-log entry, corrected the stale conductivity uncertainty paragraph, and am building the local wasm artifact for Excel replay tests.
Built the wasm module successfully. The page checker, its self-test and the language checker pass. mw-test cannot select a Python checker (zero tests); reran it with the Rust language_parity test file and started the Excel Node replay suite directly.
