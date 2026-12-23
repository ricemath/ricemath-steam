# ricemath-steam

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that point. Engineers use it for boilers, turbines, pipes and heating plants. Scientists use it for models and checks. For example, you ask what water is like at 3 MPa and 300 K. The library says the water is liquid and gives its density and its energy. The library uses the standard equations of IAPWS (the International Association for the Properties of Water and Steam).

## Words to know

- **Pressure:** the force of the water on each unit of area. This library uses megapascals (MPa). One MPa is about ten times the air pressure around you.
- **Temperature:** how hot the water is. This library uses kelvin (K). Add 273.15 to a Celsius value to get kelvin.
- **Density:** how much mass is in one cubic metre. The unit is kg/m³.
- **Enthalpy:** the heat energy in one kilogram of water, plus the work to push it into place. The unit is kJ/kg.
- **Entropy:** a measure of how spread out the energy is. The unit is kJ/(kg K).
- **Heat capacity:** how much heat one kilogram needs to rise by one kelvin. The library gives `cp` (at fixed pressure) and `cv` (at fixed volume).
- **Speed of sound:** how fast a sound wave moves in the water, in m/s.
- **Saturation:** the point where liquid water and steam can exist together. At each pressure, there is one saturation temperature (the boiling point).
- **Region:** one of the zones of the IF97 standard. Each zone has its own equation. This library covers regions 1, 2, 3, 4 and 5.
- **IF97:** the IAPWS Industrial Formulation 1997. It is the standard set of equations for water and steam.
- **B23 boundary:** the line between region 2 (steam) and region 3 (dense water near the critical point).
- **Viscosity:** how much the water resists flowing. Honey has a high viscosity. The unit is Pa s.
- **Thermal conductivity:** how well the water carries heat. The unit is W/(m K).
- **Surface tension:** the pull at the surface of the water that makes drops round. The unit is N/m.
- **`State`:** the result of the state functions. It holds pressure `p`, temperature `t`, density `rho`, volume `v`, energy `u`, enthalpy `h`, entropy `s`, `cp`, `cv` and speed of sound `w`.
- **`Error`:** the reason a call fails. It is `InvalidInput` (not a usable number), `OutOfRange` (a number outside the limits) or `NoValue` (the result is not a finite number).

All functions accept `f32` and `f64` numbers. Pass pressure in MPa and temperature in kelvin, not in Pa or Celsius.

## Water and steam states

### region1

**In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 100
- `t`: temperature in K, from 273.15 to 623.15

**Result:** A `State` with density, energy, enthalpy, entropy, heat capacities and speed of sound.

**It fails when:** an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`). The function does not check that the water is really liquid.

**Method:** Evaluates the IF97 region 1 equation and its derivatives.

### region2

**In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 100
- `t`: temperature in K, from 273.15 to 1073.15

**Result:** A `State` with density, energy, enthalpy, entropy, heat capacities and speed of sound.

**It fails when:** an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`). The function does not check that the water is really steam.

**Method:** Evaluates the IF97 region 2 equation and its derivatives.

### region2_metastable

**Bindings:** Rust only.

**Call:** `ricemath_steam::region2_metastable(1.0_f64, 450.0)` gives enthalpy about 2768.81115 kJ/kg.

**In plain words:** Tells you the state of single-phase metastable vapor below saturation.

**Inputs:** `p` in MPa, 0.000611657 to 10 inclusive; `t` in K, from the 5% equilibrium moisture line to saturation inclusive. Either f32 or f64; computations use f64 and round once.

**Result:** A `State` with the same fields and units as `region2`.

**It fails when:** inputs are nonpositive or nonfinite (`InvalidInput`), outside the pressure or temperature domain (`OutOfRange`), or a result is nonfinite (`NoValue`). Checks report `p` before `t`.

**Method:** IAPWS R7-97(2012), section 6.2, equations (18), (19). The 5% boundary uses equilibrium enthalpy at the given pressure. Use `state_pt` for equilibrium states. Other language bindings are separate work.

### region3

**In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.

**Inputs:**
- `rho`: density in kg/m³, more than 0
- `t`: temperature in K, from 623.15 to 863.15

**Result:** A `State`. Its pressure `p` is the pressure that the equation gives.

**It fails when:** an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`). The function does not check the zone boundaries.

**Method:** Evaluates the IF97 region 3 equation and its derivatives.

### region5

**In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 50
- `t`: temperature in K, from 1073.15 to 2273.15

**Result:** A `State` with density, energy, enthalpy, entropy, heat capacities and speed of sound.

**It fails when:** an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`).

**Method:** Evaluates the IF97 region 5 equation and its derivatives.

### region_of

**In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 100 (at most 50 when `t` is above 1073.15)
- `t`: temperature in K, from 273.15 to 2273.15

**Result:** A `Region`: `One`, `Two`, `Three` or `Five`.

**It fails when:** an input is NaN, infinite or not more than 0, or an input is outside its range.

**Method:** Compares the point with the saturation line, the B23 boundary and the temperature limits.

### state_pt

**In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 100 (at most 50 when `t` is above 1073.15)
- `t`: temperature in K, from 273.15 to 2273.15

**Result:** A `State`.

**It fails when:** an input is NaN, infinite or not more than 0, an input is outside its range, or the point is in region 3. Region 3 needs the density, so use `region3` for it.

**Method:** Finds the zone with `region_of`, then calls the function of that zone.

### saturated_liquid

**In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.

**Inputs:**
- `t`: temperature in K, from 273.15 to 623.15

**Result:** A `State` of the liquid on the saturation line.

**It fails when:** `t` is NaN, infinite or not more than 0, or `t` is outside its range.

**Method:** Finds the saturation pressure, then evaluates the liquid equation at that point.

### saturated_vapor

**In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.

**Inputs:**
- `t`: temperature in K, from 273.15 to 623.15

**Result:** A `State` of the steam on the saturation line.

**It fails when:** `t` is NaN, infinite or not more than 0, or `t` is outside its range.

**Method:** Finds the saturation pressure, then evaluates the steam equation at that point.

## Saturation line and region boundary

### saturation_pressure

**In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.

**Inputs:**
- `t`: temperature in K, from 273.15 to 647.096

**Result:** The pressure in MPa.

**It fails when:** `t` is NaN, infinite or not more than 0, or `t` is outside its range.

**Method:** Evaluates the IF97 saturation equation.

### saturation_temperature

**In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.

**Inputs:**
- `p`: pressure in MPa, from 0.000611212 to 22.064

**Result:** The temperature in K.

**It fails when:** `p` is NaN, infinite or not more than 0, or `p` is outside its range.

**Method:** Solves the IF97 saturation equation for the temperature.

### b23_pressure

**In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.

**Inputs:**
- `t`: temperature in K, from 623.15 to 863.15

**Result:** The pressure in MPa.

**It fails when:** `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite.

**Method:** Evaluates the IF97 B23 equation.

### b23_temperature

**In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.

**Inputs:**
- `p`: pressure in MPa, from 16.5291643 to 100

**Result:** The temperature in K.

**It fails when:** `p` is NaN, infinite or not more than 0, `p` is outside its range, or the result is not finite.

**Method:** Evaluates the inverse of the IF97 B23 equation.

## Viscosity, heat conduction and surface tension

### viscosity

**In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.

**Inputs:**
- `rho`: density in kg/m³, 0 or more
- `t`: temperature in K, from 273.15 to 1173.15

**Result:** The viscosity in Pa s (the industrial form of the IAPWS release).

**It fails when:** `rho` is NaN, infinite or negative, `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite.

**Method:** Evaluates the IAPWS 2008 viscosity equation.

### thermal_conductivity_background

**In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.

**Inputs:**
- `rho`: density in kg/m³, 0 or more
- `t`: temperature in K, from 273.15 to 1173.15

**Result:** The thermal conductivity in W/(m K).

**It fails when:** `rho` is NaN, infinite or negative, `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite.

**Method:** Evaluates the IAPWS conductivity equation without the critical enhancement.

### thermal_conductivity

**In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.

**Inputs:**
- `p`: pressure in MPa, more than 0 (up to 100 MPa below 1073.15 K, 50 MPa above)
- `t`: temperature in K, from 273.15 to 1173.15

**Result:** The thermal conductivity in W/(m K). Example: 20 MPa and 620 K give 0.481485 W/(m K).

**It fails when:** `p` or `t` is NaN, infinite or not more than 0, a value is outside its range, or the result is not finite.

**Method:** Evaluates the IAPWS R15-11 industrial equation with the critical enhancement.

### thermal_conductivity_rho_t

**In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).

**Inputs:**
- `rho`: density in kg/m³, more than 0
- `t`: temperature in K, within region 3

**Result:** The thermal conductivity in W/(m K). Example: 222 kg/m³ and 647.35 K give 0.366879 W/(m K).

**It fails when:** `rho` is NaN, infinite or not more than 0, the state is outside region 3, or the result is not finite.

**Method:** Evaluates the IAPWS R15-11 industrial equation with the critical enhancement.

### surface_tension

**In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.

**Inputs:**
- `t`: temperature in K, from 273.15 to 647.096

**Result:** The surface tension in N/m. It is zero at 647.096 K.

**It fails when:** `t` is NaN, infinite or not more than 0, or `t` is outside its range.

**Method:** Evaluates the IAPWS surface tension equation.

## Electrical and optical properties

### dielectric_constant

**In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.

**Call:** `ricemath_steam::dielectric_constant(300.0_f64, 55.317_35 * 18.015_268)` gives about 77.74735.

**Inputs:** Temperature `t` in K, from 238 to 873, and mass density `rho` in kg/m³, from 0 to 1300. The density limit is a crate bound; the IAPWS release states a pressure limit of 1000 MPa. Density and temperature alone do not check that pressure limit.

**Result:** The static dielectric constant (relative permittivity), without units. At zero density it is 1.

**It fails when:** an input is NaN or infinite, `t` is not positive, or `rho` is negative (`InvalidInput`); an input is outside the stated bounds (`OutOfRange`); or the result is not finite (`NoValue`). Input errors name `t` or `rho`, checked in that order.

**Method:** Evaluates the IAPWS R8-97 correlation factor and dielectric equation. Both `f32` and `f64` inputs are evaluated in `f64` and rounded once to the input type. It supports `no_std` and allocates nothing.

**Density:** Pass density directly. `state_pt(p, t)?.rho` supplies IF97 density where that function is valid. The release uses IAPWS-95 density, so using IF97 density changes the result slightly.

### refractive_index

**In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.

**Call:** `ricemath_steam::refractive_index(273.15_f64, 999.84, 0.589)` gives about 1.334344.

**Inputs:** Temperature `t` in K, from 261.15 to 773.15; mass density `rho` in kg/m³, from 0 to 1060; and vacuum wavelength `wavelength` in micrometres, from 0.2 to 1.1.

**Result:** The refractive index relative to vacuum, without units. At zero density it is 1.

**It fails when:** an input is NaN or infinite, `t` or `wavelength` is not positive, or `rho` is negative (`InvalidInput`); an input is outside the stated bounds (`OutOfRange`); or the result is not finite (`NoValue`). Input errors name `t`, `rho` or `wavelength`, checked in that order.

**Method:** Evaluates the IAPWS R9-97 Lorentz-Lorenz equation. Both `f32` and `f64` inputs are evaluated in `f64` and rounded once to the input type. It supports `no_std` and allocates nothing.

**Density:** Pass density directly. `state_pt(p, t)?.rho` supplies IF97 density where that function is valid. The release uses IAPWS-95 density, so using IF97 density changes the result slightly.

## Rust batch functions

Pass equally sized input and output slices. Empty slices are valid. Each output has the scalar bits or error. A `BatchError::LengthMismatch` leaves all outputs unchanged. Input rules and units match the scalar functions. Both `f32` and `f64` use scalar arithmetic.

### b23_pressure_batch

**In plain words:** Gives boundary pressures for a list of temperatures.

### b23_temperature_batch

**In plain words:** Gives boundary temperatures for a list of pressures.

### saturation_pressure_batch

**In plain words:** Gives saturation pressures for a list of temperatures.

### saturation_temperature_batch

**In plain words:** Gives saturation temperatures for a list of pressures.

### batch_kernel

**In plain words:** Tells which batch kernel is active. It returns `"scalar"` and takes no inputs.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
