# Which functions each language has

Each language folder of this library should have the same functions as the C header.
Some functions are not in a language yet. A tool compares the names in the C header with the
sources of each language, and the list of functions that are not written yet is in
`tools/language_gaps/LANGUAGE.txt`. Each language list only becomes shorter. A function that
cannot be in a language has a row in the table below with the reason.

| language | function | reason |
| --- | --- | --- |
<<<<<<< HEAD
| csharp | steam_state | The combined record is excluded by the binding's coverage contract; its individual property functions are available (csharp/README.md). |
| csharp | summary_merge | the name is Statistics.Merge; merge statistics requested with only summary enabled. |
| go | summary_merge | the name is steamcgo.StatsMerge; merge statistics requested with only Summary enabled. |
| java | steam_state | The combined record is excluded by the binding's coverage contract; its individual property functions are available (java/README.md). |
| java | summary_merge | the name is BulkStatistics.merge; merge statistics requested with only summary enabled. |
| matlab | steam_state | The MEX generator excludes the combined record because its result has a different layout from the supported State struct; call the individual property functions. |
| matlab | summary_merge | the name is ricemath_steam_stats_merge; merge statistics requested with only Summary enabled. |
=======
| cobol | region1_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the region1_propagate array ABI. |
| cobol | region2_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the region2_propagate array ABI. |
| cobol | region5_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the region5_propagate array ABI. |
| cobol | saturation_pressure_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the saturation_pressure_propagate array ABI. |
| cobol | saturation_temperature_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the saturation_temperature_propagate array ABI. |
| cobol | thermal_conductivity_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the thermal_conductivity_propagate array ABI. |
>>>>>>> 1b9f5f2794414d771b0c33db9a03fde277e99d3a

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
