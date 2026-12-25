# Ionization constant of water, Rust (STEAM-IONIZATION-CONSTANT-RS)

Source: IAPWS R11-24 (2024), docs/sources/iapws-r11-24-ionization-constant-release.pdf. Equations 2 to 4 and Table 1 were read from the release; Table 2 is its check table.

## New signatures (Rust, generic over `Float`)
- `ionization_pkw(t: T, rho: T) -> Result<T, Error>`: t in K, rho in kg/m^3.
- `ionization_pkw_pt(p: T, t: T) -> Result<T, Error>`: p in MPa, t in K; density from `state_pt`.
- `ionization_pkw_saturated_liquid(t: T) -> Result<T, Error>`: t in K.
- `neutral_ph(p: T, t: T) -> Result<T, Error>`: pKw / 2.

## Accuracy
- Table 2 of the release: all six values agree to the printed digits (test `table2_check_values_to_printed_digits`).
- 200 generator points from tools/oracle/gen_ionization.py (mpmath, 50 digits): agreement to 1e-12 relative (test `grid_points_agree_to_1e12_relative`).

## Left out, with the reason
- `_u` and `_propagate` forms and the derivatives in t and rho: not built in this task; the release gives no first-order uncertainty rule, and the release's uncertainty statements (Sec. 5) are general, not a formula. A model_uncertainty function was not added for that reason.
- `_f32` forms: not added in this task.
- `p = 0` in `ionization_pkw_pt`: an error, because `state_pt` has no state at p = 0.
- `Table 3` of the release (a grid of pKw values) is not used as a test; Table 2 and the generator are.
