I will select fixed-arithmetic scalar functions for a Rust-only batch API.
I will write tests first for lane parity, invalid inputs, and length errors.
I will keep scalar operation order and use stack chunks without allocation.
I will update specifications and required user pages, then run the project gate.
Selected B23 and saturation inverse pairs; tests first failed on absent exports. Added four APIs and a 64-lane stack kernel; focused fixture tests now run. Next: specifications, user pages, and gate.
Focused tests passed; user pages and scalar specification extensions are written. Added generated validation-report parity evidence; running strict lint and the full gate.
Commit-message selection rationale: choose b23_pressure (quadratic), b23_temperature (square-root inverse), saturation_pressure (fixed quadratic/root sequence), saturation_temperature (fixed inverse/root sequence). These four unary scalar outputs keep this first batch API compact.
Candidate exclusions: region1 has a suitable polynomial kernel, but its multi-field State output is deferred to keep four simple unary APIs; region2, region3, region5 and region5_thermal_coefficients add derivative tables, logarithms and multi-field outputs, so defer their larger kernels from this four-function API.
Candidate exclusions: surface_tension uses fractional pow; viscosity and thermal_conductivity_background use exp. They are excluded by the transcendental-work rule.
Candidate exclusions: region3_pt, saturated_liquid_region3, saturated_vapor_region3, region5_ph, region5_ps, state_ph and state_ps use iterative solves with early stops. Exclude these searches.
Candidate exclusions: region_of, state_pt, saturated_liquid, saturated_vapor and thermal_coefficients_pt dispatch by region or phase. quality_ph, quality_ps and wet_properties_px compose saturation states and phase checks. Defer these branching/composite APIs rather than introduce more than four functions.
Candidate exclusions: saturation_pressure_slope and saturation_temperature_slope select precision paths and use double-double arithmetic with fused operations; exclude them from fixed-operation SIMD candidates. vaporization_enthalpy composes two region states and their logarithmic/table calculations, so defer this larger composite kernel.
Strict Clippy and fixture/spec/page checks pass. The full gate's prerequisite tests saw false runner matches through the environment grep shim; rerunning with system utilities first in PATH, without changing checks.
Using system grep fixed all 63 gate prerequisite tests. Repository tests found the README requires complete labeled sections for every root export; expanded the five new sections to meet that contract. Batch tests now compare native f32/f64 to_bits.
The updated README acceptance tests and both native-bit batch tests pass. The no_std microcontroller build passed. Restarted the unmodified full gate with system utilities; no dependencies, scalar formulas, fixtures, or unsafe code changed.
All focused batch and documentation tests pass after the README expansion. Full gate now passes prerequisites, specs, pages, Rust documentation rules and strict workspace Clippy; continuing through language checks.
The full core Rust suite, including all 60 verification tests and the new batch tests, passes. C API unit and release-workflow tests also pass; the gate is still running its existing binding checks.
The gate passed Rust tests in both modes, all doctests, the regenerated-report comparison, documentation build, embedded builds and C smoke tests. The validation-report generator's four tests passed separately. Continuing the unchanged binding checks.
Gate reached Go static analysis, then staticcheck could not write its default cache outside the writable checkout. Rerunning with XDG_CACHE_HOME under target; no code or gate changes are needed for this sandbox constraint.
Continuing the full gate with system utilities and a checkout-local cache; the batch code and all documentation remain unchanged after their passing checks.
The repeated gate run continues to pass all completed Rust and C checks; waiting for the binding and platform checks to finish with writable caches.
Go staticcheck and golangci-lint now pass with the writable XDG cache. The gate is running race tests and cross-platform checks; all completed batch-related checks pass.
Go race tests passed. Waiting for the existing cross-platform and remaining binding steps; no further implementation changes are planned.
Go cross builds and standalone module tests passed. WebAssembly builds and type checks pass; the gate is checking binding replay and package examples.
WebAssembly replay passed all 14673 rows with equal bits, and its README checks passed. Python ctypes passed 186 tests (3 existing skips). The gate is building and checking the pyo3 package.
PyO3 lint/build and all 13 feature tests passed. Waiting for the wheel and remaining platform checks; the four batch APIs, tests, and specifications are complete on disk.
The wheel built, installed, and passed all 10 wheel tests. Perl syntax, documentation, lint, and formatting checks passed; remaining gate steps are running.
All 27220 Perl checks passed. MATLAB generated-file, style, lint, metric and C gateway checks pass; Octave tests are running. No code changes since the focused tests passed.
Octave initial tests and package installation passed; waiting for the remaining MATLAB/platform checks in the full gate.
MATLAB replay passed all 14673 rows with zero differences. Excel lint/type/manifest checks pass, but the system Node selected to avoid the grep shim lacks TypeScript support. Checking the original Node executable before the final gate rerun.
The original /usr/local/bin/node reports TypeScript stripping support; /usr/bin/node reports none. Final gate uses /usr/local/bin before system utilities, and the checkout-local XDG cache, preserving the intended Node and real grep.
Confirmed the intended Node can strip TypeScript. The complete gate is rerunning with that Node, system grep, and writable caches; no repository gate or test was weakened.
- 2026-12-14T21:07:03Z launcher: no commit for 60 s; 1007 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/validation-report.json, docs/worker-notes/demand-496d4c8dfdba46e18e0ebf465d54953d.md, examples/validation_report.rs, go/README.md, python/README.md.
The final environment-correct gate run is progressing through its repeated checks. Implementation is unchanged; only the gate execution environment was adjusted for real grep, TypeScript-capable Node, and writable caches.
The final run passed repeated Rust/C/Go/WebAssembly/ctypes checks and continues through packaging. No implementation or expected output changes are needed.
The final run passed the PyO3 and installed-wheel tests again. Continuing through Perl and the platform checks with the correct Node executable available for Excel.
Perl passed all 27220 checks on the final run. MATLAB lint checks pass; waiting for its Octave replay before Excel and XLL.
Final Octave initial tests and package installation passed. Its full replay is still running; the preceding run already passed all 14673 rows with zero differences.
MATLAB replay passed all 14673 rows again; all 21 Excel tests and the add-in build passed with the intended Node. The final XLL checks are running.
XLL lint passed; Wine cannot create its runtime socket under the sandbox's read-only /run/user/1000. Testing a short writable runtime path before the last full gate run.
