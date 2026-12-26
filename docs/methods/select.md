# Methods of src/select.rs

What each public function calculates and what the code does. Sources are in docs/bibliography/.

## region_of

Region of (p, t): for t <= 623.15 K, region 1 if p >= saturation pressure at t, else 2; for t <= 863.15 K and p >= the B23 pressure at t, region 3; for t < 1073.15 K region 2; else region 5. Comparisons are in `f64`. Range: 0 < p <= 100 MPa, 273.15 <= t <= 2273.15 K, p <= 50 MPa above 1073.15 K.

Source: IAPWS R7-97(2012), read directly in docs/sources/iapws-if97-rev.pdf; the place is in docs/bibliography/functions.toml.

## state_pt

State at (p, t) outside region 3: the region comes from `region_of`, then `region1`, `region2` or `region5` is evaluated at the `f64` values; region 3 gives `OutOfRange` on `p`.

Source: IAPWS R7-97(2012), read directly in docs/sources/iapws-if97-rev.pdf; the place is in docs/bibliography/functions.toml.

## saturated_liquid

Saturated liquid at t (K), 273.15 <= t <= 623.15: `region1` at p = saturation pressure of t.

Source: IAPWS R7-97(2012), read directly in docs/sources/iapws-if97-rev.pdf; the place is in docs/bibliography/functions.toml.

## saturated_vapor

Saturated vapor at t (K), 273.15 <= t <= 623.15: `region2` at p = saturation pressure of t.

Source: IAPWS R7-97(2012), read directly in docs/sources/iapws-if97-rev.pdf; the place is in docs/bibliography/functions.toml.

## state_ph

State from p (MPa) and h (kJ/kg) in regions 1 and 2: bisection in `f64` on the temperature to adjacent temperatures, returning the lower end.

Source: IAPWS R7-97(2012), read directly in docs/sources/iapws-if97-rev.pdf; the place is in docs/bibliography/functions.toml.

## state_ps

State from p and s: same range and method as `state_ph`.

Source: IAPWS R7-97(2012), read directly in docs/sources/iapws-if97-rev.pdf; the place is in docs/bibliography/functions.toml.

## thermal_coefficients_pt

Isobaric expansion (1/K), isothermal compressibility (1/MPa) and Joule-Thomson coefficient (K/MPa) for regions 1 and 2 at (p, t), from the derivatives of the Gibbs equations of those regions.

Source: IAPWS R7-97(2012), read directly: the release gives the Gibbs derivatives (Tables 4 and 14) but no formula for alpha, kappa or the Joule-Thomson coefficient, so these stay a gap.

## quality_ph

Definition: vapor mass fraction x = (h - h_l) / (h_v - h_l) from p (MPa) and h (kJ/kg), with h_l and h_v of the saturated liquid and vapor at p, in `f64`. The end states come from `region1` and `region2` through the saturation temperature. Errors: `OutOfRange` for p outside the saturation range or h outside the dome. The end states are values of functions that are in the gap list.

## quality_ps

Definition: x = (s - s_l) / (s_v - s_l) from p (MPa) and s (kJ/(kg K)), computed in `f64` and rounded. Errors as `quality_ph`. The end states are values of functions that are in the gap list.

## wet_properties_px

Definition: the mixture [v, u, h, s] at p (MPa) and vapor fraction x, 0 <= x <= 1: each property is lo + x (hi - lo) between the saturated liquid (lo) and the saturated vapor (hi) at p; for x >= 1 the vapor value is returned as is. Errors: `InvalidInput` for a nonfinite argument, `OutOfRange` for x outside [0, 1]. The end states are values of functions that are in the gap list.
