# Changelog

## Unreleased
- CI: the GitHub gate runs on pushes to `main`, `dev-*` and `release/**`, on tags and on pull requests, not on each `task/...` branch push; a new push cancels the older run of the same ref except for tags and release branches.
- COBOL: test `tests/cobol_uncertainty_coverage.rs` (run by the gate through `cargo test`) fails when a function with a `_propagate` form has no `-U` entry in `cobol/` and no reasoned exception; the list of exceptions is empty. User page `docs/pages/functions.md` and `docs/cobol.md` name the functions and show a plain call and a call with an uncertainty.
- C#: methods with the same name accept `Measured(value, stdDev)` for each input and give `MeasuredResult` (value, `StdDev`, `Gradient`, `Warnings`); the `...Propagate` methods take spans and a correlation matrix; new error kinds `InvalidStdDev`, `UncertainUnsupported` and `Unavailable`. Plain calls do not change.
- Docs: new guide page `docs/guide/numbers-with-an-uncertainty.md` (when to use it, `std_dev`, a worked example, warnings, unavailable outputs, correlated inputs, first order), a README section, an "Uncertain form" line for each function in `docs/pages/functions.md`, and links from the language pages. `tools/check_pages.py` checks the guide page; `tests/uncertain_guide.rs` runs its Rust examples.
- Bulk call in Java and C#: Java `Steam.bulk`, `Steam.bulkCalls` and `BulkResult` (one call of `rm_steam_call_batch` through the foreign function interface); C# `Steam.Bulk`, `Steam.BulkCalls` and `BulkResult` (one call through `LibraryImport`). Same function table, status codes and rule for a constant input as the C bulk call; guide `docs/guide/bulk-data.md` has a section for each. Ada, Perl, COBOL and Excel list `call_batch` and `call_batch_f32` as missing; the lists, the guide, `docs/bulk-facts.json`, `docs/pages/functions.md` and `README.md` name the same languages.
- Bulk call in Go and JavaScript (wasm): Go `steamcgo.Bulk` and `BulkCalls` (package `ricemath.com/steam/cgo`, one call of `rm_steam_call_batch`; the pure Go package has none); wasm exports `rm_steam_wasm_bulk_*` and `rm_steam_wasm_calculation_calls`, JavaScript `steam.bulk` (one call into the module for a `Float64Array`). Same table, status codes and constant-input rule as the C call. Tests: `go/cgo/bulk_test.go`, `wasm/tests/bulk.mjs`, `tests/bulk_go_wasm.rs`. Guide: [docs/guide/bulk-data.md](docs/guide/bulk-data.md) (`call_batch`). Java and C# do not have the bulk call yet.
- Bulk call in R, MATLAB and Fortran: R `steam_bulk` (data frame result, `NA` for a failed row, status column) and `steam_bulk_calls`; MATLAB `ricemath_steam_bulk` over the MEX command `bulk`; Fortran `steam_bulk` in `ricemath_steam`. Each makes one call of `rm_steam_call_batch` with the rules and status codes of the C call. Tests: `r/tests/testthat/test-bulk.R`, `matlab/tests/test_bulk.m`, `fortran/test/bulk.f90`, `tests/bulk_r_matlab_fortran.rs`. Guide: [docs/guide/bulk-data.md](docs/guide/bulk-data.md). Go, JavaScript, Java and C# have no bulk call yet.
- Go: native ports of the state pairs (`StatePx` to `StateHs`, `PressuresTs`), the by-name calls (`StateFrom`, `PropertyOf`, `PropertyText`) and the ionization functions, with README examples and replay tests of `tests/data/state_pairs.tsv` and `tests/data/ionization_reference.tsv`. 
- JavaScript and Excel: the state pairs, `pressuresTs`, the ionization functions and the by-name call (`propertyText`; `STEAM.PROPERTY` with five arguments) in `wasm/js` and the Office.js add-in (13 new worksheet functions), with replay tests.
- Ada: native ports `Generic_State_Pairs`, `Generic_By_Name` and `Generic_Ionization` with AUnit tests (`ada/tests/pairs_tests.adb`) that replay `tests/data/state_pairs.tsv` and `tests/data/ionization_reference.tsv`.
- Bulk documents (part 3 of 3): the guide [docs/guide/bulk-data.md](docs/guide/bulk-data.md) for `call_batch` (one column, one constant input, failed rows, chunks, threads; the examples run in the gate), a table of loop and bulk call in `docs/benchmarks.md` (benches `benches/bulk.rs`, `tools/bench/bench_bulk.py`), the measured facts `docs/bulk-facts.json`, a "Sources" line for each bulk function in `docs/pages/functions.md`, and the gate check `tools/check_bulk_docs.py`.
- C and Python: exports and bindings (with `_f32` twins) for the state pairs `state_px`, `state_tx`, `state_tv`, `state_trho`, `state_pv`, `state_hs`, `state_ts`, `pressures_ts`, the by-name calls `property` and `property_text`, and the ionization functions; the `ambiguous` error of `state_ts` carries both pressures. Other languages are still open.
- Bulk core (part 1 of 3): `ricemath_steam::bulk` with the function table `FUNCTIONS` (45 functions with real inputs and results; id, name, input and result names), `call_batch` and `call_batch_f32` (one call for a column; an input of length 1 is used for every row; a bad row gives NaN and a status code from `STATUS_CODES`; a shape error is found before any write), tests in `tests/bulk.rs`, the gate check `tools/check_bulk.py` and the list of citation gaps `docs/missing-citations.txt`. C, Python and docs follow in parts 2 and 3.
- Bulk bindings (part 2 of 3): C `rm_steam_call_batch`, `rm_steam_function_id` (-4 for an unknown name), `rm_steam_function_shape`, `rm_steam_function_count` (header `ricemath_steam_bulk.h`); Python `call_batch` (buffer protocol, no NumPy) and `call_array` (optional extra `numpy`), in the ctypes and the compiled form, with one library call for the whole array and the lock released; tests `capi/tests/bulk.rs` (four threads equal one call) and `python/tests/test_bulk.py`.
- Fortran: forms with a `measured` input for the 31 functions that had none (all 34 `_propagate` functions of the C header now have one), made by `tools/fortran/gen_uncertain.py`; plain `thermal_conductivity` added. Excel XLL: replay of exact points for the `_U` forms that the reference table does not hold. New coverage tests `tests/fortran_uncertain_coverage.rs` and `tests/xll_uncertain_coverage.rs`.
- Excel: `_U` functions beside each function with an uncertain form (33 in the Office.js add-in, 34 in the XLL): the inputs, then one standard deviation for each input; the result has one row of value, std_dev, note for each output. Plain functions do not change.
- COBOL: `-U` entries for the 15 remaining functions, `saturated_liquid_region3` to `wet_properties_px` (all 34 `_propagate` functions now have one). Program `cobol/examples/uncertain_rest.cob` (generated by `tools/gen_cobol_uncertain_rest.py`, run by `tools/cobol_check.sh`) checks value bits, value, gradient and `std_dev` against `tests/data/uncertain_reference.tsv`, finite differences for `thermal_conductivity` and `thermal_conductivity_rho_t`, a correlated case, a `near_limit` case and the seam S4 with an `unavailable` field; Rust tests in `tests/cobol_uncertain.rs`.
- Go: coverage test `tests/go_uncertain_coverage.rs` in the gate: each function with a `_u` or `_propagate` form in the C header has a `U` or `Propagate` form in `go/`, or is in a reasoned list (empty); a second test removes one form from a copy of the sources and checks that the check fails. `docs/go.md` has a plain and an uncertain example.
- Ada: new package `Generic_State_Uncertain` with `Measured` forms of the region 1, 2, 2 metastable, 3, 3 (p, t), 5 (also p-h and p-s), thermal-coefficient, state (p, t), saturated, wet-steam, quality and conductivity calls (ten outputs per state with gradient and near_limit note; plain bits kept); tested against `tests/data/uncertain_reference.tsv` in `ada/tests/state_uncertain_tests.adb`. `State_Ph`, `State_Ps` and `Thermal_Coefficients_Pt` have no plain Ada call yet; correlations are not in the Ada forms.
- Ada: add `Measured` overloads for `Saturation_Pressure_Slope`, `Saturation_Temperature_Slope`, `Vaporization_Enthalpy`, `Viscosity`, `Dielectric_Constant` and `Refractive_Index` (value with the plain bits, standard deviation, gradient, near_limit note); tested against `tests/data/uncertain_reference.tsv` in `ada/tests/uncertain_tests.adb`. The state, region, quality, wet, thermal-coefficient and conductivity forms remain.
- Go: uncertainty forms (`U` and `Propagate`) for `ThermalConductivity` and `ThermalConductivityRhoT` (part 2 of the missing list; with part 1 every C `_u` function has a Go form). Region seams and the four density rows of the reference susceptibility follow the seam rule; tested in `go/conductivity_u_test.go` against central differences of the plain calls, because `tests/data/uncertain_reference.tsv` has no row for these two functions (the oracle has no mpmath form of the critical enhancement).
- COBOL: `-U` entries (calls of the C `_propagate` functions with `RMUNCRT`) for the first 16 of the 31 functions that had none: `b23_pressure`, `b23_temperature`, `dielectric_constant`, `quality_ph`, `quality_ps`, `refractive_index`, `region1`, `region2`, `region2_metastable`, `region3`, `region3_pt`, `region5`, `region5_ph`, `region5_ps`, `region5_thermal_coefficients` and `saturated_liquid`. Program `cobol/examples/uncertain_half.cob` (generated by `tools/gen_cobol_uncertain_half.py`) checks value bits, value, gradient and `std_dev` against `tests/data/uncertain_reference.tsv`, a correlated case and `near_limit`. Open for a later row: the other 15 functions, from `saturated_liquid_region3` to `wet_properties_px`.
- Go: uncertainty forms (`U` and `Propagate`) for `Region3`, `Region3Pt`, `SaturatedLiquidRegion3`, `SaturatedVaporRegion3`, `Region2Metastable`, `Region5Ph`, `Region5Ps` and `Region5ThermalCoefficients`, tested against `tests/data/uncertain_reference.tsv` (part 1 of the missing list; part 2 is the next task).
- Ada: add `B23_Pressure` and `B23_Temperature` overloads that take a `Measured` (value, standard deviation, gradient, near_limit note); tested in `ada/tests/uncertain_tests.adb`. The other missing functions follow.
- Python: `wheels.yml` builds a source package (no built C library; the ctypes layer loads the exports from the pyo3 module) and free-threaded 3.14t wheels (feature `free-threaded`); artifacts `extra-sdist` and `extra-freethreaded-*`.
- Rust: new module `by_name` with `Property`, `state_from`, `property` and `property_text`: one call for any property from any supported pair (by enum or by name, letters as in common use); test `tests/by_name.rs`; `property_u` left out, see `docs/expansion/property-by-name-rs.md`.
- Rust: `ionization_pkw`, `ionization_pkw_pt`, `ionization_pkw_saturated_liquid` and `neutral_ph`: the ionization constant of water pKw and the neutral pH by IAPWS R11-24 (2024).
- Rust: new module `state_pairs` with `state_px`, `state_tx`, `state_ts`, `state_tv`, `state_trho`, `state_pv`, `state_hs` and `pressures_ts` (states from other pairs, by iteration on the forward equations); test `tests/state_pairs.rs`, generator `tools/oracle/gen_state_pairs.py`.
- MATLAB: every in-scope function accepts a scalar struct `struct('value', v, 'std_dev', u)` for any argument under the same name, mixed with plain numbers, through the C `_propagate` exports. The result has `value`, `std_dev` and `gradient`; `near_limit` calls `warning` with the identifier `ricemath:steam:near_limit`; an `unavailable` output is left out with its reason in `unavailable`. Inputs count as independent. Plain calls do not change. `docs/matlab.md` has a new section.
- C release: archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 (Linux, Windows; built with `-C target-feature=-fma`, replayed against the baseline results); the normal archive stays baseline.
- COBOL: test the 23 C functions that had no COBOL test (`b23_*`, `quality_*`, `region_of`, `state_p*`, saturated states, slopes, `vaporization_enthalpy`, `viscosity`, background conductivity, thermal coefficients, `wet_properties_px`, region 3 and 5 forms) through `CALL STATIC` against `tests/data/` and `tests/fixtures/` (`cobol/tests/run_missing.sh`, in `tools/cobol_check.sh`); add them to `docs/pages/functions.md` and `cobol/README.md`.
- Ada: add `Quality_Ph`, `Quality_Ps` and `Wet_Properties_Px` to `Generic_Select`, tested against `tests/data/wet_steam*.tsv`. Ada: add `State_Ph`, `State_Ps` and `Thermal_Coefficients_Pt` to `Generic_Select`, tested against `tests/data/state_ph*.tsv` and `tests/data/thermal_coefficients*.tsv`.
- Java: every in-scope method of `Steam` has a `Measured` overload (value with a standard deviation) that returns `UncertainResult` or `UncertainState` with the gradient, the `near_limit` warning and an optional correlation matrix. The plain calls do not change. New tests: `PlainCallsTest` (plain `double` and `float` calls compile with no cast and give the same bits) and `UncertainReferenceTest` (replay of `tests/data/uncertain_reference.tsv`); `java/README.md` and `docs/pages/functions.md` describe the calls.

- R: every in-scope function accepts S3 uncertain objects (class `uncertain` or `measured`, accessors `nominal_value()`, `std_dev()`, optional `covariance()`) in any scalar position, through the C `_propagate` exports. Plain calls do not change. Not run on this machine: the R tests (`r/tests/testthat/test-uncertain.R`) need the gate.

- COBOL: add the copybook `RMUNCRT` (items ending in `-U` for the `_propagate` calls, with a note field and the `rm_steam_note_text` call) and the example `cobol/examples/uncertain.cob`, which checks the calls against `tests/data/uncertain_reference.tsv`; the plain calls do not change. Ada, Fortran and COBOL are in `docs/pages/functions.md`.

- Fortran: add the derived type `measured` (value, std_dev) and same-name uncertain forms of `rm_steam_surface_tension`, `rm_steam_saturation_pressure` and `rm_steam_saturation_temperature` with an optional correlation matrix, a gradient, a note and `steam_note_text`; the plain calls do not change. The other in-scope procedures follow.

- Perl: every in-scope function accepts a record `{ value => ..., std_dev => ... }` for any argument under the same name and returns `value`, `std_dev` and `gradient`, with `near_limit` (`carp`) and `unavailable` notes; inputs count as independent. The plain calls do not change. New section in `docs/perl.md`.

- Ada: add `Measured` (Value, Std_Dev) overloads of `Surface_Tension`, `Saturation_Pressure` and `Saturation_Temperature` with gradient, `near_limit` note and `Image`; the plain calls do not change. The other in-scope functions follow.

- C library: _propagate and _propagate_f32 exports for every in-scope function (optional header ricemath_steam_uncertain.h), with correlations, gradients and seam notes.

- Rust: add `_u` and `_propagate` forms of `region1`, `region2`, `region2_metastable`, the five `region4` functions, `refractive_index` and `dielectric_constant`, with mpmath reference derivatives and Monte Carlo tests. The plain calls do not change.

- Rust: add `_u` and `_propagate` forms (numbers with an uncertainty) of `quality_ph`, `quality_ps` and `wet_properties_px`, with mpmath reference derivatives and Monte Carlo tests. The plain calls do not change.

- COBOL: test `thermal_conductivity_rho_t`, `region2_metastable`, `dielectric_constant` and `refractive_index` through `CALL STATIC` of the C library (`cobol/tests/run_four.sh`); add `cobol/README.md`.
- Python, Perl and R: add `thermal_conductivity_rho_t`, `region2_metastable`, `dielectric_constant` and `refractive_index` (double and single precision), with tests against the reference data of `tests/data/`.
- Pin plain Rust and C signatures and Rust result bits for both float types; add scalar timings and the uncertainty scope and seam inventory.
- C, Java, MATLAB, Octave and the Excel XLL: expose conductivity with the critical enhancement, metastable vapor, dielectric constant and refractive index (double and float in C and Java, double and single in MATLAB and Octave, double in the XLL). Their pages describe all five functions.
- Add native Go critical conductivity, metastable vapor, dielectric constant and refractive index functions, with reference replay and usage examples.
- Rust: new `thermal_conductivity(p, t)` and `thermal_conductivity_rho_t(rho, t)` give the thermal conductivity with the critical enhancement (IAPWS R15-11); `thermal_conductivity_background` is unchanged.

## 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. They are also in `docs/pages/functions.md`, with a list of the languages that are under construction.
- Rust: crate `ricemath-steam` 0.1.2 has new batch functions `b23_pressure_batch`, `b23_temperature_batch`, `saturation_pressure_batch` and `saturation_temperature_batch`. Each result has the same bits as the function for one input, or its error. If a slice has the wrong length, the call gives `BatchError` and does not change the output. `batch_kernel` gives the name of the code that they use.
- No change to the other functions or their results.
- Python: package `pyrmathsteam` 0.1.2 has no change to its functions or their results.
- Add ARM64 NEON batch kernels behind the `simd` feature. Each lane keeps the scalar bits. The gate requires the ARM64 compiler, QEMU and Rust target.

- Add Rust batch functions for the B23 and saturation inverse pairs. Each lane preserves scalar bits and errors. Length errors leave outputs unchanged.


## Unreleased
- Ada: add `B23_Pressure` and `B23_Temperature` overloads that take a `Measured` (value, standard deviation, gradient, near_limit note); tested in `ada/tests/uncertain_tests.adb`. The other missing functions follow.

- Rust: add `region2_metastable(p, t)` with the IF97 supplementary vapor equation, saturation and 5% moisture limits, and independent O/S/T reference checks.

- Plain-language pages: a description of every function in `docs/pages/functions.md`, and a list of the languages that are under construction.

## 0.1.1 (2026-12-13)

- Rust: crate `ricemath-steam` 0.1.1 on crates.io (2026-12-08).
- Python: package `pyrmathsteam` 0.1.1 on PyPI (2026-12-13). It wraps the C library with `ctypes`.
- JavaScript and TypeScript: package `@ricemath/steam` 0.1.1 on npm (2026-12-10). It uses a WebAssembly module.
- The C library, the Perl, MATLAB and Octave, and Excel packages, and the Go package are in this repository. They are not in a package registry. Build them from a checkout.

## 0.1.0 (2026-12-08)

- First release of the Rust crate `ricemath-steam` on crates.io.
- Water and steam states: `region1`, `region2`, `region3` (density and temperature), and `region5`.
- Saturation line: `saturation_pressure` and `saturation_temperature`.
- Region 2/3 boundary: `b23_pressure` and `b23_temperature`.
- Region selection and states: `region_of`, `state_pt`, `saturated_liquid`, and `saturated_vapor`.
  `state_pt` rejects region 3. Saturated states stop at 623.15 K.
- Transport and surface properties: `viscosity` (industrial form), `thermal_conductivity_background`
  (without critical enhancement), and `surface_tension`.
- One `Float`, `Error` and `State` API for `f32` and `f64`. It works with `no_std`, allocates nothing and uses `libm` for the math.
- [Validation report](docs/validation-report.json): the measured error of every function for both float types.
