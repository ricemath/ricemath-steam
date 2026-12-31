I will repair the retained workflow-test packaging failure and preserve the declared task scope.
I will compare Cargo.toml with the declared base and avoid manifest changes.
I will check the existing workflow implementation and run focused Rust and package checks.
The full gate is reserved for the factory under the session instructions.
Confirmed the archive includes workflow and Fortran tests but excludes their helper; restored the base manifest and moved the shared implementation to included test support.
Package guard review: Fortran tests now skip only when the folder is absent, and fail for missing files within an existing folder; focused tests are running.
Focused workflow tests (5) and Fortran tests (3) passed. mw-test cannot dispatch Rust tests here (--collect-only reaches cargo), so checks use direct cargo commands. Preparing the isolated archive check.
The first unpacked check was inside the source workspace and Cargo rejected the nested package; rerunning in an isolated temporary directory. Added a regression test for installation after use.
The unpacked archive compiles and passes both affected suites without repository folders or optional programs. Missing-gfortran skip and strict-gate failure were both verified with an empty PATH.
All seven suites importing the helper passed with RICEMATH_REPO_TESTS=1; focused Clippy and cargo fmt checks passed. The complete unpacked-crate test step is now running with the restricted program PATH.
The isolated archive has compiled every packaged test target and is running its full test set; no missing-helper error remains. Cargo.toml and whitespace checks match the declared base requirements.
Completed: all unpacked-crate tests and 137 doctests passed with restricted PATH; seven affected repository suites, Clippy, formatting, parts and base-manifest checks passed. Full gate is deferred to the factory as instructed.
