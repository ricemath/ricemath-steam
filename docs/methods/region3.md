# Methods of src/region3.rs

What each public function calculates and what the code does. Sources are in docs/bibliography/.

## region3

State of water in region 3 at density rho (kg/m^3) and temperature t (K). Equation: phi = n1 ln(delta) + sum n delta^I tau^J, delta = rho / 322, tau = 647.096 / t. The derivatives of phi give p = rho R t delta phi_delta / 1000, u, h, s, cp, cv by the formulas of the module doc of `src/region3.rs`. Range: rho > 0, 623.15 <= t <= 863.15 K.

Source: IAPWS R7-97(2012), read directly in docs/sources/iapws-if97-rev.pdf; the place is in docs/bibliography/functions.toml.

## region3_pt

Supercritical region 3 state at (p, t), t at or above the critical temperature. The code finds the density rho at which `region3(rho, t)` gives p, by a root search in `f64`, and returns that state. Range and errors: module doc.

Source: IAPWS R7-97(2012), read directly in docs/sources/iapws-if97-rev.pdf; the place is in docs/bibliography/functions.toml.

## saturated_liquid_region3

Saturated liquid at t (K) near the critical point: ps = saturation pressure of `crate::region4::pressure(t)` in `f64`; the liquid density is the first sign change of p(rho, t) - ps found from the liquid side; the state is `region3` at that density.

Source: IAPWS R7-97(2012), read directly in docs/sources/iapws-if97-rev.pdf; the place is in docs/bibliography/functions.toml.

## saturated_vapor_region3

Saturated vapor at t (K) near the critical point: same as `saturated_liquid_region3` with the root found from the vapor side.

Source: IAPWS R7-97(2012), read directly in docs/sources/iapws-if97-rev.pdf; the place is in docs/bibliography/functions.toml.
