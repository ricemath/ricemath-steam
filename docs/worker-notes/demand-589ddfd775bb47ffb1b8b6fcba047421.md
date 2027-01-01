I will inspect the 16 named functions and their existing uncertainty forms or indexed reasons.
I will add only missing forms, tests, and documentation required by the work packet.
I will run focused Rust and generator checks; the factory owns the full gate run.
Inspection found six missing scalar forms and eight state forms; started with a failing API test and added the specified slope method. State results will reuse UncertainState so undefined wet fields remain unavailable.
The initial test failed because uncertain_rest did not exist. Added six generated scalar forms and eight state wrappers with per-field unavailable results; focused compilation and slope tests are running.
Corrected the state test import to select::UncertainState and the support helpers' visibility. Six scalar and eight state Monte Carlo tests are now running; checking generated indexes and documentation next.
All 14 Monte Carlo comparisons passed, but the state suite took 66.61 s. Replaced the five inverse-solver sampling tests with independent analytic forward-Jacobian checks to keep the new suite under one minute. Number-form completeness, bibliography, and library clippy pass.
The revised focused suite passes: 6 scalar Monte Carlo, 10 state/edge tests in 2.10 s, and 85 library tests. Clippy is clean. Added the function list, method derivation, bibliography entries, C export reasons, and generator gate part.
The plain-API coverage test found the missing scope rows; added a handwritten addendum without changing the generated seam data. Added a checked spec covering all 14 forms. mw-test is incompatible with Rust here (--collect-only passed to cargo); direct focused cargo runs provide verification.
