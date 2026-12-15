Review the Ada fixture reader, float helpers, replay helper, and tests.
Reduce the existing change to the requested 400-line budget without changing its behavior.
Keep edits within Ada files and this required work record.
Run the focused Ada tests and the declared repository gate.

Reduction progress: consolidated precision tests; next simplify reader and replay internals.
The focused build exposed strict Ada requirements for forward declarations; retain them while reducing shared setup. The repository gate fails in prerequisite regression tests before Ada.
Replaced unbounded per-field strings with the existing indefinite vector string type and made replay fail at the first bad row with its line number. Consolidated tests still cover both result precisions.
Ada source is reduced to the 400-line budget. Strict compilation and the shared AUnit suite are being checked again after the final reader changes.
Final: strict Ada build and all seven AUnit tests pass. Ada additions total 400 lines. The gate stops at four existing workflow prerequisite failures; gnatcheck is not installed. No out-of-scope fixes were made.
