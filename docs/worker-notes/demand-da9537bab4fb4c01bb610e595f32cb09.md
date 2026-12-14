Implement the Ada fixture reader, replay helper, and Float helpers within ada/.
Read the repository plan and provenance before using the reference code.
Write focused tests first, then run the Ada checks and project gate.
Keep fixture data and the task plan unchanged.
Tests first: the AUnit build failed on the absent helper packages as expected; added the reader and binary rounding helpers next.
Added first replay rejection test, then the O/T/P comparison rules; strict Ada compilation is now checking both implementations.
Strict compilation found only Ada layout issues so far; fixing them before running the focused AUnit suite.
All 10 AUnit tests passed. The full gate failed four existing prerequisite regression tests before the library checks. Added IEEE rounding boundary tests next.
