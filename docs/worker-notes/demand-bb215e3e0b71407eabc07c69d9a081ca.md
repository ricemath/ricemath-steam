Review the existing XLL documentation change and the reported 489-line budget failure.
Reduce the change to the 400-line budget while preserving the documented functions and harness checks.
Run the focused document harness and project gate; leave the result on disk for the launcher.
Found copied replay code in harness.c; restored the existing replay.c include and reused invoke for document examples to remove duplication.
Gate exposed the fixed one-exception lint baseline: two C includes would require a forbidden baseline edit. Retained the established single include and shortened prose paragraphs plus reused invoke instead.
Kept the required single include exception, reused invoke, and removed redundant build prose; checking total diff size and rerunning compiler/lints and gate.
Compiler and cppcheck pass; gate passed Rust and C checks, then hit a read-only staticcheck cache. Rerun with a writable temporary cache; Windows GNU target is unavailable for Wine execution.
Final source checks preserve every UDF and the four example lines; README differs only by its XLL bullet. Gate is rebuilding the Go cache in /tmp; corrected a clang-tidy declaration warning.
- 2026-12-04T16:19:48Z launcher: no commit for 60 s; 365 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/worker-notes/demand-bb215e3e0b71407eabc07c69d9a081ca.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
Final clang-tidy passes; Go lint, race tests and benchmarks pass. Waiting for the gate cross builds using the fresh temporary cache; added-line total remains below 400.
- 2026-12-04T16:21:49Z launcher: no commit for 60 s; 486 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/worker-notes/demand-bb215e3e0b71407eabc07c69d9a081ca.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
Gate passed Go cross builds, WebAssembly, Python and Perl; MATLAB/Octave tests are running, with no source failures. XLL Wine execution will be skipped for the absent Rust Windows target.
Finished: gate exits 0 with GATE GREEN using temporary caches; standalone mingw compile, clang-tidy and cppcheck pass. Wine document/replay tests require the missing Windows GNU Rust target; final changes stay under 400 added lines.
