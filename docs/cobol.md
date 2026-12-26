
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

The bulk functions (`call_batch`, `call_batch_f32`, one call for a whole column) are missing in COBOL; they can come later.
Not in this language: call_batch, call_batch_f32
