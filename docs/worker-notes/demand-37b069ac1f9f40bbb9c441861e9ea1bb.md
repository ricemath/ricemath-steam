# STEAM-LINT-CLEAR-ALL
- Plan: remove the NOLINT in harness.c by including a header (docs.h) instead of docs.c; drop its baseline line.
- src/lib.rs expect(unsafe_code) stays: check_lints.py requires it, std::arch needs unsafe, reason is at the site.
