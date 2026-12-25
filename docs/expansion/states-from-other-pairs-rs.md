# States from other pairs (Rust)

Module `ricemath_steam::state_pairs`, file `src/state_pairs.rs`. Each function returns `State<T>`.
Units: pressure `MPa`, temperature K, `v` m^3/kg, `rho` kg/m^3, `h` kJ/kg, `s` kJ/(kg K).

## Signatures

```rust
pub fn state_px<T: Float>(p: T, x: T) -> Result<State<T>, Error>
pub fn state_tx<T: Float>(t: T, x: T) -> Result<State<T>, Error>
pub fn state_ts<T: Float>(t: T, s: T) -> Result<State<T>, Error>
pub fn state_tv<T: Float>(t: T, v: T) -> Result<State<T>, Error>
pub fn state_trho<T: Float>(t: T, rho: T) -> Result<State<T>, Error>
pub fn state_pv<T: Float>(p: T, v: T) -> Result<State<T>, Error>
pub fn state_hs<T: Float>(h: T, s: T) -> Result<State<T>, Error>
pub fn pressures_ts<T: Float>(t: T, s: T) -> Result<(T, Option<T>), Error>
```

## Method

- Wet states (`state_px`, `state_tx`, and the wet branch of `state_ts`, `state_tv`, `state_pv`, `state_hs`)
  mix the saturated liquid and vapor of the crate (`wet_phases`, `region1`, `region2`). The ends
  `x = 0` and `x = 1` are the full saturated states. A mixture has `cp`, `cv` and `w` as NaN.
  A value that is within 1e-12 relative of a saturation end counts as that end.
- Single-phase states: a scan of the missing variable (pressure on a geometric grid of 600 points, or
  temperature on a 0.5 K grid) for sign changes of the residual of `state_pt`; each sign change gets a
  private Brent solver (relative tolerance 1e-10, at most 100 steps, an error and no state otherwise).
  Cells where `state_pt` gives an error (region 3) are skipped. A flat extremum between grid points is
  found by golden-section search. Two or more roots give `OutOfRange` with the reason "ambiguous";
  `pressures_ts` returns both pressures.
- `state_hs`: the isentrope through `s` (`state_ps`, and the wet mixture inside the dome) is monotone in
  pressure; the root of `h(p) = h` is found on 48 geometric grid points and one Brent solve.
- The state at the root is `state_pt(p, t)` itself, so the result is consistent with `state_pt`.

## Measured accuracy

Test `tests/state_pairs.rs` replays `tests/data/state_pairs.tsv` (412 states from
`tools/oracle/gen_state_pairs.py`, mpmath at 60 digits, regions 1, 2, 5 and wet states). Worst relative error
(p and t / properties):

| function | p, t | properties |
| --- | --- | --- |
| `state_tx`, `state_px` | 5e-15 | 4e-14 |
| `state_ts` | 1.9e-10 | 4.2e-11 |
| `state_tv`, `state_trho` | 2.5e-11 | 3.7e-11 |
| `state_pv` | 2.5e-11 | 2.1e-10 |
| `state_hs` | 4.4e-10 | 8.7e-8 |

Limit: `state_hs` properties are inside 1e-7 but close to it. No row is within 1 K and 0.5 MPa of the
critical point, because the crate has no region 3 `(p, t)` state: the near-critical tolerance 1e-5 is not measured.

## Citations (spec text of this task)

- IAPWS R7-97(2012), IF97 basic equations: the crate's own forward functions; read: via (this task).
- IAPWS supplementary releases SR2-01, SR3-03, SR4-04, SR5-05 (backward equations): not read, not used
  (the method needs no start values). No coefficient was written.

## Left out, with the reason

- Region 3 and the critical region: `state_pt` gives no state there. A pair in region 3 gives an error.
  `state_trho` does not use the region 3 density directly. A later task may add this with `region3(rho, t)`.
- Wet states above 623.15 K (up to the critical point): the crate's saturation functions end at 623.15 K.
- At `t = 273.15` exactly, `state_hs` can fail: the isentrope leaves the supported range there.
- `state_ts` and `state_pv` for cold liquid: entropy and volume are not monotone below about 277 K, so a
  liquid pair can have two states. When `s` lies above the saturated-liquid entropy, `state_ts` takes the
  wet state, as the task text says.
- `_u`, `_propagate` and `_f32` forms: not added. The `f32` rule is met by the generic `T` (compute in f64,
  round once). The uncertainty forms need the implicit-function rule on a solved root and the Region 3
  dual-number path; they are a later task.
- `spec/state_pairs.yaml` and the move of the drafts `docs/sverif/proposed/state_hs.yaml` (same name and
  arguments as `state_hs` here) and `state_tx.yaml` (other return type `[T; 4]`, so it stands for a different
  function: left where it is): not done in this run. `state_th.yaml` is not in this task.
- The pair `(t, x)` drafts name `state_tx` as in this text: one function.

## Languages (STEAM-STATE-PAIRS-AND-BY-NAME-C-BINDINGS)
Now available: Rust, Ada (`ada/src/ricemath_steam-generic_state_pairs.adb`, `-generic_by_name`, `-generic_ionization`, tests `ada/tests/pairs_tests.adb`), Go (`go/state_pairs.go`, `go/by_name.go`, `go/ionization.go`, tests `go/pairs_test.go`), JavaScript (`wasm/js/steam.js`, test `wasm/tests/pairs.mjs`), Excel add-in (`excel/src/functions.ts`, `STEAM.STATE_PX` to `STEAM.PROPERTY`, tests `excel/tests/`), C (`capi/`, header `capi/include/ricemath_steam.h`, tests `capi/tests/pairs.rs`) and Python ctypes (`python/pyrmathsteam/_pairs.py`, tests `python/tests/test_pairs.py`). The ionization functions are included (the note ionization-constant-rs.md does not say "blocked").
Not yet: C#, Java, Perl, MATLAB/Octave, R, Fortran, COBOL, pyo3. Excel XLL: C wrappers exist in `excel-xll/`; the `_U` forms of the Office.js add-in are not made for these functions. The by-name text form and the `ambiguous` roots are in C and Python.

