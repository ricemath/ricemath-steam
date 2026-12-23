# X52: conductivity critical enhancement (lambda2): built

## Status

Built on 2026-12-22 (row STEAM-CONDUCTIVITY-CRITICAL-RS). The owner lifted scope cut 3 of `PLAN.md`.
Source: IAPWS R15-11, `docs/sources/iapws-thcond.pdf` (see `PROVENANCE.md`).

## New signatures (module `src/conductivity_critical.rs`, spec `spec/conductivity_critical.yaml`)

```text
pub fn thermal_conductivity<T: Float>(p: T, t: T) -> Result<T, Error>
pub fn thermal_conductivity_rho_t<T: Float>(rho: T, t: T) -> Result<T, Error>
```

Units: p in MPa, rho in kg/m^3, t in K, result in W/(m K). `thermal_conductivity_background(rho, t)`
is unchanged; use it without lambda2 or for a density in any region.

## Left out, with the reason

- Density input outside region 3 (regions 1, 2): the release states the equation for (p, T) in the
  industrial form; `thermal_conductivity` covers those regions by pressure.
- The general and scientific form (IAPWS-95 for cp, cv and zeta): IAPWS-95 is not in the crate (scope cut 1).
- Region 4 (two-phase) input: not a single-phase state.
- Other language bindings: separate work. C, Java, MATLAB, Octave and the Excel XLL now expose both conductivity functions with the binding precisions listed below.

## Evidence

Tables 7, 8 and 9 of the release agree within 2e-8 (relative); see `tests/conductivity_critical.rs`.

Binding precision: C and Java provide double and float; MATLAB and Octave provide double and single; the Excel XLL provides double only.

Native Go now exposes the functions in this note; see `go/README.md` and `go/additions_test.go`. Ada and WebAssembly additions remain pending.
