# X52: conductivity critical enhancement (lambda2): left out

## Status

Left out of ricemath-steam 0.1. No function for it exists under `src/`.

## What is left out

The critical enhancement lambda2 of the thermal conductivity of water (the term that makes the true
conductivity larger near the critical point). The crate provides only the background conductivity,
`thermal_conductivity_background(rho, t)`, which is the IAPWS 2011 form without lambda2.

## Reason

- Scope cut 3 in `PLAN.md` ("Scope cuts"): the critical enhancement lambda2 of the thermal conductivity
  is left out; the function name says `background`.
- Owner decision, question id `0f2d7677-8d73-48e5-8943-eeff78634029`, option 1: keep lambda2 out. Scope
  cut 3 stands. Do not build lambda2.

## Evidence

- `PLAN.md:48` (dated 2026-12-01): "3. The critical enhancement lambda2 of the thermal conductivity is
  left out; the function name says `background`."
- `PLAN.md:48-50`: the owner decision is recorded under scope cut 3, with the question id above.
- Search of `src/` for `lambda2`, "critical enhancement" and related names: no match. The only conductivity
  function is `thermal_conductivity_background`.

## For later tasks

Other languages and bindings read this file. Do not add lambda2 in any language without a new owner
decision that replaces question `0f2d7677-8d73-48e5-8943-eeff78634029`.

## C and wasm/TypeScript

Nothing is built for this part: lambda2 is left out, so no C ABI (`capi/`) or wasm/TypeScript export exists for it.

## Ada and Perl

Nothing is built for this part: lambda2 is left out, so no Ada port (`ada/`) or Perl binding (`perl/`) export exists for it.

## Ada and Perl

Nothing is built for this part: lambda2 is left out, so no Ada port (`ada/`) or Perl binding (`perl/`) export exists for it.

## MATLAB/Octave and Excel (Office.js and XLL)

Nothing is built for this part: lambda2 is left out, so no MATLAB/Octave (`matlab/`) or Excel (`excel/`, `excel-xll/`) function exists for it.

## Go

Nothing is built for this part: lambda2 is left out, so no Go function (`go/`) exists for it; no Go port is added.
