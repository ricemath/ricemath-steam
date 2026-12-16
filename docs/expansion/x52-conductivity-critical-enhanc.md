# X52: thermal conductivity critical enhancement (lambda2): left out

Date: 2026-12-15. Branch: task/steam-x52-conductivity-critical-enhanc-rs-20261216-x. Crate: Rust only.

## Result

No new public function was built. The critical enhancement is left out of this crate for the reasons below.
No code, test or spec file was changed. This document is the only change.

## Functions named in the request

| Function | Status | Reason |
|---|---|---|
| Critical enhancement lambda2 of the thermal conductivity (IAPWS 2011 form) | left out | Recorded scope cut, and no permitted source for its coefficients (see below) |

## Evidence

1. Search of `src/` (grep for `critical`, `lambda2`, `conductivity`): the only critical-related items are the
   critical-temperature constants in `src/surface.rs` and the region 3 notes. No `lambda2` function exists.
   `src/conductivity.rs` states that the critical enhancement is not in release 0.1 (its module doc, the
   "Units of IF97" paragraph, the function doc).
2. `PLAN.md:48` (scope cut 3, 2026-12-01): "The critical enhancement lambda2 of the thermal conductivity is left
   out; the function name says `background`." `PLAN.md:189` lists the conductivity critical enhancement under
   "Later, not in 0.1". The owner can change a scope cut, but the request of 2026-12-15 does not say so.
3. `PROVENANCE.md:9` lists only the lambda0 and lambda1 coefficients of IAPWS R15-11 (2011). The status there is
   "recalled, not read". No row covers the lambda2 coefficients or their critical-enhancement equations.
4. `tools/oracle/formulas.py` holds only `COND_L1` and the background formula (lines 221 and 564 to 569). It has
   no lambda2 coefficients. `AGENTS.md` section 2 forbids typing coefficients or fixture values by hand, and
   section 4 forbids writing a locator that was not read.
5. The task requires independent reference values with a named source (step 4). This offline run has no source
   text for lambda2 and no reference table. Writing the coefficients from memory would break rules 1.2, 2.1 and 4.2
   of `AGENTS.md`, so none were written.

## What is needed to build it

- Owner decision: reverse scope cut 3 in `PLAN.md` (and record the decision), or keep it out.
- A source for the lambda2 equations and coefficients (the IAPWS R15-11 document, free, to be added to
  `PROVENANCE.md` with its licence first). Then the oracle must produce the reference values
  (`tools/oracle/formulas.py` and `gen_fixtures.py`, not by hand).
- Method: IAPWS R15-11 gives lambda2 as a function of density and temperature with the same `lambda0 * lambda1`
  base. Two published forms exist; only one should be built unless the owner asks for both. Name it with the
  method abbreviation in the function name.

## Later tasks

Other languages should treat `thermal_conductivity_background` as the only conductivity function until the
owner decides. This document is the record for them.
