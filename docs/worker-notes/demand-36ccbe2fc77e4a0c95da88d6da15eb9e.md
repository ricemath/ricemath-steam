Implement the C API input-check and stateless-thread test coverage in the two assigned test files.
Read the repository rules, core input rules, and existing replay helpers before editing.
Verify core codes, output preservation, and complete error details in both float widths.
Run the swapped-viscosity mutation check, focused tests, and the declared gate; record counts and timings here.
Read input contracts and existing C comparison helpers; added both-width argument matrix, retaining core detail/output checks and repeating all calls with null detail. Density has no finite upper bound, so only its invalid and zero cases apply.
Focused checks passed: each precision has 136 input cases / 272 C calls (~0.005 s); threads cover 2709 serial rows and 32508 concurrent calls per precision (both tests together 0.27 s). Swapping viscosity core arguments made both input tests fail and name viscosity; restored capi/src/lib.rs exactly.
