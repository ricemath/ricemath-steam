# COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

COBOL calls the C library `libricemath_steam_capi` with `CALL STATIC`. The copybooks in `copy/` give the
record layouts (`RM-STEAM-STATE`, `RM-STEAM-ERROR-DETAIL`) and the status constants. There is no wrapper
layer: each function is the C function of `capi/include/ricemath_steam.h`.

## Functions added in 2026-12

| C function | COBOL call | Inputs | Result |
| --- | --- | --- | --- |
| `rm_steam_thermal_conductivity_rho_t` | `BY VALUE RHO T`, `BY REFERENCE OUT` | kg/m3, K | W/(m K) in a `COMP-2` |
| `rm_steam_region2_metastable` | `BY VALUE P T`, `BY REFERENCE RM-STEAM-STATE` | MPa, K | the state record |
| `rm_steam_dielectric_constant` | `BY VALUE T RHO`, `BY REFERENCE OUT` | K, kg/m3 | dimensionless `COMP-2` |
| `rm_steam_refractive_index` | `BY VALUE T RHO WAVELENGTH`, `BY REFERENCE OUT` | K, kg/m3, um | dimensionless `COMP-2` |

Each property call returns a status in `RETURNING`; 0 is success. A bad input returns a non-zero status and fills
`RM-STEAM-ERROR-DETAIL`. The `_f32` forms take `COMP-1` and `RM-STEAM-STATE-F32`.

Example (from `tests/data/plain_api.txt`, T = 300 K, rho = 1000 kg/m3):

    CALL STATIC "rm_steam_dielectric_constant" USING BY VALUE T BY VALUE RHO
         BY REFERENCE OUT1 BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

gives `78.03317817364908`.

## Inputs with an uncertainty

Plain call (nothing changes in it):

    CALL STATIC "rm_steam_surface_tension" USING BY VALUE T
         BY REFERENCE OUT1 BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

Uncertain call: one measured number (value, std_dev) for each input, in the order of the plain call.
COPY `RMUNCRT` gives the items that end in `-U`. Set `RM-IN-VALUE-U (1)` to T and `RM-IN-STD-DEV-U (1)`
to the standard deviation (0 is an exact input), then call the C function with the ending `_propagate`;
COBOL passes arrays by reference:

    CALL STATIC "rm_steam_surface_tension_propagate"
         USING BY REFERENCE RM-IN-VALUE-U (1) BY REFERENCE RM-IN-STD-DEV-U (1) BY VALUE 0
         BY REFERENCE RM-OUT-VALUE-U (1) BY REFERENCE RM-OUT-STD-DEV-U (1)
         BY REFERENCE RM-OUT-NOTE-U (1) BY REFERENCE RM-GRAD-U (1)
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`RM-OUT-VALUE-U (1)` has the same bits as the plain result. `BY VALUE 0` is the identity correlation. A
std_dev that is negative, infinite or NaN gives a non-zero status, and `RM-DETAIL-REASON` names std_dev.

The note field `RM-OUT-NOTE-U (I)` is 0 when there is nothing to report. Else kind = `MOD(note, 256)`
(1 `near_limit`, 2 `unavailable`) and input = `note / 256` (one-based). The status is still 0. Call
`rm_steam_note_text` with the note (`RETURNING RM-NOTE-PTR-U`) to read the text. The plain calls do not
change. The full program is `examples/uncertain.cob`; `sh tools/cobol_check.sh` builds and runs it.

## Other C functions (23)

The 23 functions that had no COBOL test are called in the same way: `b23_pressure`, `b23_temperature`, `quality_ph`,
`quality_ps`, `region3_pt`, `region5_ph`, `region5_ps`, `region5_thermal_coefficients`, `region_of`,
`saturated_liquid`, `saturated_liquid_region3`, `saturated_vapor`, `saturated_vapor_region3`,
`saturation_pressure_slope`, `saturation_temperature_slope`, `state_ph`, `state_ps`, `state_pt`,
`thermal_coefficients_pt`, `thermal_conductivity_background`, `vaporization_enthalpy`, `viscosity` and
`wet_properties_px` (each with the prefix `rm_steam_`). A result with several values is a record
(`RM-STEAM-STATE`) or a table of `COMP-2`. `sh cobol/tests/run_missing.sh` checks them. See
`docs/pages/functions.md`.

## Plain states, state pairs and ionization

Use `COMP-2` inputs and scalar outputs, `COPY RMSTATE` for a state, and two
contiguous `COMP-2` items for `PRESSURES`. Units follow the C header: MPa, K,
kg/m3, m3/kg, kJ/kg and kJ/(kg K); quality X is dimensionless. Ionization and
neutral pH are dimensionless. Conductivity is W/(m K). `pressures_ts` writes
NaN in the second item when there is only one root; `state_ts` reports an
ambiguous pair through its status and error detail.

`region1`:

    CALL STATIC "rm_steam_region1"
         USING BY VALUE P BY VALUE T
         BY REFERENCE RM-STEAM-STATE
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`region2`:

    CALL STATIC "rm_steam_region2"
         USING BY VALUE P BY VALUE T
         BY REFERENCE RM-STEAM-STATE
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`region5`:

    CALL STATIC "rm_steam_region5"
         USING BY VALUE P BY VALUE T
         BY REFERENCE RM-STEAM-STATE
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`saturation_pressure`:

    CALL STATIC "rm_steam_saturation_pressure"
         USING BY VALUE T
         BY REFERENCE OUT1
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`saturation_temperature`:

    CALL STATIC "rm_steam_saturation_temperature"
         USING BY VALUE P
         BY REFERENCE OUT1
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`thermal_conductivity`:

    CALL STATIC "rm_steam_thermal_conductivity"
         USING BY VALUE P BY VALUE T
         BY REFERENCE OUT1
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`state_px`:

    CALL STATIC "rm_steam_state_px"
         USING BY VALUE P BY VALUE X
         BY REFERENCE RM-STEAM-STATE
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`state_tx`:

    CALL STATIC "rm_steam_state_tx"
         USING BY VALUE T BY VALUE X
         BY REFERENCE RM-STEAM-STATE
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`state_ts`:

    CALL STATIC "rm_steam_state_ts"
         USING BY VALUE T BY VALUE S
         BY REFERENCE RM-STEAM-STATE
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`state_tv`:

    CALL STATIC "rm_steam_state_tv"
         USING BY VALUE T BY VALUE V
         BY REFERENCE RM-STEAM-STATE
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`state_trho`:

    CALL STATIC "rm_steam_state_trho"
         USING BY VALUE T BY VALUE RHO
         BY REFERENCE RM-STEAM-STATE
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`state_pv`:

    CALL STATIC "rm_steam_state_pv"
         USING BY VALUE P BY VALUE V
         BY REFERENCE RM-STEAM-STATE
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`state_hs`:

    CALL STATIC "rm_steam_state_hs"
         USING BY VALUE H BY VALUE S
         BY REFERENCE RM-STEAM-STATE
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`ionization_pkw`:

    CALL STATIC "rm_steam_ionization_pkw"
         USING BY VALUE T BY VALUE RHO
         BY REFERENCE OUT1
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`ionization_pkw_pt`:

    CALL STATIC "rm_steam_ionization_pkw_pt"
         USING BY VALUE P BY VALUE T
         BY REFERENCE OUT1
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`ionization_pkw_saturated_liquid`:

    CALL STATIC "rm_steam_ionization_pkw_saturated_liquid"
         USING BY VALUE T
         BY REFERENCE OUT1
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`neutral_ph`:

    CALL STATIC "rm_steam_neutral_ph"
         USING BY VALUE P BY VALUE T
         BY REFERENCE OUT1
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`pressures_ts`:

    CALL STATIC "rm_steam_pressures_ts"
         USING BY VALUE T BY VALUE S
         BY REFERENCE PRESSURES
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

Property codes are those in the C header (5 density, 1 pressure, 0 temperature).
Text inputs must end in a NUL byte, as the `Z` literals do here:

    CALL STATIC "rm_steam_property"
         USING BY VALUE 5 BY VALUE 1 BY VALUE P BY VALUE 0 BY VALUE T
         BY REFERENCE OUT1 BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
    CALL STATIC "rm_steam_property_text"
         USING BY REFERENCE Z"D" BY REFERENCE Z"P" BY VALUE P
         BY REFERENCE Z"T" BY VALUE T BY REFERENCE OUT1
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

These calls are replayed by `tests/run_gaps.sh` from `tests/data/state_pairs.tsv`,
`ionization_reference.tsv` and `plain_api.txt`. The existing uncertainty examples
already replay the plain region, saturation and conductivity calls as well.

## Additional uncertainty CALL forms

These are the array ABI alternatives to measured records passed by value.
`COPY RMUNCRT` supplies the arrays; fill inputs in the order shown above.
Set `CORR-PTR` to NULL for independent inputs, or to a row-major correlation
matrix. State outputs have ten fields in the order of `RMSTATE`; scalar outputs
have one. Gradients are output-major. Notes and errors follow the rules above.

`region1_propagate`:

    CALL STATIC "rm_steam_region1_propagate"
         USING BY REFERENCE RM-IN-VALUE-U (1)
         BY REFERENCE RM-IN-STD-DEV-U (1) BY VALUE CORR-PTR
         BY REFERENCE RM-OUT-VALUE-U (1) BY REFERENCE RM-OUT-STD-DEV-U (1)
         BY REFERENCE RM-OUT-NOTE-U (1) BY REFERENCE RM-GRAD-U (1)
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`region2_propagate`:

    CALL STATIC "rm_steam_region2_propagate"
         USING BY REFERENCE RM-IN-VALUE-U (1)
         BY REFERENCE RM-IN-STD-DEV-U (1) BY VALUE CORR-PTR
         BY REFERENCE RM-OUT-VALUE-U (1) BY REFERENCE RM-OUT-STD-DEV-U (1)
         BY REFERENCE RM-OUT-NOTE-U (1) BY REFERENCE RM-GRAD-U (1)
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`region5_propagate`:

    CALL STATIC "rm_steam_region5_propagate"
         USING BY REFERENCE RM-IN-VALUE-U (1)
         BY REFERENCE RM-IN-STD-DEV-U (1) BY VALUE CORR-PTR
         BY REFERENCE RM-OUT-VALUE-U (1) BY REFERENCE RM-OUT-STD-DEV-U (1)
         BY REFERENCE RM-OUT-NOTE-U (1) BY REFERENCE RM-GRAD-U (1)
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`saturation_pressure_propagate`:

    CALL STATIC "rm_steam_saturation_pressure_propagate"
         USING BY REFERENCE RM-IN-VALUE-U (1)
         BY REFERENCE RM-IN-STD-DEV-U (1) BY VALUE CORR-PTR
         BY REFERENCE RM-OUT-VALUE-U (1) BY REFERENCE RM-OUT-STD-DEV-U (1)
         BY REFERENCE RM-OUT-NOTE-U (1) BY REFERENCE RM-GRAD-U (1)
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`saturation_temperature_propagate`:

    CALL STATIC "rm_steam_saturation_temperature_propagate"
         USING BY REFERENCE RM-IN-VALUE-U (1)
         BY REFERENCE RM-IN-STD-DEV-U (1) BY VALUE CORR-PTR
         BY REFERENCE RM-OUT-VALUE-U (1) BY REFERENCE RM-OUT-STD-DEV-U (1)
         BY REFERENCE RM-OUT-NOTE-U (1) BY REFERENCE RM-GRAD-U (1)
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`thermal_conductivity_propagate`:

    CALL STATIC "rm_steam_thermal_conductivity_propagate"
         USING BY REFERENCE RM-IN-VALUE-U (1)
         BY REFERENCE RM-IN-STD-DEV-U (1) BY VALUE CORR-PTR
         BY REFERENCE RM-OUT-VALUE-U (1) BY REFERENCE RM-OUT-STD-DEV-U (1)
         BY REFERENCE RM-OUT-NOTE-U (1) BY REFERENCE RM-GRAD-U (1)
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

`examples/uncertain.cob`, `uncertain_half.cob` and `uncertain_rest.cob`
replay these six propagation calls against `tests/data/uncertain_reference.tsv`,
including invalid standard deviations, notes and correlations. The C `_u` forms
require `rm_measured` structs passed by value. GnuCOBOL cannot pass C structs by
value through CALL; use the array ABI above. Each affected function has its own
technical reason in `docs/language-coverage.md`.

## Registry, bulk calls and statistics

`COPY RMBULK` and `COPY RMSUM` supply the C record layouts for the 64-bit
`size_t` ABI. Each `size_t` and `uint64_t` is `BINARY-DOUBLE UNSIGNED`;
`int32_t` is `BINARY-LONG`; doubles are `COMP-2`. Initialize records and set
all pointer fields to NULL, then set `RM-BULK-SIZE` to `LENGTH OF RM-BULK-STATS`.
The summary's private state must be kept intact for merging.

    CALL STATIC "rm_steam_version" RETURNING VERSION-PTR
    CALL STATIC "rm_steam_function_count" RETURNING COUNT-FUNCTIONS
    CALL STATIC "rm_steam_function_id"
         USING BY REFERENCE Z"saturation_pressure" RETURNING FUNCTION-ID
    CALL STATIC "rm_steam_function_shape"
         USING BY VALUE FUNCTION-ID BY REFERENCE N-INPUTS N-OUTPUTS
         RETURNING RC
    CALL STATIC "rm_steam_call_batch"
         USING BY VALUE FUNCTION-ID N-ROWS BY REFERENCE INPUT-POINTERS
         INPUT-LENGTHS OUTPUT-POINTERS ROW-STATUS RETURNING RC
    CALL STATIC "rm_steam_call_batch_stats"
         USING BY VALUE FUNCTION-ID N-ROWS BY REFERENCE INPUT-POINTERS
         INPUT-LENGTHS OUTPUT-POINTERS ROW-STATUS RM-BULK-STATS RETURNING RC
    CALL STATIC "rm_steam_summary_merge"
         USING BY REFERENCE TARGET-SUMMARY OTHER-SUMMARY RETURNING RC
    CALL STATIC "rm_steam_stats_merge"
         USING BY REFERENCE TARGET-STATS OTHER-STATS RETURNING RC

The version result is a pointer to static NUL-terminated text, not a status.
The count and id results are `BINARY-LONG`. The shape results and `N-ROWS`
are `BINARY-DOUBLE UNSIGNED`. Each input/output pointer table contains one
`USAGE POINTER` per column. Input lengths are 1 (broadcast) or `N-ROWS`.
Row statuses are `BINARY-LONG` items: 0 success, otherwise a failed row
whose results are NaN. Call errors are negative and write no row results.

Statistics select the result with `RM-COLUMN` (zero-based); `RM-FIRST-ROW`
sets global row indices. Optional limits, histogram and groups are described
in `ricemath_steam_bulk.h`; their pointer fields must reference caller-owned
arrays of the header's element types throughout the call. Merges require
matching shapes and return -5 for invalid sizes or incompatible shapes.
`tests/bulk.cob` replays a saturation pressure from `tests/data/plain_api.txt`,
checks valid and invalid rows, summaries, merges and registry errors.
`sh cobol/tests/run_gaps.sh` runs it together with the scalar and state-pair replay.

## Technical notes

### Test

`sh cobol/tests/run_four.sh` builds `tests/four.cob` with `cobc` and checks each function against
`tests/data/` (read in place): bit equality for dielectric and refractive index, relative 1e-8 for the
conductivity and the metastable volume, and the invalid-input rows.

`sh cobol/tests/run_missing.sh` builds `tests/missing.cob` and checks every 4th reference row of the 23 functions
above at `|y - o| <= k eps scale` (the bound of the Rust tests), plus one invalid input for each.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
