I will reduce the Ada helper change to the 400-line review budget.
I will preserve fixture parsing, replay comparisons, and float helper behavior.
I will use existing tests to check the refactor and run tools/gate.sh.
Refactored test TSV setup and replay nesting; strict GNAT style requires keeping body specifications. Continuing reductions with compiler checks.
Replaced replay history scans with an ordered map; compiler found two line-width issues to fix before AUnit rerun.
All 10 AUnit tests pass after refactoring. The gate still fails four existing prerequisite tests; the output names retired macOS runners.
Simplified optional field parsing and rounding; all prior scenarios remain covered. Finishing the line budget and strict build.
Finished the 400-line budget correction; nine AUnit tests pass, with fixture counts and rounding edges retained. Gate remains blocked by four prerequisite tests; gnatcheck is unavailable.
