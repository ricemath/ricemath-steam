# Methods of src/surface.rs

What each public function calculates and what the code does. Sources are in docs/bibliography/.

## surface_tension

Surface tension sigma (N/m) at t (K), 273.15 <= t <= 647.096.

Equation: tau = (647.096 - t) / 647.096; sigma = 0.2358 tau^1.256 (1 - 0.625 tau); sigma = 0 when tau <= 0. tau is computed from the difference, not as 1 - t / 647.096. `libm::pow` is used.

Source: IAPWS R1-76(2014); not read (read: none).
