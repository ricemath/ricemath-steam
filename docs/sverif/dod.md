SVERIF definitions of done, written from the inputs only, 2026-12-06, base e3122e1

## Input limits

Read: PLAN.md (scope, scope cuts, design points, routes, "Later, not in 0.1"), every file of spec/ (18), PROVENANCE.md, and signature lines only (`grep` on `pub fn`, `pub use`, `pub mod`) of src/, the C header, wasm/js/steam.d.ts, `go/*.go`, `go/cgo/*.go` and python/ricemath_steam/. Not read: function bodies, tests/, capi/tests/, go tests, python tests, tools/oracle/. No test was run.

- SKIPPED: upstream IAPWS releases (R7-97, R12-08, R15-11, R1-76) are not on the machine and PROVENANCE.md says the seed author did not read them. No download was tried (the row allows one; the statements below do not need it). The upstream function names come from the spec fields and PLAN.md. Route X (iapws, CoolProp) is not available and must not be read (iapws is GPL-3). Where a statement says "upstream", SVERIF-2 uses the release equations through the oracle (route O) and the printed release verification values (route T).
- Every spec has `citations.read: none`, `locator: missing`. A check of a citation can only test that the field is honest (D6.7), not that a page is right.
- PLAN.md scope table lists 15 functions in 10 modules. The specs and the C header list more (backward and saturation extras, see D1.2). PLAN.md "Later" still names Go, Python and wasm as later; owner decisions 13, 41 put them in the bar, so that sentence is at most a doc finding.
- Units: IF97 (MPa, K, kg/m^3, kJ, W/(m K), Pa s, N/m). Float rule G2: compute in f64, round once.

Column "Check": O = fresh oracle point (not in tests/fixtures/ or tests/data/), T = release verification value, P = property, R = read of a file, C = command.

## D1 Scope complete

| Id | Statement | Input | Check |
|---|---|---|---|
| D1.1 | Each of the 15 functions of the PLAN.md table exists with the spec signature (generic over `Float`): region1, region2, region3, region5, saturation_pressure, saturation_temperature, b23_pressure, b23_temperature, surface_tension, viscosity, thermal_conductivity_background, region_of, state_pt, saturated_liquid, saturated_vapor | PLAN.md lines 24-35; spec `signatures` | C: `grep -n 'pub fn' src/*.rs`, compare each line with spec text |
| D1.2 | Each extra function named by a spec exists with the spec signature: region3_pt, saturated_liquid_region3, saturated_vapor_region3, saturation_pressure_slope, saturation_temperature_slope, vaporization_enthalpy, region5_thermal_coefficients, region5_ph, region5_ps, state_ph, state_ps, thermal_coefficients_pt, quality_ph, quality_ps, wet_properties_px | spec region3_pt, saturation_region3, saturation_slope, region5_*, state_ph, thermal_coefficients, wet_steam | C: same grep |
| D1.3 | The module of each function is the spec `module` (for example region3_pt in region3, state_ph and quality_ph in select, the slopes in region4) | spec `module` | C: `grep -n 'pub fn' src/<module>.rs` |
| D1.4 | `State<T>` is `#[non_exhaustive]` and holds p, t, rho, v, u, h, s, cp, cv, w | PLAN.md line 37 | R: src/state.rs struct line and attribute |
| D1.5 | `Region` has the variants One, Two, Three, Five and is documented per variant; `Error` is one `#[non_exhaustive]` enum with InvalidInput{name,reason}, OutOfRange{name,reason}, NoValue{reason} | PLAN.md G1; src/select.rs line 12 | R: `grep -n 'non_exhaustive\|enum' src/error.rs src/select.rs` |
| D1.6 | `Float` is sealed and implemented for f32 and f64 only; every function of D1.1-D1.2 is generic over it (`types: [f32, f64]` in all 18 specs) | PLAN.md G2; spec `types` | C: a Rust call with f32 and f64 per function; a third type must not compile |
| D1.7 | The crate root re-exports the functions of the PLAN.md table (`pub use`) and `VERSION`; the D1.2 functions are reachable by a public path (`ricemath_steam::<module>::<fn>`) | src/lib.rs lines 53-81 | R + C: `grep -n 'pub use\|pub mod' src/lib.rs`. Finding if D1.2 names are neither re-exported nor documented as module paths (today only the table functions are re-exported) |
| D1.8 | No `todo!`, `unimplemented!`, `unreachable!` with a stub text, "stub" error, or `status: planned` remains | task D1 | C: `grep -rn 'todo!\|unimplemented!\|stub' src/ capi/src wasm/src`; `grep -l 'status: planned' spec/*.yaml` is empty |
| D1.9 | All 18 specs have `status: implemented`, and `tools/check_specs.py` style check passes through the gate | spec files | C: `grep -h '^status:' spec/*.yaml \| sort \| uniq -c` |
| D1.10 | Upstream IF97 items in scope: regions 1, 2, 3, 4, 5, the B23 equation, the region 3 (p,T) inversion, saturated states above 623.15 K, quality, thermal coefficients | PLAN.md, specs | R: each has a module function (D1.1, D1.2) |
| D1.11 | Upstream items excluded with the PLAN.md reason: IAPWS-95 (cut 1); backward T(p,h), T(p,s), p(h,s) of IF97 and region 3 v(p,T) subregions (cut 2, "Later"); lambda2 critical enhancement (cut 3); viscosity mu2 critical enhancement (cut 4); metastable-vapor equation of region 2 (cut 5); dielectric constant, refractive index, IAPWS-08 seawater (Later) | PLAN.md lines 41-50, 167-170 | R: each name is in the PLAN.md list; no public function of the crate implements it (`grep` on `pub fn`) |
| D1.12 | Items in neither list (SVERIF-2 confirms): the melting and sublimation pressures (IAPWS R14), the ideal-gas and Gibbs-derivative helper properties of IF97 (isobaric cubic expansion, isothermal stress coefficient, relative pressure coefficient, isothermal compressibility as separate functions), the region 3 / region 4 saturation line used above 623.15 K (now covered by D1.2). Each unlisted item is a PLAN.md doc finding, not a code finding | upstream names, not read | R: PLAN.md text against this list |
| D1.13 | PLAN.md "Later" and scope cuts 2 and 5 are consistent with the code: backward functions region5_ph, region5_ps, state_ph, state_ps and saturated states above 623.15 K now exist, so the PLAN.md sentence "not in 0.1" is a doc finding unless a later row records the change | PLAN.md 41-50 vs D1.2 | R: PLAN.md rows list (lines 142-166) names the rows of D1.2 |
| D1.14 | The Rust, C, wasm, Go pure, Go cgo and Python surfaces all exist on the base | row text D5 | C: `ls capi wasm go go/cgo python/ricemath_steam` |

## D2 Formula correct

| Id | Statement | Input | Check |
|---|---|---|---|
| D2.1 | region1(p,t) equals the IF97 region 1 Gibbs form (pi = p/16.53, tau = 1386/t, n(7.1-pi)^I(tau-1.222)^J) for v, u, h, s, cp, cv, w at 20 new points, in the spec tolerance | spec region1 formula | O: 20 fresh mpmath points (60 digits) over 0 < p <= 100, 273.15 <= t <= 623.15 |
| D2.2 | region1 agrees with the three release verification states (v, u, h, s, cp, w) to the printed half digit | spec region1 route T | T: release table values read from the release, not from the crate |
| D2.3 | region2(p,t) equals the region 2 form (ideal part + residual, pi = p, tau = 540/t) at 20 new points, including p = 100 MPa, T > 863.15 K | spec region2 | O |
| D2.4 | region2 agrees with the three release verification states | spec region2 route T | T |
| D2.5 | region3(rho,t) equals the Helmholtz form (delta = rho/322, tau = 647.096/t) at 20 new points including within 15 K of critical | spec region3 | O |
| D2.6 | region3 agrees with the three release verification states (p, u, h, s, cp, w) | spec region3 route T | T |
| D2.7 | region5(p,t) equals the region 5 Gibbs form (tau = 1000/t) at 20 new points up to 2273.15 K | spec region5 | O |
| D2.8 | region5 agrees with the three release verification states | spec region5 route T | T |
| D2.9 | saturation_pressure(t) equals the root of the implicit quadratic at 20 new t and the release values at 300, 500, 600 K; saturation_temperature(p) equals the root at 20 new p and the release values at 0.1, 1, 10 MPa | spec region4 | O + T |
| D2.10 | b23_pressure(t) and b23_temperature(p) match the release verification values (623.15 K, 100 MPa pair) and the inverse root at new points to 1e-10 relative | spec b23 | O + T |
| D2.11 | surface_tension(t) equals 0.2358 tau^1.256 (1 - 0.625 tau) at 10 new points; the release table value at 300 K and 400 K as printed | spec surface | O + T (the recalled 573.15 K value 14.37 mN/m was dropped by the seed as wrong: SVERIF-2 reads the release value, or marks SKIPPED) |
| D2.12 | viscosity(rho,t) equals mu0 mu1 with mu2 = 1 at 20 new points, and the release check values (industrial form) at the release points | spec viscosity | O + T |
| D2.13 | thermal_conductivity_background equals lambda0 lambda1 at 20 new points; the four release check values with lambda2 = 0 | spec conductivity | O + T |
| D2.14 | region3_pt(p,t) returns the lower end of the density bracket whose region 3 pressure equals p, at 10 new points above 647.096 K; pressure of the returned state equals p to the bisect step | spec region3_pt | O: independent 60-digit root |
| D2.15 | saturated_liquid_region3 and saturated_vapor_region3 give the densities where region 3 pressure equals p_s(t), for 10 new t in 623.15 to 647.0 K | spec saturation_region3 | O |
| D2.16 | saturated_liquid(t), saturated_vapor(t) equal region1 and region2 at (p_s(t), t) for 10 new t in 273.15 to 623.15 K | spec select | O + P: field equality |
| D2.17 | saturation_pressure_slope and saturation_temperature_slope equal the implicit derivative of region 4 at 10 new points; check against `mpmath.diff` | spec saturation_slope | O |
| D2.18 | vaporization_enthalpy(t) = h_vapor - h_liquid at saturation for 10 new t up to 623.15 K | spec saturation_slope | O |
| D2.19 | region5_thermal_coefficients and thermal_coefficients_pt give alpha, kappa, mu by the Gibbs derivative formulas of the spec at 10 new points each | spec region5_coefficients, thermal_coefficients | O |
| D2.20 | region5_ph, region5_ps, state_ph, state_ps return the lower of two adjacent f64 temperatures whose forward value brackets the target; forward evaluation of the result gives the target within one step | spec region5_inverse, state_ph | O: new targets from fresh forward states |
| D2.21 | quality_ph, quality_ps, wet_properties_px: x = (h - h_l)/(h_v - h_l) and the linear mixing of v, u, h, s from region 1 and region 2 at saturation | spec wet_steam | O: 10 new points each |
| D2.22 | The f32 result is the f64 result rounded once (no f32 arithmetic inside), for every function of D1.1-D1.2 at 5 new points each | PLAN.md G2 | P: `f32::from(f64 result) == f32 result` bit for bit |
| D2.23 | Each tolerance used by SVERIF-2 is the spec one: `|y - o| <= k eps scale`, k a power of two >= 16 (f32 file k = 16); region 3 within 15 K of critical has its own k | PLAN.md "Sources and validation routes" | R: fixture header of values.tsv |
| D2.24 | Region 3 saturation and critical anchors: the critical point (22.064 MPa, 647.096 K) gives saturation_pressure(647.096) = 22.064 and region3 rho = 322 gives the release critical state | spec region4 route P, PLAN.md hard cases | O + T |

## D3 Edges

| Id | Statement | Input | Check |
|---|---|---|---|
| D3.1 | For each of the 30 public function inputs (all float arguments of D1.1-D1.2), NaN returns `Error::InvalidInput` naming the first bad argument in signature order | PLAN.md G1 | P: loop over functions in f32 and f64 |
| D3.2 | Same for +infinity and -infinity: InvalidInput | G1 | P |
| D3.3 | 0 and negative values: InvalidInput for p, rho (transport: rho = 0 valid, rho < 0 invalid), t, x where the range note says not > 0 | PLAN.md G1; spec range_note | P |
| D3.4 | Subnormal and the smallest positive value: p = 1e-300 or f32 subnormal gives OutOfRange or a finite state, never NaN or a panic | task D3 | P |
| D3.5 | The largest finite value (f64::MAX, f32::MAX) gives OutOfRange (name of the argument), never a finite wrong number | task D3 | P |
| D3.6 | Each range end of the range notes is accepted and the value just beyond it is OutOfRange: region1 p 100, t 273.15, 623.15; region2 t 273.15, 1073.15; region3 t 623.15, 863.15; region5 p 50, t 1073.15, 2273.15; region4 t 273.15, 647.096, p 0.000611213, 22.064; b23 t 623.15, 863.15, p 16.5291643, 100; surface t 273.15, 647.096; viscosity and conductivity t 273.15, 1173.15; saturation_region3 t 623.15, 647.0; region3_pt t 647.096, 863.15, p 100 | all specs `range_note` | P: one test per bound, using `nextafter` |
| D3.7 | An f32 argument equal to the f32 rounding of a bound is inside the range (623.15, 863.15, 647.096, 1073.15, 2273.15) | PLAN.md G1 | P: f32 value of each bound accepted |
| D3.8 | surface_tension and the saturation line at the f32 value of 647.096 (above the decimal value, tau < 0) give 0 / the critical value, not an error or NaN | PLAN.md "Hard cases" | P |
| D3.9 | region_of branch switch: below the saturation line to 623.15 K gives One; above gives Two; between 623.15 and 863.15 K B23 splits Two and Three; above 863.15 K to 1073.15 K gives Two; 1073.15 to 2273.15 K and p <= 50 gives Five; p > 50 above 1073.15 K gives OutOfRange | spec select formula, range_note | P: points 1e-4 above and below each boundary |
| D3.10 | state_pt in region 3 returns `OutOfRange` with name `p` (region 3 needs the density) | PLAN.md cut 2 | P |
| D3.11 | state_pt equals region1, region2 or region5 at the same point, bit for bit, for each region | spec select route P | P |
| D3.12 | region_of at the 4 corners and at exact boundary values gives a stated class or an error, and does not depend on the f32 or f64 type except through rounded bounds | spec select | P |
| D3.13 | region2 at 100 MPa above 863.15 K in f32 stays finite and within the f32 bound (hard case: term sums from 1e-52 to 1e48) | PLAN.md "Hard cases" | O |
| D3.14 | Region 3 at the critical density 1 K above critical temperature: finite, within its own k | PLAN.md "Hard cases" | O |
| D3.15 | region1 at 273.15 K, u, h, s near 0: error scale uses R T and R (no relative-error failure) | PLAN.md accuracy rules | O |
| D3.16 | region2 and region5 at 1e-6 MPa: ideal-gas limit, finite | PLAN.md "Hard cases" | O + P: p v = R t within 1e-6 |
| D3.17 | viscosity and conductivity at rho = 0 return the dilute-gas value (rises with t), positive | spec conductivity route P | O + P |
| D3.18 | f32 overflow or loss where f64 is fine: a result that is finite in f64 but above f32::MAX returns `NoValue` or `OutOfRange`, not infinity | task D3, G1 | P: scan the range ends in f32 for infinite output |
| D3.19 | Each of the three Error variants is reachable from a public call: InvalidInput (NaN), OutOfRange (p too large), NoValue (a call whose result is not finite, for example region5_thermal_coefficients at an input with nonfinite result as the spec test names) | PLAN.md G1; spec region5_coefficients route P | P: one call per variant; if NoValue has no public trigger, finding |
| D3.20 | The error `name` is the first bad argument in signature order for two-argument functions (both bad: names the first) | PLAN.md G1 | P |
| D3.21 | Inverse functions: target h or s at the forward value of the lower bound and upper bound is accepted, just outside is OutOfRange; non-finite h or s is InvalidInput | spec region5_inverse, state_ph range_note | P |
| D3.22 | state_ph and state_ps reject the two-phase and region 3 cases (excluded by range_note) with OutOfRange; quality_ph and quality_ps give 0 at the saturated liquid and 1 at the saturated vapor, error outside [0,1] states | spec state_ph, wet_steam | P |
| D3.23 | wet_properties_px: x = 0 gives the saturated liquid, x = 1 the vapor, x outside [0,1] OutOfRange | spec wet_steam range_note | P |

## D4 Properties

| Id | Statement | Input | Check |
|---|---|---|---|
| D4.1 | h = u + p v for every state function of regions 1, 2, 3, 5, state_pt, saturated_* (SI scale: p in MPa, v in m^3/kg, so p*1000*v in kJ/kg) | spec region1-region5 route P | P: 200 random points per region, relative 1e-12 (f64) |
| D4.2 | rho v = 1 for every state | spec region1 route P | P |
| D4.3 | cp > cv > 0 in every region at every in-range point | spec route P | P |
| D4.4 | h rises with t at fixed p in regions 1, 2, 5; p rises with rho at fixed t in region 3 (away from the critical point) | spec route P | P |
| D4.5 | saturation_pressure rises with t; saturation_temperature rises with p; the round trip t -> p -> t returns t to 1e-9 relative; also for b23 | spec region4, b23 route P | P |
| D4.6 | surface_tension falls with t and is 0 at 647.096 K; positive below | spec surface | P |
| D4.7 | Clapeyron: dp_s/dT = (h_v - h_l) / (T (v_v - v_l)) within the spec tolerance for the slope and vaporization_enthalpy at 10 t | spec saturation_slope route T | P |
| D4.8 | saturation_temperature_slope(p) times saturation_pressure_slope(t) = 1 at t = saturation_temperature(p) | spec saturation_slope route P | P |
| D4.9 | vaporization_enthalpy falls with t and is positive up to 623.15 K | spec saturation_slope route P | P |
| D4.10 | saturated liquid and vapor have equal p and t; liquid h rises with t; rho_l > 322 > rho_v above 623.15 K; rho_l falls and rho_v rises with t | spec select, saturation_region3 route P | P |
| D4.11 | Continuity at the junction 623.15 K: saturated_liquid_region3 and saturated_vapor_region3 agree with saturated_liquid, saturated_vapor in rho, h, s | spec saturation_region3 route T | P |
| D4.12 | Round trips: state_ph(p, state_pt(p,t).h) returns t within one adjacent step; the same for state_ps, region5_ph, region5_ps; region3_pt(p, t).rho fed to region3 gives pressure p | spec state_ph, region5_inverse, region3_pt | P: 100 random points each |
| D4.13 | Thermal coefficients: alpha > 0 and kappa > 0 for steam; in the ideal-gas limit alpha = 1/t, kappa = 1/p, mu -> 0 | spec region5_coefficients route P | P |
| D4.14 | cp - cv = t v alpha^2 / kappa (thermodynamic identity) within 1e-9 at points in regions 1, 2, 5 | spec release identity | P |
| D4.15 | Quality: x is linear in h between h_l and h_v at fixed p; the mixture h and s of wet_properties_px equal (1-x) h_l + x h_v; same for v | spec wet_steam formula | P |
| D4.16 | Conservation closure: the mixture v, u, h, s of wet_properties_px at x = 0.5 equals the mean of the saturated liquid and vapor states | spec wet_steam | P |
| D4.17 | Viscosity and conductivity are positive and finite over the range; at fixed rho > 0 they rise with t in the gas range | spec viscosity, conductivity | P |
| D4.18 | Monotone and symmetric inputs: `region_of` never changes class between two points with the same p and t in f32 and f64 except at rounded bounds | spec select | P |
| D4.19 | Determinism: two calls with the same inputs return bit-identical results (no global state, `no_std`) | PLAN.md G3 | P |
| D4.20 | Limits: region1 at t -> 273.15 K, p -> 0 gives a liquid with v near 0.001 m^3/kg; region 2 at p -> 0 gives ideal gas h(t) independent of p | PLAN.md hard cases | P |

## D5 Bindings agree

Surfaces present on the base: C (capi/include/ricemath_steam.h, 30 functions with the `_f32` twin each, 60 entry points, plus `rm_steam_error_kind`, `rm_steam_error_kind_name`, `rm_steam_version`), wasm (wasm/js/steam.js, steam.d.ts, 30 camelCase methods and `call`), Go pure (go/, 30 generic functions), Go cgo (go/cgo/, 15 functions with F32 twin, 30 entry points), Python ctypes (python/ricemath_steam/, `FUNCTIONS` and `_f32` twins).

| Id | Statement | Input | Check |
|---|---|---|---|
| D5.1 | C exposes each function of D1.1-D1.2 as `rm_steam_<name>` and `rm_steam_<name>_f32`; result by out pointer; status int32 | capi/include/ricemath_steam.h lines 42-105 | C: `grep -c 'rm_steam_' header`, compare name set with src |
| D5.2 | C maps each Error variant to a code: OK 0, INVALID_INPUT 1, OUT_OF_RANGE 2, NO_VALUE 3, NULL_POINTER 4, PANIC 5, UNKNOWN_ERROR 6; `rm_steam_error_kind` and `_name` give a stable name per code; the detail record has the argument name (flags EXPECTED, FOUND, INDEX, EXPECTED_VALUE, FOUND_VALUE) | header lines 22-37 | P: C call with NaN, out of range, NULL out pointer; read code and detail |
| D5.3 | C region constants 1, 2, 3, 5 match `Region` One, Two, Three, Five; `region_of` returns them | header lines 29-32 | P |
| D5.4 | C results equal Rust results bit for bit (f64) for 20 fresh points per function; `_f32` equals the f32 Rust result | task D5 | O/P: compile a C driver; compare |
| D5.5 | C library does not unwind: a Rust panic gives RM_STEAM_PANIC, not abort; a NULL `out` gives NULL_POINTER | header | P |
| D5.6 | wasm exports each function of D1.1-D1.2 by its camelCase name (b23Pressure, region3Pt, statePh, wetPropertiesPx, ...) with the same argument order; `call(name, args)` rejects an unknown name and a wrong argument count | wasm/js/steam.d.ts lines 27-58 | R + C: `grep -n '^  [a-z]' steam.d.ts` against src names; Node script |
| D5.7 | wasm raises `SteamError` with `status`, `code`, input name and reason for InvalidInput, OutOfRange, NoValue (and the two extra C codes); the message equals the C kind | steam.d.ts lines 1-11 | P: Node script, fixed bad inputs |
| D5.8 | wasm results equal the Rust f64 results for the fixtures within the route tolerances; wasm has no f32 twin (documented), so f32 fixtures are replayed through the f64 result rounded to f32 or the gap is a doc finding | wasm docs/wasm.md | C: Node replay of tests/fixtures/values.tsv |
| D5.9 | Go pure exposes the 30 functions of D1.1-D1.2 as generic `Func[T Float]` with `(T, error)` or `(State[T], error)`, `([3]T, error)`, `([4]T, error)`; `Region` constants equal the Rust ones | go/*.go `grep -n '^func [A-Z]'` | C: `go vet`, name set equals D1 name set |
| D5.10 | Go pure returns a typed error with kind (InvalidInput, OutOfRange, NoValue) and the argument name; `errors.As` works | go/errors.go | P: Go program with bad inputs |
| D5.11 | Go pure replays tests/fixtures/values.tsv and values_f32.tsv within the route tolerances for each function in the file | go/replay_test.go (name only; not read) | C: `go test` (SVERIF-2 only) |
| D5.12 | Go cgo exposes `Name` and `NameF32` for the 15 functions it has (Region1, Region2, Region3, Region5, StatePt, SaturatedLiquid, SaturatedVapor, SaturationPressure, SaturationTemperature, B23Pressure, B23Temperature, SurfaceTension, Viscosity, ThermalConductivityBackground, RegionOf); the other 15 functions of D1.2 are absent: a finding only if no open row adds them, else not a finding | go/cgo/steamcgo.go (30 funcs) | C: `grep -c '^func [A-Z]'`; open rows in the task service |
| D5.13 | Go cgo maps every C status to the same Go error kind as Go pure (codes 1 to 6) and passes the argument names | go/cgo/steamcgo.go | P |
| D5.14 | Go cgo results equal the Go pure results for the shared 15 functions at 20 fresh points | task D5 | O/P |
| D5.15 | Python exposes every name of `FUNCTIONS` and its `_f32` twin: region1 ... wet_properties_px, same arguments as Rust; `region_of` returns `Region`; three-field and four-field results are tuples | python/ricemath_steam/__init__.py, _functions.py | C: `python -I -c` listing `FUNCTIONS`; compare with D1 names |
| D5.16 | Python maps codes to exceptions: InvalidInputError (ValueError), OutOfRangeError (ValueError), NoValueError (ArithmeticError), NullPointerError, PanicError, UnknownError (all SteamError) with the argument name | python/ricemath_steam/_errors.py lines 16-52 | P: Python script with bad inputs |
| D5.17 | Python stubs (`__init__.pyi`) list every function of D5.15 with its type and `State` fields | python/ricemath_steam/__init__.pyi | R: names against D5.15 |
| D5.18 | Python replays the fixtures within the route tolerances (f64 direct, f32 via the `_f32` function) | spec routes | C: ctypes replay of values.tsv, values_f32.tsv |
| D5.19 | The set of public functions is the same in C, wasm, Go pure, Python (30), and Go cgo is the set of D5.12; any other difference is a finding with the name | D5.1 to D5.15 | R: set difference |
| D5.20 | Every binding reports the version (`rm_steam_version`, Go, Python, wasm `version` if present) equal to `VERSION` and to Cargo.toml | src/lib.rs line 81 | C: print each |

## D6 Docs

| Id | Statement | Input | Check |
|---|---|---|---|
| D6.1 | Every public function and type has a doc comment stating units (D1 table of PLAN.md: MPa, K, kg/m^3, kJ/kg, ...), the valid range (spec `range_note`), and a citation (spec `citations`) | PLAN.md line 22; specs | C: `cargo doc` with `missing_docs` warning denied (`RUSTDOCFLAGS`) and `grep -c '^///' src/*.rs` |
| D6.2 | Each public function has one example that compiles and runs (`cargo test --doc`) | task D6 | C: `cargo test --doc` counts per module |
| D6.3 | The f32 rule is stated per function: "computes in f64 and rounds once" for formulas with published f64 coefficients (regions 1, 2, 3, 5, region 4, b23, surface, viscosity, conductivity) and "uses the caller's number type" for general algorithms and types (`Float`, `State`, `Error`); the doc of each function says which | owner decision D45; PLAN.md G2 | R: `grep -n 'f32' src/<module>.rs` per function |
| D6.4 | The functions with a bisection or root solve (region3_pt, saturated_*_region3, region5_ph, region5_ps, state_ph, state_ps) say which rule applies and that the lower end is returned | specs formula | R |
| D6.5 | Every module doc contains the signature lines of the spec, the formula, the range and the accuracy bound; the module doc matches the spec text for `signatures` | specs; src/*.rs line 9-16 | R + C: the signature lines in src equal the spec `signatures` |
| D6.6 | The docs of the bindings (docs/c-api.md, wasm.md, go.md, python.md) list the same functions as D5 and the same error mapping; units are stated | docs/*.md | R: names against D5.19 |
| D6.7 | The citations are honest: all specs with `read: none` say "release not read"; no spec states a page, section or table number as read; a locator is `missing` unless read | specs; PROVENANCE.md | C: `grep -h 'locator\|read:' spec/*.yaml \| sort \| uniq -c` |
| D6.8 | README, PLAN.md and docs/validation-report.json agree with D1: the accuracy table in PLAN.md lists each function of the PLAN.md table and the report lists the same names; extra functions (D1.2) appear in the report or in a stated list of what is not measured | PLAN.md 107-130; docs/validation-report.json | R: names in both |
| D6.9 | PLAN.md "Later, not in 0.1" is in line with owner decisions on bindings (D5 preamble); a stale line is a doc finding | PLAN.md 167-170 | R |
| D6.10 | PROVENANCE.md lists every source used: mpmath 1.4.1, numpy 2.5.5, the four IAPWS releases, and states that iapws and CoolProp were not read; the oracle files import only these | PROVENANCE.md | C: `grep -n '^import\|^from' tools/oracle/*.py` (import lines only) |
| D6.11 | Code, comments and documents name no build machine, no development branch and no absolute path of a machine | row limits | C: a recursive grep of `*.rs`, `*.md`, `*.go` and `*.py` for an absolute home directory path (the user directory roots of Linux and macOS, written in the grep and not in this table) is empty |

## D7 Tests mean what they say

| Id | Statement | Input | Check |
|---|---|---|---|
| D7.1 | Fixtures in tests/fixtures/ and tests/data/ come from the oracle (header names the generator and the route), not from the crate: no generator calls a crate function | PLAN.md fixture rule; MANIFEST | R: the MANIFEST lists generator, checksum; `grep -n 'ricemath' tools/oracle/*.py` finds no crate call |
| D7.2 | The MANIFEST checks every fixture file by hash; no fixture file is outside the MANIFEST | tests/fixtures/MANIFEST | C: re-run the manifest check (the gate does) |
| D7.3 | No test tolerance is wider than the spec bound: the k of each key in the fixture header is a power of two >= 16 and not above the stated 4 times the largest mirror error; f32 file k = 16 | PLAN.md "Sources and validation routes" | R: fixture headers; C: `grep -rn 'k =\|tol' tests/*.rs` (names only) |
| D7.4 | Region 3 near the critical temperature has its own wider k, and no other key has a k above 2^24 | PLAN.md lines 96-98 | R: fixture header |
| D7.5 | No test is `#[ignore]` without a reason string; `grep -rn '#\[ignore' tests src capi wasm` shows a reason on each | task D7 | C |
| D7.6 | No `#[allow]`, no `# noqa` in the crate (lint standard v1) | AGENTS.md | C: `grep -rn 'allow(' src tests capi wasm` empty; `tools/lint` passes through the gate |
| D7.7 | Each spec `validation` test file exists and names the three routes O, T and P; a spec whose route T says "none" (select, state_ph) states why | specs | C: `ls tests/<name>.rs` for each `test:` field |
| D7.8 | The replay guard shows broken values fail: a changed oracle value (by 1 percent) makes the replay fail | PLAN.md "Not measured", tests/replay_guard.rs name | P: SVERIF-2 mutates a copy of a fixture in a scratch folder (not in the repository) and checks the failure |
| D7.9 | Route T values in tests are release values as printed (column t, half unit tp), and the seed-recalled values are marked as such until a release is read; the dropped 573.15 K surface value is not used | PLAN.md G8 | R |
| D7.10 | The mutation bar: the cargo-mutants result under docs/mutants/ is at the stated bar for every module of D1.1; each surviving mutant is listed | docs/mutants/ | R |
| D7.11 | Every function of D1.1-D1.2 has at least one test in both f32 and f64 and at least one error row | specs `types` | C: `grep -c 'f32' tests/<file>.rs` per function (names only) |
| D7.12 | The doc tests of D6.2 and the fixture replays are both run by `tools/gate.sh`; its last line is `GATE GREEN` | row text | C: run the gate with run-local temporary and cache folders |
