# Excel XLL add-in

The native add-in supplies `STEAM.*` worksheet functions for 64-bit Excel on Windows.
See the [XLL guide](../docs/excel-xll.md) for installation, units, errors and every function.

Property lookup is available as `STEAM.PROPERTY(output,input1,value1,input2,value2)`
using integer property codes, or `STEAM.PROPERTY_TEXT` using text names.
`STEAM.FUNCTION_COUNT()`, `STEAM.FUNCTION_ID(name)` and `STEAM.FUNCTION_SHAPE(id)`
expose the C bulk catalogue; shape returns a row of input and output counts.
`STEAM.VERSION()` returns the native library version.

The C `call_batch` API requires writable pointer arrays and result buffers.
`call_batch_stats` and `stats_merge` require pointer-backed statistics records;
`summary_merge` requires a record with private integer state. Worksheet cells cannot
pass these C buffers or records. Use a scalar UDF for each row. These exclusions
are recorded in [language coverage](../docs/language-coverage.md).

The gate cross-compiles `src/xll.c` and `tests/harness.c`, then runs the harness
under Wine. `tests/misc.h` tests metadata, generated property compatibility rows
from `tests/data/plain_api.txt`, and invalid worksheet arguments.
