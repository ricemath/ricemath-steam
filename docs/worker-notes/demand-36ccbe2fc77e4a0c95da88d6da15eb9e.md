Implement the C API input-check and stateless-thread test coverage in the two assigned test files.
Read the repository rules, core input rules, and existing replay helpers before editing.
Verify core codes, output preservation, and complete error details in both float widths.
Run the swapped-viscosity mutation check, focused tests, and the declared gate; record counts and timings here.
Read input contracts and existing C comparison helpers; added both-width argument matrix, retaining core detail/output checks and repeating all calls with null detail. Density has no finite upper bound, so only its invalid and zero cases apply.
Focused checks passed: each precision has 136 input cases / 272 C calls (~0.005 s); threads cover 2709 serial rows and 32508 concurrent calls per precision (both tests together 0.27 s). Swapping viscosity core arguments made both input tests fail and name viscosity; restored capi/src/lib.rs exactly.
After restoration, focused tests passed: replay retains 5960 rows per precision (756/799 errors), 0.299/0.293 s; input matrices 0.003841/0.005568 s; both thread tests together 0.30 s. Formatting, workspace clippy and generated-header check passed; full gate is running.
Gate passed fixture integrity, specs, rustdoc sections, format, Clippy, Rust/C/Python/shell lint stages; workspace tests are compiling. Reviewed thread ownership and full state-bit/detail comparison; no production fix was required, and the thread test has no timer or sleep.
Workspace tests, doctests, validation report comparison, and no-default-features tests passed. Gate is completing documentation and C build/smoke stages; implementation remains tests only, within the 400-line limit.
