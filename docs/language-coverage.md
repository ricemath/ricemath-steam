# Which functions each language has

Each language folder of this library should have the same functions as the C header.
Some functions are not in a language yet. A tool compares the names in the C header with the
sources of each language, and the list of functions that are not written yet is in
`tools/language_gaps/LANGUAGE.txt`. Each language list only becomes shorter. A function that
cannot be in a language has a row in the table below with the reason.

| language | function | reason |
| --- | --- | --- |
| excel | call_batch | The C interface takes arrays of pointers, caller-owned output buffers and per-row status buffers; Office.js cells accept values or rectangular spill arrays, not native buffer addresses. Use the named STEAM worksheet functions for individual inputs. |
| excel | call_batch_stats | The C interface combines pointer-based batch buffers with a mutable statistics record containing histogram and group buffers; the worksheet interface has no native buffer or statistics-record cell type. |
| excel | stats_merge | This mutates a C statistics record with pointers to limit, histogram and group buffers; Office.js worksheet arguments cannot carry that native record or its buffer ownership. |
| excel | steam_state | The whole-state result is a nested record with phase text, a state record and optional properties. The worksheet interface supports scalar numbers and rectangular numeric spill arrays, not this record; use the separate state and property functions. |
| excel | summary_merge | This mutates a C summary record containing counts, moments and row indexes. The worksheet interface has no summary-record argument or mutable native-record cell type. |
| excel | thermal_conductivity | The wasm plain dispatcher exposes only background and density/temperature conductivity. STEAM.PROPERTY uses the density form with its narrower temperature range, so it cannot reproduce the full pressure/temperature C function. |
| excel | thermal_conductivity_propagate | The wasm uncertainty dispatcher does not expose pressure/temperature conductivity or a covariance input. STEAM.PROPERTY returns a plain scalar; applying density uncertainty would lose pressure/temperature correlations. |
| excel | thermal_conductivity_u | The wasm uncertainty dispatcher does not expose pressure/temperature conductivity. STEAM.PROPERTY accepts plain numeric inputs only; THERMAL_CONDUCTIVITY_RHO_T_U takes density uncertainty and cannot preserve pressure/temperature correlations. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
