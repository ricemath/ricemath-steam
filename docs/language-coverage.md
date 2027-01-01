# Which functions each language has

Each language folder of this library should have the same functions as the C header.
Some functions are not in a language yet. A tool compares the names in the C header with the
sources of each language, and the list of functions that are not written yet is in
`tools/language_gaps/LANGUAGE.txt`. Each language list only becomes shorter. A function that
cannot be in a language has a row in the table below with the reason.

| language | function | reason |
| --- | --- | --- |
| wasm | thermal_conductivity_ratio | The wasm module has no plain function for conductivity from pressure and temperature (only thermalConductivityRhoT), so this language has no such form of it. |
| wasm | thermal_conductivity_i64 | The wasm module has no plain function for conductivity from pressure and temperature (only thermalConductivityRhoT), so this language has no such form of it. |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| excel-xll | call_batch | The C API requires caller-owned pointer arrays, output buffers and a mutable row-status buffer; worksheet arguments and return values do not expose writable C buffers. Use the scalar UDF on each worksheet row. |
| excel-xll | call_batch_stats | The C API takes a caller-owned statistics structure containing pointers to limits, histogram counts and groups, plus writable output buffers; this structure is not a worksheet value. |
| excel-xll | stats_merge | The C API mutates a statistics structure containing pointer-backed histogram and group buffers; worksheet cells cannot own or pass that C structure. |
| excel-xll | summary_merge | The C API mutates a summary record with private uint64 state needed for exact merging; worksheet cells cannot represent this opaque C record. |
| ada | ionization_pkw | the name is Generic_Ionization.Pkw |
| ada | ionization_pkw_pt | the name is Generic_Ionization.Pkw_Pt |
| ada | ionization_pkw_saturated_liquid | the name is Generic_Ionization.Pkw_Saturated_Liquid |
| cobol | region1_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the region1_propagate array ABI. |
| cobol | region2_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the region2_propagate array ABI. |
| cobol | region5_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the region5_propagate array ABI. |
| cobol | saturation_pressure_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the saturation_pressure_propagate array ABI. |
| cobol | saturation_temperature_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the saturation_temperature_propagate array ABI. |
| cobol | thermal_conductivity_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the thermal_conductivity_propagate array ABI. |
| csharp | steam_state | The combined record is excluded by the binding's coverage contract; its individual property functions are available (csharp/README.md). |
| csharp | summary_merge | the name is Statistics.Merge; merge statistics requested with only summary enabled. |
| excel | call_batch | The C interface takes arrays of pointers, caller-owned output buffers and per-row status buffers; Office.js cells accept values or rectangular spill arrays, not native buffer addresses. Use the named STEAM worksheet functions for individual inputs. |
| excel | call_batch_stats | The C interface combines pointer-based batch buffers with a mutable statistics record containing histogram and group buffers; the worksheet interface has no native buffer or statistics-record cell type. |
| excel | stats_merge | This mutates a C statistics record with pointers to limit, histogram and group buffers; Office.js worksheet arguments cannot carry that native record or its buffer ownership. |
| excel | steam_state | The whole-state result is a nested record with phase text, a state record and optional properties. The worksheet interface supports scalar numbers and rectangular numeric spill arrays, not this record; use the separate state and property functions. |
| excel | summary_merge | This mutates a C summary record containing counts, moments and row indexes. The worksheet interface has no summary-record argument or mutable native-record cell type. |
| excel | thermal_conductivity_propagate | The wasm uncertainty dispatcher does not expose pressure/temperature conductivity or a covariance input. STEAM.PROPERTY returns a plain scalar; applying density uncertainty would lose pressure/temperature correlations. |
| excel | thermal_conductivity_u | The wasm uncertainty dispatcher does not expose pressure/temperature conductivity. STEAM.PROPERTY accepts plain numeric inputs only; THERMAL_CONDUCTIVITY_RHO_T_U takes density uncertainty and cannot preserve pressure/temperature correlations. |
| excel-xll | call_batch | The C API requires caller-owned pointer arrays, output buffers and a mutable row-status buffer; worksheet arguments and return values do not expose writable C buffers. Use the scalar UDF on each worksheet row. |
| excel-xll | call_batch_stats | The C API takes a caller-owned statistics structure containing pointers to limits, histogram counts and groups, plus writable output buffers; this structure is not a worksheet value. |
| excel-xll | stats_merge | The C API mutates a statistics structure containing pointer-backed histogram and group buffers; worksheet cells cannot own or pass that C structure. |
| excel-xll | summary_merge | The C API mutates a summary record with private uint64 state needed for exact merging; worksheet cells cannot represent this opaque C record. |
| go | summary_merge | the name is steamcgo.StatsMerge; merge statistics requested with only Summary enabled. |
| java | steam_state | The combined record is excluded by the binding's coverage contract; its individual property functions are available (java/README.md). |
| java | summary_merge | the name is BulkStatistics.merge; merge statistics requested with only summary enabled. |
| matlab | steam_state | The MEX generator excludes the combined record because its result has a different layout from the supported State struct; call the individual property functions. |
| matlab | summary_merge | the name is ricemath_steam_stats_merge; merge statistics requested with only Summary enabled. |
| perl | thermal_conductivity_propagate | the name is thermal_conductivity({value, std_dev}, {value, std_dev}); independent inputs return value, std_dev and gradient |
| perl | thermal_conductivity_u | the name is thermal_conductivity({value, std_dev}, {value, std_dev}) |
| r | thermal_conductivity_propagate | the name is thermal_conductivity with measured scalar inputs (C propagation preserves gradients and correlations) |
| r | thermal_conductivity_u | the name is thermal_conductivity with measured scalar inputs |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
