# PLAN: ricemath-steam

Status: all rows of release 0.1 are done; the owner publishes. Nothing is published yet; the crate
keeps `publish = false`. See `docs/release-checklist-0.1.md` for the first publish.

Plan row: THERMO-2 (`ricemathplan/domains/thermo-thermo-chem.md`), crate `ricemath-steam`. Its note: "Verify
existing `seuif97` first; build only if trust gap".

## Why build it (the trust gap)

1. No package of `seuif97`, `if97` or CoolProp is on the build hosts and nothing may be downloaded, so the
   seed could not run them; the plan names `iapws` GPL-3, which this program may not read or use.
2. This crate is `no_std`, allocates nothing and takes `f32` and `f64` through one API (a microcontroller
   build is a gate step); the seed author knows no existing Rust IF97 crate with that set (not checked).
3. Every value is checked by fixtures: an mpmath oracle at 60 digits, a second route at 100 digits, and 97
   verification values of the releases, with a sha256 MANIFEST in the gate.
4. The same core can carry the ricemath C, WebAssembly, Go and Python bindings of later releases.
5. Provenance is written down: coefficients from the IAPWS releases (free documents), no ported code.

## Scope of release 0.1

Water and steam by IAPWS-IF97 and three IAPWS property releases, for `f32` and `f64`, `no_std`, no
allocation, no unsafe code. Units of IF97: p in MPa, T in K, rho in kg/m^3, v in m^3/kg, u and h in kJ/kg,
s, cp and cv in kJ/(kg K), w in m/s; viscosity in Pa s, conductivity in W/(m K), surface tension in N/m.

| Module | Functions | Row |
|---|---|---|
| `region1` | `region1(p, t) -> State` | seed |
| `region4` | `saturation_pressure(t)`, `saturation_temperature(p)` | seed |
| `region2` | `region2(p, t) -> State` | REGION-2-VAPOR |
| `region3` | `region3(rho, t) -> State` | REGION-3-DENSITY-TEMPERATURE |
| `region5` | `region5(p, t) -> State` | REGION-5-HIGH-TEMPERATURE |
| `b23` | `b23_pressure(t)`, `b23_temperature(p)` | B23-BOUNDARY |
| `surface` | `surface_tension(t)` | SURFACE-TENSION |
| `viscosity` | `viscosity(rho, t)` (IAPWS 2008, industrial form, mu2 = 1) | VISCOSITY-IAPWS-2008 |
| `conductivity` | `thermal_conductivity_background(rho, t)` (IAPWS 2011 without lambda2) | THERMAL-CONDUCTIVITY-BACKGROUND |
| `select` | `Region`, `region_of(p, t)`, `state_pt(p, t)`, `saturated_liquid(t)`, `saturated_vapor(t)` | REGION-SELECT-AND-PT-STATE |

`State<T>` (`#[non_exhaustive]`) holds `p, t, rho, v, u, h, s, cp, cv, w`.

## Scope cuts (decisions the owner can change)

1. IAPWS-95 is not in 0.1 (the plan row names it): IF97 first. It is a later release or the THERMO-3
   Helmholtz engine.
2. The backward equations of IF97 (T(p,h), T(p,s), p(h,s), the 2007 region 3 v(p,T) subregions) are not in
   0.1: the seed author does not recall their coefficients with the same safety. `state_pt` in region 3
   gives `Error::OutOfRange` (name `p`): region 3 needs the density.
3. The critical enhancement lambda2 of the thermal conductivity is left out; the function name says
   `background`. Near the critical point the true conductivity is larger. Owner decision (question
   0f2d7677-8d73-48e5-8943-eeff78634029, option 1): lambda2 stays out; scope cut 3 stands. Do not build lambda2.
4. The viscosity is the industrial form (mu2 = 1).
5. The supplementary metastable-vapor equation is now available as `region2_metastable(p, t)`
   for both float types; see `docs/expansion/x53-region-2-metastable-vapor.md` for its range and validation.
6. Units are those of IF97 (MPa, kJ), not pure SI (Pa, J).
7. The melting and sublimation pressures (IAPWS R14) are out of scope of 0.1 and later.
8. Separate Gibbs-derivative helper functions (for example the isobaric cubic expansion coefficient, the
   isothermal compressibility or the relative pressure coefficient as their own functions) are out of scope
   of 0.1 and later. The extra functions `region5_thermal_coefficients` and `thermal_coefficients_pt` give
   the isobaric expansion, the isothermal compressibility and the Joule-Thomson coefficient as one array.

## Extra functions (beyond the 15 functions of the table above)

The crate also has 15 extra functions (30 public functions in all). Each is called in the bindings (C,
WebAssembly, Go, Python) and tested in `tests/sverif.rs` and the module test files:

- `region3`: `region3_pt`, `saturated_liquid_region3`, `saturated_vapor_region3` (the saturated states
  from 623.15 K to the critical temperature, by region 3 saturation).
- `region4`: `saturation_pressure_slope`, `saturation_temperature_slope`, `vaporization_enthalpy`.
- `region5`: `region5_thermal_coefficients`, `region5_ph`, `region5_ps`.
- `select`: `state_ph`, `state_ps`, `thermal_coefficients_pt`, `quality_ph`, `quality_ps`,
  `wet_properties_px`.

`state_ph`, `state_ps`, `region5_ph` and `region5_ps` solve the forward equations by bisection; they are not
the IF97 backward equations.

## Design points

- G1. Errors: `Error::InvalidInput { name, reason }` (NaN, infinite, not > 0; a density of a transport
  property: < 0), `Error::OutOfRange { name, reason }` (outside the range of the equation), `Error::NoValue`
  (the result is not finite). The first bad argument in the order of the signature. One `#[non_exhaustive]`
  enum. The check `crate::error::check` rounds each bound to the type: an `f32` argument equal to the `f32`
  value of 623.15 is inside the range.
- G2. Float: the sealed trait `Float` for `f32` and `f64`. Every function converts its arguments to `f64`
  (exact), computes in `f64` and rounds each result to the type at the end. Reason (measured with the float
  mirror): the region 2 term sums run from about 1e-52 to 1e48 before they cancel; native `f32` gave errors
  of 6e4 units in the last place at 60 MPa. On a microcontroller without a double-precision unit this is
  software `f64`: correct, slower.
- G3. `no_std` without the default feature `std`, no allocation, `#![forbid(unsafe_code)]`, only `libm`.
- G4. Term sums (`src/series.rs`): a table `(I, J, n)` sorted by `I`; the sum and its five derivatives by
  Horner's rule in `x` over the groups of equal `I` and plain sums in `y`; integer powers by binary
  exponentiation. The float mirror of the generator follows this order of operations.
- G5. `State` from the Gibbs derivatives (`src/state.rs`, regions 1, 2, 5); region 3 writes its Helmholtz
  form in its own module. Each region module has `pub(crate) fn eval` without checks; the public function
  checks and calls it; `select` calls `eval`.
- G6. Region 4: the IF97 quadratic forms; T(p) by the root form without cancellation.
- G7. The regions do not check the side of the saturation line or of B23 (the equations extrapolate a little
  into the metastable states); `region_of` and `state_pt` choose the region.
- G8. Coefficients: typed by the seed author from memory, once in `tools/oracle/formulas.py`; the Rust tables
  and the stub docs were generated from that text. The generator stops when a recalled verification value
  of a release (route T, 97 values: IF97 regions 1, 2, 3, 5, 4, B23; viscosity; conductivity; surface
  tension) differs from the oracle by more than the half unit of its last printed digit. Two separate
  recalls agree on all 97 values. One recalled table value (surface tension at 573.15 K, 14.37 mN/m) did not
  agree (14.36) and was dropped from route T.

## Sources and validation routes

- Route O: mpmath at 60 digits of the analytic derivatives (plain term sums), rounded to f64.
- Route S: `mpmath.diff` of the same functions at 100 digits (numerical derivatives, no shared derivative
  code), or an inverse root solve (region 4, B23). The generator stops when O and S differ by more than
  `1e-45 * |o|` (B23: 1e-10, its two forms have rounded coefficients).
- Route T: the verification values of the releases, as printed (column `t`, half unit `tp`). There is no
  route X: `iapws` is GPL-3 and not installed; CoolProp is not installed.
- Route P: the column `mono` (monotonic groups: h along T, p along rho, the saturation line, B23, surface
  tension) and the property tests of each test file (h = u + p v, cp > cv > 0, round trips).
- The bound of each row: `|y - o| <= k eps scale`; `scale = |o|`, for u and h at least R T and for s at least
  R (they are 0 at the reference state); `k` is the smallest power of two at least 4 times the largest error
  of the float mirror over the rows of the key, and at least 16. Region 3 rows within 15 K of the critical
  temperature have their own `k` (cp there: `k = 2^24` in f64; it is ill-conditioned). The f32 file has
  `k = 16` everywhere (G2).

## Hard cases in the fixtures

Region 2 at 100 MPa above 863.15 K (the f32 range reason of G2); region 3 at the critical density 1 K above
the critical temperature; the saturation line and the surface tension at 647.096 K (an f32 argument there is
above the decimal value: tau < 0 gives 0); region 1 at its corners and at 273.15 K where u, h and s are near
0; regions 2 and 5 at 1e-6 MPa; the transport properties at rho = 0; the f32 values of the range bounds.

## Accuracy table

Measured route O errors from [the validation report](docs/validation-report.json):
`worst = |result - oracle| / (epsilon × scale)`, using the epsilon of the result type
and the fixture scale described in `PLAN.md`. These are scaled errors, not relative errors
or fractions of the allowed bound `k`. State functions show the maximum over all reported fields;
`region_of` reports zero for exact region classifications. Measurements cover fixture points,
not every input in the stated range. Region 3 near the critical point is ill-conditioned.

| Function | Largest route O f64 | Largest route O f32 |
|---|---:|---:|
| `region1` | `8.791e2` | `4.853e-1` |
| `region2` | `2.318e1` | `4.741e-1` |
| `region3` | `2.218e6` | `4.719e-1` |
| `region5` | `2.430e0` | `4.724e-1` |
| `saturation_pressure` | `3.001e1` | `3.690e-1` |
| `saturation_temperature` | `2.739e2` | `3.950e-1` |
| `b23_pressure` | `1.597e1` | `4.496e-1` |
| `b23_temperature` | `0.000e0` | `3.766e-1` |
| `region_of` | `0.000e0` | `0.000e0` |
| `state_pt` | `8.791e2` | `4.853e-1` |
| `saturated_liquid` | `1.493e3` | `4.713e-1` |
| `saturated_vapor` | `3.432e2` | `4.254e-1` |
| `surface_tension` | `2.141e2` | `3.548e-1` |
| `viscosity` | `4.867e1` | `4.038e-1` |
| `thermal_conductivity_background` | `2.050e2` | `4.517e-1` |

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances come from a float
mirror of the stated method in the generator, not from the code of the row. If a row cannot meet a tolerance
with a correct method, the author does not change the fixture and writes in the commit message: the
function, the fixture rows (arguments), the largest measured error in units of the fixture bound, and the
method used. The owner then decides on a new generator run.

## Rows

Key prefix `STEAM-`.

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, region 1, region 4, oracle, fixtures, stubs, specs, gate | - |
| REGION-2-VAPOR | `region2` | - |
| REGION-3-DENSITY-TEMPERATURE | `region3` | - |
| REGION-5-HIGH-TEMPERATURE | `region5` | - |
| B23-BOUNDARY | `b23` | - |
| SURFACE-TENSION | `surface` | - |
| VISCOSITY-IAPWS-2008 | `viscosity` | - |
| THERMAL-CONDUCTIVITY-BACKGROUND | `conductivity` | - |
| REGION-SELECT-AND-PT-STATE | `select` | region 2, region 5, B23 rows |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 15 functions in f64 and f32, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| STEAM-WASM-1 to -4 | WebAssembly module `wasm/`, JavaScript wrapper `wasm/js/`, gate steps (types check, fixture replay, example), docs/wasm.md | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Python ctypes package `python/ricemath_steam`, fixture replay, thread checks, example and docs/python.md (not published, no wheel) | C-LIBRARY-1 to -7 |
| EXTRA-FUNCTIONS | The 15 extra functions (see "Extra functions"): `region3_pt`, `saturated_liquid_region3`, `saturated_vapor_region3`, `saturation_pressure_slope`, `saturation_temperature_slope`, `vaporization_enthalpy`, `region5_thermal_coefficients`, `region5_ph`, `region5_ps`, `state_ph`, `state_ps`, `thermal_coefficients_pt`, `quality_ph`, `quality_ps`, `wet_properties_px`; fresh points and checks in `tests/sverif.rs` | region 3, region 4, region 5, select rows |

The seven rows without a dependency edit disjoint files (their own module, test and spec file) and run in
parallel. Only the seed and the report row edit `src/lib.rs` and `tools/gate.sh`; only the seed and the
release row edit `Cargo.toml`, `README.md` and `CHANGELOG.md`.

## Later, not in 0.1

IAPWS-95; the IF97 backward equations and region 3 v(p,T); the conductivity critical enhancement; the
melting and sublimation pressures (IAPWS R14); separate Gibbs-derivative helper
functions; dielectric constant and refractive index; IAPWS-08 seawater (THERMO-6 `ricemath-teos10`);
calculator pages; units.

## Not measured

- The validation report (`docs/validation-report.json`) and the accuracy table measure only the 15
  functions of the table in "Scope of release 0.1". The 15 extra functions have no fixture key and no route O
  measurement in the report: `region3_pt`, `saturated_liquid_region3`, `saturated_vapor_region3`,
  `saturation_pressure_slope`, `saturation_temperature_slope`, `vaporization_enthalpy`,
  `region5_thermal_coefficients`, `region5_ph`, `region5_ps`, `state_ph`, `state_ps`,
  `thermal_coefficients_pt`, `quality_ph`, `quality_ps`, `wet_properties_px`. They are checked by the fresh
  points, round trips and identities of `tests/sverif.rs`, not by the report.
- The accuracy of any input between the fixture points; speed.

## Not measured or not done in the seed

- No release document was read: every citation is `read: none` with locator `missing`.
- The tolerances of the stub functions are not yet met by crate code; the seed tests prove that the oracle
  values meet them and that broken values fail (`tests/replay_guard.rs`). The mirror uses numpy's `log`,
  `exp`, `power`; the crate uses `libm`; the factor 4 covers the difference.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. Speed is not measured.
