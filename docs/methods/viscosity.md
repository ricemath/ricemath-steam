# Methods of src/viscosity.rs

What each public function calculates and what the code does. Sources are in docs/bibliography/.

## viscosity

Dynamic viscosity (Pa s) from density rho (kg/m^3) and temperature t (K), industrial form (critical enhancement mu2 = 1).

Equation: mu = 1e-4 * mu0 * exp(delta * S), mu0 = sqrt(Tbar) / sum(H0_k / Tbar^k) (4 coefficients), Tbar = t / 647.096, delta = rho / 322, S the double sum of H1 in (1/Tbar - 1) and (delta - 1).

Steps: Horner in the order of the module doc of `src/viscosity.rs`, `libm::sqrt`, `libm::exp`, one rounding. Range: rho >= 0, 273.15 <= t <= 1173.15 K.

Source: IAPWS R12-08; not read (read: none).
