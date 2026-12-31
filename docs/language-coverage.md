# Which functions each language has

Each language folder of this library should have the same functions as the C header.
Some functions are not in a language yet. A tool compares the names in the C header with the
sources of each language, and the list of functions that are not written yet is in
`tools/language_gaps/LANGUAGE.txt`. Each language list only becomes shorter. A function that
cannot be in a language has a row in the table below with the reason.

| language | function | reason |
| --- | --- | --- |
| excel-xll | call_batch | The C API requires caller-owned pointer arrays, output buffers and a mutable row-status buffer; worksheet arguments and return values do not expose writable C buffers. Use the scalar UDF on each worksheet row. |
| excel-xll | call_batch_stats | The C API takes a caller-owned statistics structure containing pointers to limits, histogram counts and groups, plus writable output buffers; this structure is not a worksheet value. |
| excel-xll | stats_merge | The C API mutates a statistics structure containing pointer-backed histogram and group buffers; worksheet cells cannot own or pass that C structure. |
| excel-xll | summary_merge | The C API mutates a summary record with private uint64 state needed for exact merging; worksheet cells cannot represent this opaque C record. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
