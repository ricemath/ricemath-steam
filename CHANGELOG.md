# Changelog

## Unreleased

- Python ctypes package `python/ricemath_steam`, thread checks and checked example in `docs/python.md` (not published, no wheel).
- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_steam.h`, every function in f64 and f32, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/steam.js`, with `docs/wasm.md` (not published).

## 0.1.0 (not yet published)

- Water and steam states: `region1`, `region2`, `region3` (density and temperature), and `region5`.
- Saturation line: `saturation_pressure` and `saturation_temperature`.
- Region 2/3 boundary: `b23_pressure` and `b23_temperature`.
- Region selection and states: `region_of`, `state_pt`, `saturated_liquid`, and `saturated_vapor`.
  `state_pt` rejects region 3; saturated states stop at 623.15 K.
- Transport and surface properties: `viscosity` (industrial form), `thermal_conductivity_background`
  (without critical enhancement), and `surface_tension`.
- Shared `Float`, `Error`, and `State` API for f32 and f64, with computation in f64, `no_std`, no
  allocation, and transcendental math through `libm`.
- Oracle fixtures (mpmath routes O/S), release verification values (route T), property tests (route P),
  fixture integrity checks, and lint standard v1 in the gate.
- [Validation report](docs/validation-report.json): measured route O errors for all 15 functions and
  both float types; maxima in README.md and PLAN.md. The gate reproduces and compares the report.
- Release metadata and an owner checklist for the first publish. Publishing remains disabled.
