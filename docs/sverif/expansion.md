# Expansion plan after release 0.1 (row STEAM-SVERIF-3-EXPAND)

Scope: functions after release 0.1. This crate is shelf row THERMO-2. Sources used: PLAN.md ("Later, not in 0.1"),
spec/, `pub use` lines of src/lib.rs, PROVENANCE.md. No upstream text was read: no download was tried
(`SKIPPED: upstream docstrings, no network used`). Every source is `read: none`. No fixture value is typed here.
Route letters: O = mpmath oracle, X = cross-check against an existing function, P = property test.
Size = rows of size m for the Rust function with spec, oracle and fixtures; each done-bar binding (C, wasm, Go, ctypes, pyo3) adds work.

## Candidates

| # | Kind | Name and sketch | Why (source) | Source, licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `state_tx(t, x) -> Result<[T;4]>` | Users hold temperature, not pressure, for wet steam (frequent use; sibling of `wet_properties_px`) | IAPWS R7-97(2012), free IAPWS document | O | 1 | none |
| 2 | Convenience | `state_th(t, h)`, `state_ts(t, s)` -> `State<T>` | Users measure temperature and need the state (frequent use; sibling of `state_ph`) | IAPWS R7-97(2012) | O | 1 to 2 | none |
| 3 | Convenience | `state_hs(h, s) -> State<T>` | Turbine and expander calculations give h and s (textbook topic, steam cycles) | IAPWS R7-97(2012) | O | 2 | 2D solver, new helper in the module |
| 4 | Convenience | `viscosity_pt(p, t)` and `thermal_conductivity_pt(p, t)` | Users have p and t, not density (frequent use; wraps `viscosity`, `thermal_conductivity_background`) | IAPWS R12-08, R15-11 | O | 1 | none |
| 5 | Convenience | `saturation_state_p(p) -> (State, State)` batch of liquid and vapor | One call for both saturated states (wraps `saturated_liquid`, `saturated_vapor`) | IAPWS R7-97(2012) | X | 1 | none |
| 6 | Convenience | unit forms: bar, degC, kJ/kg wrappers (`units` module) | Other common unit (PLAN.md lists units as later) | none (own code) | P | 1 | owner decision on the API shape |
| 7 | Sibling | `region3_vpt(p, t) -> T` (v from p,T) | PLAN.md: "region 3 v(p,T)" later; reason: needs backward equations. Reason is weaker now: `region3_pt` exists by density inversion | IAPWS R7-97(2012) supplementary release; needs an owner source check | O | 2 | licence check of the supplementary release |
| 8 | Sibling | IF97 backward equations `t_ph`, `t_ps`, `p_hs` (region 1, 2) | PLAN.md: later; reason: size. Still holds: `state_ph` bisects and is slower | IAPWS R7-97(2012) | O+T | 3 to 4 | table transcription tool in tools/oracle |
| 9 | Sibling | conductivity critical enhancement lambda2 | PLAN.md: later; reason: needs the derivative d rho / d p near the critical point. Holds | IAPWS R15-11 | O | 2 | research on the derivative at 60 digits |
| 10 | Sibling | metastable vapor and saturated states above 623.15 K | PLAN.md: later. Holds for use (rare), cost is medium | IAPWS R7-97(2012) | O | 2 | none |
| 11 | Sibling | IAPWS-95 `helmholtz_pt` | PLAN.md: later. Holds: the reference formulation, large coefficient table | IAPWS R6-95(2016); not in PROVENANCE.md, add a row first | O | 6 | source row, coefficient tool |
| 12 | Adjacent | dielectric constant and refractive index of water | PLAN.md: later. Users of water models need them | IAPWS R8-97, R9-97; add to PROVENANCE.md | O | 3 | source rows; owner crate: this one or THERMO-6 |
| 13 | Adjacent | humid air psychrometrics (`humid_air_pt`) | HVAC use, textbook topic | paper or ASHRAE data with own terms, owner check | P | 5 | new crate, owner check of data terms; owner: a humid-air crate, not this one |
| 14 | Adjacent | seawater properties | PLAN.md: THERMO-6 `ricemath-teos10` owns it | TEOS-10 | O | n/a | none here: belongs to THERMO-6 |

PLAN.md reasons are quoted only as the list names them; no longer reason was read.

## Drafts

Drafts in docs/sverif/proposed/ (form of spec/, `status: proposed`): state_tx, state_th, state_hs, region3_vpt, viscosity_pt.

## Ranked list (best use to size first)

1. #4 `viscosity_pt`: `proposed/viscosity_pt.yaml`. Decide: region 3 in the first row or not; error when the state is two-phase.
2. #1 `state_tx`: `proposed/state_tx.yaml`. Decide: return array or `State` type for wet states.
3. #2 `state_th`: `proposed/state_th.yaml`. Decide: the root is not unique near the liquid anomaly; which branch.
4. #7 `region3_vpt`: `proposed/region3_vpt.yaml`. Decide: owner check of the supplementary release; is it still needed beside `region3_pt`.
5. #3 `state_hs`: `proposed/state_hs.yaml`. Decide: solver method and the tolerance of the 2D solve.
6. #5 batch saturated state: no draft. Decide: return type.
7. #10 metastable and high saturation: no draft. Decide: region of validity.
8. #8 backward equations: no draft. Decide: transcription tool and source read.
9. #6 units: no draft. Decide: API shape (owner).
10. #9 lambda2: no draft. Decide: derivative method.
11. #12 dielectric and refractive index: no draft. Decide: owner crate.
12. #11 IAPWS-95: no draft. Decide: source row in PROVENANCE.md.
13. #13 humid air: no draft. Decide: owner crate and data terms.
14. #14 seawater: no draft. Decide: nothing here; THERMO-6.
