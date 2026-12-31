# Excel Office.js functions

The add-in registers custom functions in the `STEAM` namespace over the wasm
wrapper. Functions take worksheet values and return numbers or rectangular
numeric spill arrays. `_U` functions return rows of value, standard deviation
and note. See [the Excel guide](../docs/excel.md) for installation, units,
ranges, errors and the complete worksheet function list.

## C header coverage

Pressure/temperature `thermal_conductivity` has no wasm dispatcher entry.
`STEAM.PROPERTY("thermal_conductivity", "p", p, "t", t)` uses the density
form, whose temperature range is narrower than the C pressure/temperature
function. It is not an equivalent name. The conductivity fixture replay in
`tests/coverage.test.ts` checks the density form and demonstrates this boundary
using valid C pressure/temperature inputs.

`STEAM.FUNCTION_COUNT()` returns the size of the native bulk catalog.
`STEAM.FUNCTION_ID(name)` returns a zero-based id, or -4 for an unknown name.
`STEAM.FUNCTION_SHAPE(id)` spills the input and output counts in one row; an
invalid id gives `#VALUE!`. Names are case-sensitive. Catalog ids describe the
native bulk functions, not the worksheet registration order.

The C bulk calls and statistics merge functions use native
buffers, handles or mutable records that the worksheet interface does not expose.
The whole-state `steam_state` result is a nested record, while this interface
returns scalar numbers or rectangular numeric spills. Use the individual state
and property functions instead. Pressure/temperature conductivity uncertainty
and covariance propagation are absent from the wasm uncertainty dispatcher;
using density uncertainty instead would lose input correlations.

[Language coverage](../docs/language-coverage.md) records a separate technical
reason for each of these C functions. The coverage
tests check all eight entries and all three catalog helpers; the standard language checker verifies that the
Excel gap list contains no resolved entry. Other number forms remain in that list.

## Tests

From the repository root, with the wasm module and native replay results built:

```sh
RICEMATH_STEAM_WASM="$PWD/target/wasm/steam.wasm" RICEMATH_STEAM_RESULTS="$PWD/target/wasm/fixture_results_new.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
python3 -I tools/check_language_functions.py
```
