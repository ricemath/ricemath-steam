Continue the retained SIMD implementation and resolve the reported batch doctest failure.
Read repository rules and inspect the batch kernel documentation and dispatch tests.
Make the smallest correction that preserves scalar and AVX2 acceptance criteria.
Run focused tests, then tools/gate.sh and record the result.
Reproduced the SIMD doctest failure: dispatch returns avx2 but the example required scalar. Updated the example to accept either documented kernel name; exact selection remains covered by tests/batch.rs.
