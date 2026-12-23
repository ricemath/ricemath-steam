# COBOL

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

Every call returns a status in `RETURNING`; 0 is success. A bad input returns a non-zero status and fills
`RM-STEAM-ERROR-DETAIL`. The `_f32` forms take `COMP-1` and `RM-STEAM-STATE-F32`.

Example (from `tests/data/plain_api.txt`, T = 300 K, rho = 1000 kg/m3):

    CALL STATIC "rm_steam_dielectric_constant" USING BY VALUE T BY VALUE RHO
         BY REFERENCE OUT1 BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

gives `78.03317817364908`.

## Test

`sh cobol/tests/run_four.sh` builds `tests/four.cob` with `cobc` and checks each function against
`tests/data/` (read in place): bit equality for dielectric and refractive index, relative 1e-8 for the
conductivity and the metastable volume, and the invalid-input rows.
