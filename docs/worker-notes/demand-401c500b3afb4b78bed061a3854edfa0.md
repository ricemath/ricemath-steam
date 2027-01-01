Implement the 24 requested Perl language gaps using the established FFI bindings.
Read repository and Perl rules, then check existing names before adding wrappers.
Add replay and edge-case coverage in Perl; regenerate only the Perl gap inventory.
Run focused language and coverage checks; leave the full gate to factory validation.
Inspected table bindings, uncertainty dispatch, native ABI and documentation coverage tests. Added the initial missing-callable test; next extend table and implement bulk ABI records.
- 2027-01-01T00:06:34Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-401c500b3afb4b78bed061a3854edfa0.md, perl/lib/Math/RiceMath/Steam.pm, perl/lib/Math/RiceMath/Steam/FFI.pm, perl/t/06-language-gaps.t.
Added callable coverage, scalar/state wrappers, whole-state ABI and bulk/statistics bindings. mw-test selects Cargo for this repository and cannot run prove arguments; direct focused prove passed the 22-callable check. Next run numerical replay and Perl lint.
Fixed pointer extraction: scalar_to_buffer returns the length in scalar context. Native batch/statistics smoke now succeeds, including limits, histograms and groups. Added replay, merges and bad-row tests; fixed the zero-row FFI array size.
Expanded replay to conductivity, ionization and state-pair generator data, with merges, broadcast, bad rows and optional fields. Chose an unambiguous state-pair row for inversion replay and adjusted the whole-state test to its documented range. Resolving strict Perl lint without exceptions; documenting all exports next.
