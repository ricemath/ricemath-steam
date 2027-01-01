# Which functions each language has

Each language folder of this library should have the same functions as the C header.
Some functions are not in a language yet. A tool compares the names in the C header with the
sources of each language, and the list of functions that are not written yet is in
`tools/language_gaps/LANGUAGE.txt`. Each language list only becomes shorter. A function that
cannot be in a language has a row in the table below with the reason.

| language | function | reason |
| --- | --- | --- |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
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
| cobol | region1_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the region1_propagate array ABI. |
| cobol | region2_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the region2_propagate array ABI. |
| cobol | region5_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the region5_propagate array ABI. |
| cobol | saturation_pressure_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the saturation_pressure_propagate array ABI. |
| cobol | saturation_temperature_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the saturation_temperature_propagate array ABI. |
| cobol | thermal_conductivity_u | GnuCOBOL CALL cannot pass the C rm_measured struct by value; use the thermal_conductivity_propagate array ABI. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
