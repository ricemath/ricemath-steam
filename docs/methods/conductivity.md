# Methods of src/conductivity.rs

What each public function calculates and what the code does. Sources are in docs/bibliography/.

## thermal_conductivity_background

Thermal conductivity without the critical enhancement, W/(m K), from density rho (kg/m^3) and temperature t (K).

Equation: lambda = 1e-3 * lambda0 * exp(delta * S) with lambda0 = sqrt(Tbar) / sum(L0_k / Tbar^k), Tbar = t / 647.096, delta = rho / 322, S a double sum of L1 coefficients in (1/Tbar - 1) and (delta - 1).

Steps: Horner evaluation of the denominator (5 coefficients) and of S (rows i = 4 down to 0, columns j = 5 down to 0, zero entries included); `libm::sqrt` and `libm::exp`; one rounding to `T`.

Range and errors: see the module doc of `src/conductivity.rs`. The critical enhancement lambda2 is not included.

Source: IAPWS R15-11. This spec read is none; the release was later read for `thermal_conductivity` only.
