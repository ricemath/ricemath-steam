Start: resolve merge conflicts in CHANGELOG.md and docs/pages/functions.md, then check JS/Excel work.
Conflicts resolved (kept both sides). JS/Excel appear present on base; verifying.
Restored wasm/excel files from commit parent fdcdb291 (finished work). Next: run wasm cargo test + node tests.
Fixed replay.mjs (skip >=34, covered by pairs.mjs), README Method lines, gate pairs.mjs step. Next: excel tests, check_pages
Added excel/tests/pairs.test.ts, fixed addin count 80, replay exemptions. wasm+excel tests pass.
