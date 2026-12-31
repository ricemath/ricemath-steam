# Ada steam API

The native packages are generic over `Real` (`Float` or `Long_Float`).
Build and run the AUnit suite from the repository root:

```sh
gprbuild -P ada/tests/ricemath_steam_tests.gpr -XRICEMATH_ADA_OBJ="$PWD/target/ada-obj" -j2
target/ada-obj/tests/test_runner
```

`Ricemath_Steam.Generic_Ionization` provides `Pkw (T, Rho)`,
`Pkw_Pt (P, T)` and `Pkw_Saturated_Liquid (T)`, the Ada names for
`ionization_pkw`, `ionization_pkw_pt` and `ionization_pkw_saturated_liquid`.
They return a record with `Ok` and `Value` or `Failure`. Units are K,
kg/m^3 and MPa. Existing reference replay is in `tests/pairs_tests.adb`;
PT and saturation composition checks are in `tests/gaps_tests.adb`.

`Ricemath_Steam.Generic_Whole.Steam_State (P, T)` returns phase, region,
thermodynamic state, viscosity and optional saturation and conductivity
fields. Optional fields have `Present` and `Value`. Pressure is MPa,
temperature K; the other state units are those of IF97. Region 3 below
647.096 K requires a density input and returns an error. The viscosity
range limits temperature to 1173.15 K.

`Ricemath_Steam.Generic_Bulk` has `Function_Count`, `Function_Id`,
`Function_Shape` and `Call_Batch`. The 45 zero-based ids match the C
registry. Unknown names return -4; unknown shapes are `(0, 0)`.
Inputs are arrays of column access values; each column has the row count
or one element to broadcast. Outputs have the row count; null discards
a column. State columns are p, t, rho, v, u, h, s, cp, cv, w.
`Row_Status` determines the number of rows: 0 means success, 1 invalid
input, 2 out of range, 3 no value. A failed row writes NaN results.
A call error returns -1 (unknown id), -2 (null input), or -3 (shape or
length), before any output or status changes. Arrays may have any
positive lower bound, including empty arrays.

`Ricemath_Steam.Generic_Bulk_Stats` has its own `Bulk` instance and
`Call_Batch_Stats`, `Summary_Merge`, and `Stats_Merge`. Its `Statistics`
record carries a selected one-based column, zero-based first row,
limits, histogram edges/bins, and optional zero-based group ids.
Each call replaces the results and preserves settings. Null outputs
allow statistics without storing result columns. At most 16 limits and
64 groups are accepted. Bad settings and incompatible merges return -5
before writes. Histograms include the low edge and exclude the high
edge; equality to a limit counts at or above. Group ids are indexed by
global row. Failed rows count only as failures, including in groups.

`Summary` provides `N`, `Failed`, mean, sample variance, standard
deviation, minimum/maximum and their global rows. Mean and extremes
require `N > 0`; variance and standard deviation require `N > 1`.
Undefined fields remain zero; callers must check the count. Ties choose
the earliest row. `M2` is internal merge state and must be preserved.
Merging can change the last bits of mean and variance. Replay and edge
checks for these APIs are in `tests/gaps_tests.adb`, using the generated
`tests/data/state_pairs.tsv` data without changing any fixture.

The full guide is [docs/ada.md](../docs/ada.md).
