# Methods of src/ionization.rs

What each public function calculates and what the code does. Sources are in docs/bibliography/.

## ionization_pkw

pKw = -log10(Kw) at temperature t (K) and mass density rho (kg/m^3). Equation: pKw = -2n [log10(1 + Z) - Z/(Z+1) rho (b0 + b1/T + b2 rho)] + pKG(T) + 2 log10(Mw/1000), Z = rho exp(a0 + a1/T + a2/T^2 rho^(2/3)), n = 6, pKG(T) = 0.61415 + 48251.33/T - 67707.93/T^2 + 10102100/T^3. Range: 273.15 <= t <= 1273.15 K, 0 <= rho <= 1690 kg/m^3.

Source: IAPWS R11-24, Eqs. 2 to 4 and Table 1 as named in the module doc of `src/ionization.rs`. Read directly in docs/sources/iapws-r11-24-ionization-constant-release.pdf; the place is in docs/bibliography/functions.toml.

## ionization_pkw_pt

pKw at pressure p (MPa) and temperature t (K): the density comes from `state_pt`, then `ionization_pkw` runs. Range: 0 < p <= 1000 MPa, 273.15 <= t <= 1273.15 K.

Source: IAPWS R11-24, Eqs. 2 to 4 and Table 1 as named in the module doc of `src/ionization.rs`. Read directly in docs/sources/iapws-r11-24-ionization-constant-release.pdf; the place is in docs/bibliography/functions.toml.

## ionization_pkw_saturated_liquid

pKw of saturated liquid at temperature t (K): the density comes from `saturated_liquid`, then `ionization_pkw` runs. Range: 273.15 <= t <= 647.096 K.

Source: IAPWS R11-24, Eqs. 2 to 4 and Table 1 as named in the module doc of `src/ionization.rs`. Read directly in docs/sources/iapws-r11-24-ionization-constant-release.pdf; the place is in docs/bibliography/functions.toml.

## neutral_ph

Neutral pH at pressure p (MPa) and temperature t (K): pKw / 2 with pKw of `ionization_pkw_pt`; same range.

Source: IAPWS R11-24, Eqs. 2 to 4 and Table 1 as named in the module doc of `src/ionization.rs`. Read directly in docs/sources/iapws-r11-24-ionization-constant-release.pdf; the place is in docs/bibliography/functions.toml.
