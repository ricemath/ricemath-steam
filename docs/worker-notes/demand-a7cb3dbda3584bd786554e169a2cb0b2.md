I will resolve the retained PLAN.md merge conflict while preserving both sides' scope.
I will correct the reported generator type annotations and precision setup without changing reference values.
I will preserve the required per-language documentation entries and run focused Rust tests and the project gate.
Verified PLAN.md already preserves both merged additions without conflict markers; changed only oracle typing and precision-header reporting to resolve the post-check findings.
All eight conductivity tests passed. Concrete mpmath annotations expose missing operator stubs, so removed only those annotations, matching other numeric oracle helpers; gate is running.
Gate prerequisite tests found the environment grep shim rather than real grep; rerunning with /usr/bin first in PATH, without changing the gate. Testing the concrete mpf class import used by mpmath's implementation.
Pyright, vulture and ruff now pass: the generator uses the concrete _mpf annotation with explicit mpmath division/power operations. In-memory regeneration confirmed the precision header and all reference rows are unchanged. The gate passed prerequisites with real grep and is progressing through the existing test suites.
Gate passed Rust suites, no_std, documentation, C, and Java checks; Go staticcheck could not write its default cache under the read-only home. Rerunning with XDG_CACHE_HOME inside target/ so cache writes stay in the checkout.
Confirmed the retained PDF SHA256 matches PROVENANCE.md and the source row records attribution permission and direct equation/table citations. No language-page entry or reference file was removed or changed. Gate is continuing with cross-platform checks.
Go staticcheck and golangci-lint now report zero issues, and race tests pass with the writable cache. Awaiting the remaining language and cross-build gate checks; implementation and generator verification are complete.
WebAssembly replay (14673 rows), Python ctypes/PyO3/wheel checks, and Perl checks passed. Gate is running R fixture replay before MATLAB, Excel and XLL; no further code changes are needed.
R passed 14761 checks with no failures, warnings or skips. MATLAB replay passed 14673 rows with zero differences; the gate has reached Excel and XLL.
Gate reached Excel tests, but placing /usr/bin first selected Node 22 built without TypeScript support. Checking the original runtime and will preserve it while overriding only grep in an ignored target/ tool folder.
Confirmed /usr/local/bin/node reports TypeScript stripping support, whereas /usr/bin/node does not. Restarted the unchanged full gate with only grep overridden and the writable cache retained.
Final full gate rerun continues to pass Rust, SIMD and ARM checks with the correct Node path preserved. No source changes since the successful generator lint and reference verification.
Preserving the original PATH exposed another environment shim: Go standalone packaging received invalid tar output. Final rerun uses real system tools plus the confirmed TypeScript-capable Node explicitly, with no gate edits.
With system tools and TypeScript-capable Node selected, the gate again passes Rust/no_std, C, Java, and Go lint/race checks. Continuing the final full validation; no additional source edits.
- 2026-12-22T23:32:41Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, PROVENANCE.md, README.md, docs/c-api.md, docs/excel.md, docs/expansion/x53-region-2-metastable-vapor.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/sources/iapws-if97-rev.pdf, docs/sources/iapws-r8-97-dielectric.pdf.
Final gate passed Go standalone packaging, wasm replay, Python wheels, and Perl's 27331 checks. R replay is progressing again; required language-page additions remain intact.
R final replay passed all 14761 checks with no failures, warnings or skips. Awaiting MATLAB, Excel and XLL completion using the verified TypeScript-capable Node.
Final MATLAB replay passed 14673 rows with zero differences; all 21 Excel tests pass with the correct Node runtime. Gate is completing XLL cross-build, lint and Wine harness checks.
Finished: full tools/gate.sh exited 0 with last line GATE GREEN, including XLL harness with zero failures. Pyright/vulture/ruff pass, all eight focused conductivity tests pass, regenerated reference rows are unchanged, and PLAN.md contains no conflict markers.
