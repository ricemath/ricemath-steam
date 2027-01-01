Repair the reported pyright argument errors in the uncertainty generator.
Read the repository plan and rules; retain the existing implementation and generated outputs.
Check the generator and run focused uncertainty tests and relevant lint checks.
The full project gate is reserved for the factory by the session instructions.
Made the generator arguments explicit and separated raw TSV text from parsed lists; pyright reports zero errors, Ruff passes, and generated files are current. Next: focused Rust tests.
The mw-test wrapper selected no Rust tests and failed on unsupported --collect-only; direct offline Cargo focused tests are running instead. Spec and bibliography checks pass; scalar Monte Carlo tests pass.
Finished: pyright zero errors; Ruff check/format and generator --check pass. Cargo passes 6 scalar and 11 state tests in both default and no-default-features modes, 4 numeric-slope tests, and 14 uncertainty documentation examples. Specs, bibliography, and diff checks pass. Full gate remains for factory; no generated output or plain function changed.
