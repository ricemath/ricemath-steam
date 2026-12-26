# Methods of src/region5.rs

What each public function calculates and what the code does. Sources are in docs/bibliography/.

## region5

State of steam in region 5 at (p, t), 0 < p <= 50 MPa and 1073.15 <= t <= 2273.15 K. Equation: g = ln(pi) + sum(ideal terms in tau) + sum(residual terms), pi = p, tau = 1000 / t, with the 2007 form (no shift of tau in the residual part); the derivatives of g go to `crate::state::from_gibbs`.

Source: IAPWS R7-97(2012), read directly in docs/sources/iapws-if97-rev.pdf; the place is in docs/bibliography/functions.toml.

## region5_thermal_coefficients

Isobaric expansion alpha (1/K), isothermal compressibility kappa (1/MPa) and Joule-Thomson coefficient mu (K/MPa) in region 5 from the derivatives of the region 5 Gibbs equation. Range: as `region5`.

## region5_ph

State in region 5 from p (MPa) and h (kJ/kg): bisection in `f64` on the temperature to adjacent floating-point temperatures, returning the lower end; each step evaluates `region5`.

## region5_ps

State in region 5 from p (MPa) and s (kJ/(kg K)): same method as `region5_ph` with the entropy.
