# Methods of src/region4.rs

What each public function calculates and what the code does. Sources are in docs/bibliography/.

## saturation_pressure

Saturation pressure p (MPa) at t (K).

Equation: A beta^2 + B beta + C = 0 with beta = p^(1/4), theta = t + n9 / (t - n10), A = theta^2 + n1 theta + n2, B = n3 theta^2 + n4 theta + n5, C = n6 theta^2 + n7 theta + n8.

Steps: theta; A, B, C by Horner; x = 2C / (-B + sqrt(B^2 - 4AC)); p = (x x)(x x).

Range: 273.15 <= t <= 647.096 K. Errors as the module doc of `src/region4.rs`.

## saturation_temperature

Saturation temperature t (K) at p (MPa), 0.000611212 <= p <= 22.064.

Steps: beta = sqrt(sqrt(p)); E = (beta + n3) beta + n6, F = (n1 beta + n4) beta + n7, G = (n2 beta + n5) beta + n8; D = 2G / (-F - sqrt(F^2 - 4EG)); b = n10 + D, c = n9 + n10 D; t = 2c / (b + sqrt(b^2 - 4c)) (the root form without cancellation; the release prints the equal form (b - sqrt(b^2 - 4c)) / 2).

## saturation_pressure_slope

Slope dp/dt (MPa/K) of the saturation pressure at t (K), 273.15 <= t <= 647.096: the analytic derivative of the equation of `saturation_pressure`, computed with a dual number in `src/region4.rs`.

## saturation_temperature_slope

Slope dt/dp (K/MPa) of the saturation temperature at p (MPa), 0.000611212 <= p <= 22.064: the analytic derivative of the equation of `saturation_temperature`, computed with a dual number in `src/region4.rs`.

## vaporization_enthalpy

Enthalpy of vaporization (kJ/kg) at t (K), 273.15 <= t <= 623.15: h_vapor - h_liquid of the two saturated states at t.
