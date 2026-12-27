
## Uncertain forms of the first 16 missing functions

The `_propagate` call of these functions is made as for `rm_steam_surface_tension_propagate` (see
`cobol/README.md`): `b23_pressure`, `b23_temperature`, `dielectric_constant`, `quality_ph`, `quality_ps`,
`refractive_index`, `region1`, `region2`, `region2_metastable`, `region3`, `region3_pt`, `region5`, `region5_ph`,
`region5_ps`, `region5_thermal_coefficients` and `saturated_liquid`. The inputs are in the order of the plain call.
Output `k` (one-based) is `RM-OUT-VALUE-U (k)`; its gradient for input `j` of `n` is `RM-GRAD-U ((k - 1) * n + j)`.
A correlation matrix is passed as a pointer to `n * n` `COMP-2` items in row-major order (`BY VALUE` pointer; a
null pointer is the identity). `cobol/examples/uncertain_half.cob` shows each call. The other 15 functions
(`saturated_liquid_region3` to `wet_properties_px`) are called the same way; see
`cobol/examples/uncertain_rest.cob`.

## Coverage test

`tests/cobol_uncertainty_coverage.rs` reads `capi/include/ricemath_steam_uncertain.h` and fails when a function with
a `_propagate` form (the `_f32` form counts with its f64 form) has no `-U` call in `cobol/` and no entry with a
reason in the list of the test. The list is empty: no function is excluded (see `docs/uncertainty-scope.md`). The
gate runs it with `cargo test`. The functions, a plain call and a call with an uncertainty are on
`docs/pages/functions.md`, section "COBOL: uncertainty forms".

The bulk functions (`call_batch`, `call_batch_f32`, one call for a whole column) and the bulk statistics functions (`call_batch_stats`, `merge_statistics`) are missing in COBOL; they can come later.
Not in this language: call_batch, call_batch_f32, call_batch_stats, merge_statistics
