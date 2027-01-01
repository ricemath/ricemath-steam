# Math::RiceMath::Steam

This module calculates the properties of water and steam (IAPWS-IF97) through
the ricemath-steam C library.

## Install

Get a prebuilt C archive from <https://github.com/ricemath/ricemath-steam/releases>.
Then install the module:

    cpanm Math::RiceMath::Steam

Set `RICEMATH_STEAM_LIB` to the full path of the shared library.
The file is `libricemath_steam_capi.so` on Linux, `libricemath_steam_capi.dylib` on macOS
and `ricemath_steam_capi.dll` on Windows.

## Example

    use Math::RiceMath::Steam qw(saturation_pressure);
    printf "%.6f MPa\n", saturation_pressure(373.15);

See `docs/perl.md` in the repository for the full guide.

## Additional C API functions

These functions use double precision. The existing `_f32` functions are unchanged.
State fields follow `p, t, rho, v, u, h, s, cp, cv, w` and the usual IF97 units.
All functions are optional exports from `Math::RiceMath::Steam`.

| Function | Arguments | Result |
| --- | --- | --- |
| `function_count` | `no arguments` | number of native batch functions |
| `function_id` | `name` | integer id; -4 for an unknown name |
| `function_shape` | `id` | array reference [input count, output count] |
| `call_batch` | `function, rows, input columns` | hash reference with outputs and row_status |
| `call_batch_stats` | `function, rows, input columns, options` | batch hash with an additional stats record |
| `summary_merge` | `target, other` | the target summary, updated in place |
| `stats_merge` | `target, other` | the target statistics record, updated in place |
| `ionization_pkw` | `t, rho` | pKw |
| `ionization_pkw_pt` | `p, t` | pKw |
| `ionization_pkw_saturated_liquid` | `t` | pKw |
| `neutral_ph` | `p, t` | neutral pH |
| `pressures_ts` | `t, s` | array reference of two pressures in MPa |
| `property_text` | `output, input1, value1, input2, value2` | the selected numeric property |
| `state_hs` | `h, s` | state hash reference |
| `state_pv` | `p, v` | state hash reference |
| `state_px` | `p, x` | state hash reference |
| `state_trho` | `t, rho` | state hash reference |
| `state_ts` | `t, s` | state hash reference |
| `state_tv` | `t, v` | state hash reference |
| `state_tx` | `t, x` | state hash reference |
| `steam_state` | `p, t` | whole-state hash reference |
| `thermal_conductivity` | `p, t` | conductivity in W/(m K), or an uncertain record |

`thermal_conductivity({value => 3, std_dev => 0.01}, 400)` is the measured
and propagated form. Inputs are independent; the result has `value`, `std_dev`
and `gradient`. Native error details become the existing typed Perl exceptions.

Batch calls accept a function id or name. Input and output arrays hold columns;
a singleton input column broadcasts. Batch results have `outputs` and `row_status`.
Statistics options are `column`, `first_row`, `limits`, `histogram` (`[bins, low, high]`),
`groups` (ids indexed by absolute row) and `n_groups`. Merges mutate their target.
Keep the returned native records and buffers private and alive until after merging.
See `docs/perl.md` for the calls, results and runnable examples.

## Licence

MIT OR Apache-2.0.
