# Water and steam for MATLAB and Octave

See [the MATLAB and Octave guide](../docs/matlab.md) for installation, functions and examples.

`ricemath_steam_function_count()` returns the number of functions in the C bulk registry.
`ricemath_steam_stats_merge(a, b)` merges summaries when both bulk requests enable only
`Summary`; it also supports limits, histograms and groups of equal shape.

The MEX generator excludes `rm_steam_steam_state`: its combined record has a different
layout from the supported State struct. Call the individual property functions instead.
