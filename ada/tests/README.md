Run the Ada tests from the repository root:

```sh
nice -n 10 gprbuild -j2 -P ada/tests/ricemath_steam_tests.gpr
nice -n 10 ada/tests/obj/tests/test_runner
```

AUnit is a test dependency. The library has no Alire dependency.

`Fixture_Reader.Read` reads the shared TSV files. `Parse` reads text in memory.
The reader keeps empty fields and source line numbers. A dash means absent.
`Number` returns a tag for NaN and each infinity. This avoids invalid Ada
floating-point objects under the strict validity switches.

Instantiate `Fixture_Replay` with `Float` or `Long_Float`. Pass a table, a
function name, and a callback to `Run`. The callback receives rounded numeric
arguments and special-value tags. It handles tagged arguments through the
function's input checks. It returns a scalar result or the named state field.
`Run` checks expected errors, route O, route T, and route P. It uses the
fixture row's tolerance and the result type's epsilon. It raises `Replay_Error`
if no rows match or a comparison fails.

`Ricemath_Steam.Generic_Float` widens arguments and narrows results. Its math
helpers operate on `Long_Float` through Ada elementary functions. Math
arguments must be within the elementary function's domain. Tests check
conversions for both types and math identities with fixture tolerances.
