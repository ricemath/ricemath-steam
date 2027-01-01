# Ada water and steam functions

The native packages are generic over `Float` or `Long_Float` and return
records with `Ok`, `Value` and `Failure`. See [the Ada guide](../docs/ada.md)
for their units, ranges and measured inputs.

The ionization functions already have these Ada names:

| C header function | Ada function |
| --- | --- |
| `ionization_pkw` | `Generic_Ionization.Pkw (T, Rho)` |
| `ionization_pkw_pt` | `Generic_Ionization.Pkw_Pt (P, T)` |
| `ionization_pkw_saturated_liquid` | `Generic_Ionization.Pkw_Saturated_Liquid (T)` |

`ada/tests/pairs_tests.adb` replays `tests/data/ionization_reference.tsv` and
checks the pressure and saturation forms, including invalid inputs.

## Optional C library calls

`Ricemath_Steam.C_API` provides `Function_Count`, `Function_Id`,
`Function_Shape`, `Call_Batch`, `Call_Batch_Stats`, `Summary_Merge`,
`Stats_Merge` and `Steam_State`. This package links to the release C library;
the native generic packages still work independently. The calls use C doubles
(`Interfaces.C.double`), sizes and status codes from the C headers.

`Function_Id (Interfaces.C.To_C ("ionization_pkw"))` returns the registry id;
`Function_Shape` gives its input and output column counts. Names must be NUL
terminated. Unknown names return -4, unknown ids -1, null pointers -2,
invalid column lengths -3 and invalid statistics setup -5.

`Call_Batch` takes the addresses of `Addresses` arrays of column pointers,
a `Counts` array of input lengths, and a `Codes` array of row statuses.
Input lengths are the row count or 1 for broadcast. Each result column holds
the row count of doubles. State columns are p, t, rho, v, u, h, s, cp, cv, w.
A failed row has NaN results and status 1 (invalid input), 2 (out of range)
or 3 (no value); good rows have status 0. Setup errors precede output writes.

`Call_Batch_Stats` can omit outputs with `System.Null_Address` and collect
statistics alone. Initialize `Bulk_Stats.Size` to
`Bulk_Stats'Size / System.Storage_Unit`; its `Total` summary is filled by
the call. Limits, histogram bins and groups use caller-owned arrays.
`First_Row` gives the global row offset, including the index into group ids.
`Summary_Merge` and `Stats_Merge` join complete records returned by the
library; preserve their private state and use matching statistics shapes.
Variance is sample variance. Empty summaries have undefined numeric fields;
check `Count`, `Has_Min` and `Has_Max` before reading them. Each array and
record must remain alive throughout the call, with no writable overlap.

```ada
with Ricemath_Steam.C_API;
--  In a declaration section:
package C renames Ricemath_Steam.C_API;
Answer : aliased C.Whole_State;
Detail : aliased C.Error_Detail;
Status : C.Code;
--  In the statement sequence:
Status := C.Steam_State (1.0, 300.0, Answer'Access, Detail'Access);
```

`Steam_State` takes MPa and K. On success, `Answer` holds phase (1 liquid,
2 vapor, 3 supercritical), IF97 region, `Properties`, viscosity and optional
saturation and conductivity fields. Read optional values only when their
`Has_*` flag is 1. A nonzero status leaves the output unchanged; `Detail`
contains this call's error. Passing a null detail pointer is allowed.
This whole-state record differs from `Generic_By_Name.State_From`, which
returns only the thermodynamic properties. Its temperature limit is
1173.15 K; region 3 below 647.096 K requires a density input instead.

Build and run the native tests from the repository root:

```sh
gprbuild -P ada/tests/ricemath_steam_tests.gpr -j2
ada/tests/obj/tests/test_runner
```

For the optional C API replay, build the C library first:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-steam-capi
gprbuild -P ada/tests/c_api_tests.gpr -XRICEMATH_ADA_OBJ="$PWD/target/ada-c-api" -j2
target/ada-c-api/c-api/c_api_replay
```

The replay uses `tests/data/ionization_reference.tsv` and
`tests/data/state_pairs.tsv`. It also checks broadcasting, row failures,
setup errors, statistics-only calls, limits, bins, groups and chunk merges.
