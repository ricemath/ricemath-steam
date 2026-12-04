Implement the XLL ABI, registration, four UDFs, and Wine harness within the named paths.
Write the harness first, demonstrate its missing-XLL failure, then add implementation.
Add only the authorized provenance row, quality rule, and final gate steps.
Run focused checks and the project gate; record timings and limitations here.
Read PLAN, provenance and C API; CodeGraph index is empty, so using direct reads. All XLL toolchains are installed.
Harness written first: compilation failed on absent xll_abi.h. Added own ABI, four UDFs, registration, and authorized source/rule edits.
Focused XLL build now running; all five new files and final gate block are written. Checking cross compiler and analyzers before full gate.
GCC cross build passes. Fixed cppcheck bounded-string and const warnings; testing umbrella-header export annotations for clang include-cleaner.
Cppcheck is clean; added lifecycle tests and Excel12v adapter. Two narrow include-cleaner exceptions document MinGW size_t header handling.
Skip-path checks pass for missing compiler, target, and Wine. Gate found lint-baseline restrictions: replaced size_t uses to avoid exceptions. Wine needs a writable XDG_RUNTIME_DIR in this sandbox; retrying with /tmp.
All four signatures match base 39440691c180. Removed the last clang-tidy redundant cast; full gate has passed lint and is running Rust tests.
Rust workspace and documentation tests passed. Corrected portable harness summary format; XLL static analysis otherwise clean. Full gate continues.
Full gate passed Rust std/no_std, rustdoc, C smoke, generated-header and example checks; Go checks underway. No C signatures changed from the task base.
Gate hit a read-only external Go analyzer cache; retry uses target/cache. Wine ignores runtime overrides; testing a private mount namespace with its runtime directory bound inside target/xll, without changing host directories.
Wine loader identified missing libgcc_s_seh-1.dll from C TLS support. Linking libgcc statically fixes deployment without adding a DLL; private test namespace also needs writable device bindings.
Focused XLL gate passes: GCC -Werror, clang-tidy, cppcheck, Wine registration/UDF/lifecycle tests; 0 failures, 4 UDFs. Kept Wine prefix: XLL steps 21 s. Measuring fresh prefix next.
- 2026-12-04T13:43:21Z launcher: no commit for 60 s; 673 s elapsed. Files changed so far: AGENTS.md, PROVENANCE.md, docs/worker-notes/demand-9087b1ade1234cf38f37becaa8fc8cb2.md, excel-xll/.clang-tidy, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c, tools/gate.sh.
Fresh Wine prefix: all XLL steps pass in 30 s; kept prefix: 21 s. Both print 0 failures for 4 UDFs and GATE GREEN. Go, wasm (14673 rows), Python (153 tests), Perl (26890 tests) pass.
Commit note: Excel C API facts: public Microsoft reference, own declarations (owner decision 2026-12-04).
- 2026-12-04T13:44:52Z launcher: no commit for 60 s; 763 s elapsed. Files changed so far: AGENTS.md, PROVENANCE.md, docs/worker-notes/demand-9087b1ade1234cf38f37becaa8fc8cb2.md, excel-xll/.clang-tidy, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c, tools/gate.sh.
Excel gate extraction tests exposed a helper integration issue: use the existing have function so simulated missing tools skip XLL steps too. Corrected out-of-range mapping to VALUE per packet, with scalar range regression checks.
Final validation: complete tools/gate.sh exited 0 with last line GATE GREEN; all 19 Excel tests passed and Wine reported 0 failures for 4 UDFs. Final kept-prefix XLL steps: 10 s; fresh-prefix measurement: 30 s.
Gate execution used bwrap with writable target/xll/runtime mounted privately at /run/user/1001, writable /dev, and caches under target/cache; host services and protected paths were unchanged.
COMPLETE: five XLL files, final gate block, authorized AGENTS/provenance additions and this required record are ready; no git writes, publish or push performed.
