I will implement the XLL documentation row within its four named paths.
First I will read the plan, provenance rules, XLL exports, and harness conventions.
I will add a failing harness document check, then document the registered functions and checked example.
I will verify mutation failures and run the declared gate; the launcher handles commits.
Read the plan, provenance, exports and gate; added the C document check first, sharing the existing single-translation-unit harness.
MinGW syntax checks pass; Windows Rust target is absent, so the actual Wine XLL run cannot build locally. Started the full gate and standalone XLL lint checks.
The exact document parser fails on the missing guide as required. Initial gate found the extra include lint exception would exceed the frozen baseline; removing that exception and checking the include convention before continuing.
