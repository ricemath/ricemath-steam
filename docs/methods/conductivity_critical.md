# Methods of src/conductivity_critical.rs

What each public function calculates and what the code does. Sources are in docs/bibliography/.

## thermal_conductivity

Thermal conductivity with the critical enhancement, W/(m K), from pressure p (MPa) and temperature t (K).

Equation: lambda = lambda0 lambda1 + lambda2, with lambda2 the critical enhancement of the release (Eq. 18 to 26, Tables 3 and 6). The density comes from the state at (p, t) and then the same computation as `thermal_conductivity_rho_t` runs.

Valid range and errors: see the module doc of `src/conductivity_critical.rs`.

## thermal_conductivity_rho_t

Thermal conductivity with the critical enhancement, W/(m K), from density rho (kg/m^3) and temperature t (K) in the region 3 domain. Same equations as `thermal_conductivity` (Eq. 15, 18 to 26 of the release); the density is given, not computed. Range and errors: module doc of `src/conductivity_critical.rs`.
