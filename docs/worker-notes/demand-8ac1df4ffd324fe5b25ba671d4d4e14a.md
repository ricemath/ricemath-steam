Task STEAM-UNCERTAIN-REST-2: inspect bulk dispatch functions and their number-form marks.
Add the requested Rust marks test first and verify it detects unfinished reasons.
Resolve both marks using the task's permitted uncertainty cases, regenerate indexes, and run focused checks.
The whole gate is reserved for factory merge tests under the session instructions.
Inspected both dispatchers: each accepts arbitrary-length columns and applies the selected nonlinear formula; the task permits the caller Monte Carlo reason for this shape. Added the marks regression test before changing either reason.
The new marks test failed on call_batch as expected (2 parser edge cases passed). mw-test supplied an unsupported --collect-only flag to cargo, so focused cargo tests are used directly. Replaced only the uncertainty reason in both rows and regenerated the module and joined indexes.
Focused Rust verification passed: 98 tests across uncertain_marks_2, number_forms, bulk, bulk_statistics, readme_for_users and sverif. Complete number-forms generation check passed; running focused clippy, no_std marks tests and lint-standard checks next.
Final validation: 98 focused tests and 3 no-default-features marks tests passed; focused clippy, bibliography, lint standard and its self-test passed. Corrected rustfmt wrapping and rechecked formatting and generation. Both functions use the permitted caller Monte Carlo reason; no public API or numeric code changed. Whole gate remains assigned to the factory.
