# ricemath-steam

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

The `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` types are shared by the ricemath libraries (they come from `ricemath_core::measured`), so a measured value of one library goes into a `_u` function of another with no conversion.

## In plain words

This library tells you the properties of water and steam, such as density, energy and boiling point. You give it a pressure and a temperature, and it gives back the other facts about the water at that point.

Each function below has a line on its form with an uncertainty. You can skip it: the plain calls do not change. The [guide on numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md) explains it.

**What you can do with it:**
- Get the full state of liquid water, steam or very hot steam from a pressure and a temperature: [state_pt](#state_pt), or [region1](#region1), [region2](#region2) and [region5](#region5) when you know the zone.
- Find out which zone of the standard a point lies in: [region_of](#region_of).
- Find the boiling point at a given pressure, or the boiling pressure at a given temperature: [saturation_temperature](#saturation_temperature), [saturation_pressure](#saturation_pressure).
- Get the liquid and the steam side of a boiling process: [saturated_liquid](#saturated_liquid), [saturated_vapor](#saturated_vapor).
- Get how thick water is, how well it carries heat and how strongly its surface pulls: [viscosity](#viscosity), [thermal_conductivity](#thermal_conductivity), [surface_tension](#surface_tension).
- Get the electric and optical response of water: [dielectric_constant](#dielectric_constant), [refractive_index](#refractive_index).
- Work on near-critical water by density: [region3](#region3).
- Run the saturation and boundary functions on whole lists (Rust): [saturation_pressure_batch](#saturation_pressure_batch).

**Who uses it:**
- Power-plant engineers, who size boilers and [steam turbines](https://en.wikipedia.org/wiki/Steam_turbine) from the enthalpy and entropy of steam.
- Process and heating engineers, who size a [heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger) or a pipe from the viscosity and conductivity of water.
- Researchers, who need the standard values of water to check a model or a measurement.
- Students, who check the numbers of a steam table by code.

**Main topics:**
- [Properties of water](https://en.wikipedia.org/wiki/Properties_of_water): the facts about water that the library returns.
- [Steam](https://en.wikipedia.org/wiki/Steam): water as a gas, and the "steam tables" that list its properties.
- [IAPWS](https://en.wikipedia.org/wiki/International_Association_for_the_Properties_of_Water_and_Steam): the body that publishes the standard equations of this library.
- [Equation of state](https://en.wikipedia.org/wiki/Equation_of_state): a formula that links pressure, temperature and density. <abbr title="IAPWS Industrial Formulation 1997, the standard equations for water and steam in industry">IF97</abbr> uses one for each zone.
- [Gibbs free energy](https://en.wikipedia.org/wiki/Gibbs_free_energy): the one quantity in regions 1, 2 and 5 from which all other properties follow by derivatives. Region 3 uses the [Helmholtz free energy](https://en.wikipedia.org/wiki/Helmholtz_free_energy).
- [Boiling point](https://en.wikipedia.org/wiki/Boiling_point) and [vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure): the saturation line, where liquid and steam can exist together.
- [Critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29): the end of the saturation line, at 647.096 K and 22.064 MPa.
- [Viscosity](https://en.wikipedia.org/wiki/Viscosity), [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity) and [surface tension](https://en.wikipedia.org/wiki/Surface_tension): how water flows, carries heat and forms drops.
- [Relative permittivity](https://en.wikipedia.org/wiki/Relative_permittivity) and [refractive index](https://en.wikipedia.org/wiki/Refractive_index): how water reacts to an electric field and to light.

**A small example.** Water at 3 MPa and 300 K is liquid, so it is in region 1. The library gives an enthalpy of about 115.331273 kJ/kg and a specific volume of about 0.00100215168 m³/kg. Water at 1 MPa boils at about 453.036 K:

```rust
use ricemath_steam::{region1, saturation_temperature};
let s = region1(3.0_f64, 300.0).unwrap();         // 3 MPa, 300 K
// s.h is about 115.331273 kJ/kg, s.v is about 0.00100215168 m^3/kg
let t = saturation_temperature(1.0_f64).unwrap(); // 1 MPa
// t is about 453.036 K
```

The library uses the standard equations of IAPWS. The main set is IF97.

Each function `name` takes `f64`. The function `name_f32` takes `f32` and rounds the result one time. The function `name_u` takes measured numbers, each with its standard deviation. The function `name_ratio` takes integers and exact ratios, given as a pair such as `(3, 2)` for 1.5.

The result of `name_ratio` is exact only when the list gives the function a formula. Otherwise it is rounded one time to `f64`. A 64-bit integer that `f64` cannot hold, such as `9_007_199_254_740_993`, is an error: its conversion to `f64` gives no value.

Example of the `f64` form: `saturation_temperature(1.0_f64)` gives 453.03563239146666 K.

Example of the `f32` form: `saturation_temperature(1.0_f32)` gives 453.03564 K. A function that is generic over the float type takes `f32` directly, so it has no separate `_f32` name.

Example of the ratio form: `saturation_temperature_ratio((3, 2))` gives 471.4452428824144 K for 1.5 MPa.

The file `docs/number-forms.tsv` has the list of the forms of each function.

## Words to know

- **[Pressure](https://en.wikipedia.org/wiki/Pressure):** the force of the water on each unit of area. This library uses megapascals (MPa). One MPa is about ten times the air pressure around you.
- **[Temperature](https://en.wikipedia.org/wiki/Temperature):** how hot the water is. This library uses [kelvin](https://en.wikipedia.org/wiki/Kelvin) (K). Add 273.15 to a Celsius value to get kelvin.
- **[Density](https://en.wikipedia.org/wiki/Density):** how much mass is in one cubic metre. The unit is kg/m³.
- **[Enthalpy](https://en.wikipedia.org/wiki/Enthalpy):** the heat energy in one kilogram of water, plus the work to push it into place. The unit is kJ/kg.
- **[Entropy](https://en.wikipedia.org/wiki/Entropy):** a measure of how spread out the energy is. The unit is kJ/(kg K).
- **[Heat capacity](https://en.wikipedia.org/wiki/Specific_heat_capacity):** how much heat one kilogram needs to rise by one kelvin. The library gives `cp` (at fixed pressure) and `cv` (at fixed volume).
- **[Speed of sound](https://en.wikipedia.org/wiki/Speed_of_sound):** how fast a sound wave moves in the water, in m/s.
- **[Saturation](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium):** the point where liquid water and steam can exist together. At each pressure, there is one saturation temperature (the [boiling point](https://en.wikipedia.org/wiki/Boiling_point)).
- **[Critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29):** the end of the saturation line, at 647.096 K and 22.064 MPa. Above it, liquid and steam are no longer different.
- **Region:** one of the zones of the IF97 standard. Each zone has its own equation. This library covers regions 1, 2, 3, 4 and 5.
- **IF97:** the IAPWS Industrial Formulation 1997. It is the standard set of equations for water and steam.
- **B23 boundary:** the line between region 2 (steam) and region 3 (dense water near the critical point).
- **[Gibbs free energy](https://en.wikipedia.org/wiki/Gibbs_free_energy):** a quantity that depends on pressure and temperature. In regions 1, 2 and 5 the library gets every other property from its derivatives.
- **[Helmholtz free energy](https://en.wikipedia.org/wiki/Helmholtz_free_energy):** the same idea, but it depends on density and temperature. Region 3 uses it.
- **[Metastable](https://en.wikipedia.org/wiki/Metastability) steam:** steam that is cooler than its boiling point and has not yet turned to drops.
- **[Viscosity](https://en.wikipedia.org/wiki/Viscosity):** how much the water resists flowing. Honey has a high viscosity. The unit is Pa s.
- **[Thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity):** how well the water carries heat. The unit is W/(m K).
- **[Surface tension](https://en.wikipedia.org/wiki/Surface_tension):** the pull at the surface of the water that makes drops round. The unit is N/m.
- **[Dielectric constant](https://en.wikipedia.org/wiki/Relative_permittivity):** how strongly water weakens an electric field, compared with a vacuum. It has no unit.
- **[Refractive index](https://en.wikipedia.org/wiki/Refractive_index):** how much light slows down in water, compared with a vacuum. It has no unit.
- **`State`:** the result of the state functions. It holds pressure `p`, temperature `t`, density `rho`, volume `v`, energy `u`, enthalpy `h`, entropy `s`, `cp`, `cv` and speed of sound `w`.
- **`Error`:** the reason a call fails. It is `InvalidInput` (not a usable number), `OutOfRange` (a number outside the limits) or `NoValue` (the result is not a finite number).

All functions accept `f32` and `f64` numbers. Pass pressure in MPa and temperature in kelvin, not in Pa or Celsius.

## How the parts fit together

![A map of the IF97 regions on a pressure and temperature plot, with the saturation line, the B23 line and the critical point](../images/regions-map.svg)

- **Know the pressure and the temperature?** Call [state_pt](#state_pt). It picks the zone with [region_of](#region_of) and runs [region1](#region1), [region2](#region2) or [region5](#region5) for you. Call those three yourself when you already know the zone.
- **Near the critical point?** Region 3 has no pressure-and-temperature function at the crate root. Call [region3](#region3) with a density. The Rust module `region3` also holds `region3_pt`, which finds the density for you at 647.096 K and above.
- **On the boiling line?** [saturation_pressure](#saturation_pressure) and [saturation_temperature](#saturation_temperature) turn one into the other. [saturated_liquid](#saturated_liquid) and [saturated_vapor](#saturated_vapor) give the full state of each side.
- **Between steam and dense water?** [b23_pressure](#b23_pressure) and [b23_temperature](#b23_temperature) give the B23 line that [region_of](#region_of) uses.
- **Steam that is cooler than its boiling point?** Use [region2_metastable](#region2_metastable) (Rust and native Go).
- **Other properties:** [viscosity](#viscosity) and [thermal_conductivity_background](#thermal_conductivity_background) need a density, which `state_pt(p, t)?.rho` gives. [thermal_conductivity](#thermal_conductivity) takes pressure and temperature. [surface_tension](#surface_tension) takes a temperature. [dielectric_constant](#dielectric_constant) and [refractive_index](#refractive_index) take a density and a temperature.
- **Lists of values (Rust):** the batch functions at the end run the saturation and B23 functions on slices.
- **More Rust functions:** the module `select` also holds `state_ph`, `state_ps`, `quality_ph`, `quality_ps` and `wet_properties_px`. They find a state from enthalpy or entropy, or the mix of liquid and steam inside the dome.
- **States from other pairs (Rust):** the module `state_pairs` has `state_px(p, x)`, `state_tx(t, x)`, `state_ts(t, s)`, `state_tv(t, v)`, `state_trho(t, rho)`, `state_pv(p, v)`, `state_hs(h, s)` and `pressures_ts(t, s)`. Each gives a `State`; a two-phase state has `cp`, `cv` and `w` as NaN. Units: `MPa`, K, m^3/kg, kg/m^3, kJ/kg, kJ/(kg K). Region 3 is not covered. Errors: `InvalidInput` for a nonfinite or nonpositive argument, `OutOfRange` for an argument outside the range, for no state and for "ambiguous" (two states). Example: `let w = state_px(0.1_f64, 0.9)?; let s = state_hs(w.h, w.s)?;` gives `s.p` = 0.1 within 1e-8. Signatures and measured accuracy: `docs/expansion/states-from-other-pairs-rs.md`.

![A map of calls: what you know, the function to call, and what you get](../images/call-map.svg)

The usual order of calls: pick the inputs you know, call one function from the middle column, then use the density in the result for the viscosity, the conductivity, the dielectric constant or the refractive index.

![A temperature and entropy map with a dome. The saturated liquid is on the left of the dome and the saturated vapor on the right, at the same temperature.](../images/saturation-dome.svg)

The dome above shows what the saturated functions return. At one temperature, `saturated_liquid` gives the left point and `saturated_vapor` gives the right point. Between them, liquid and steam exist together.

## Water and steam states

### region1

**In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 100
- `t`: temperature in K, from 273.15 to 623.15

**Result:** A `State` with density, energy, enthalpy, entropy, heat capacities and speed of sound.

**It fails when:** an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`). The function does not check that the water is really liquid.

**Method:** Evaluates the IF97 region 1 equation and its derivatives.

**More detail:** The result describes liquid water in region 1 of IF97. The library uses one formula for the [Gibbs free energy](https://en.wikipedia.org/wiki/Gibbs_free_energy) of the water, a sum of 34 terms in the reduced pressure `p / 16.53 MPa` and in `1386 K / t`. Volume, energy, enthalpy, entropy, the heat capacities and the speed of sound all follow from this one formula and its derivatives. The range is 0 to 100 MPa and 273.15 K to 623.15 K. The function does not check the side of the saturation line. A pressure a little below the saturation pressure gives metastable liquid. For 3 MPa and 300 K the enthalpy is about 115.331273 kJ/kg and the specific volume is about 0.00100215168 m³/kg.

**Uncertain form:** `region1_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `region1_propagate` also gives the gradient. Warning `near_limit`: p outside 0 to 100 MPa or t outside 273.15 to 623.15 K. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam; read directly in docs/sources (2026-12-26) (locator: Section 5.1, Eq. (7), Table 2 (pp. 6-7); read: direct)

**How it fits:** [state_pt](#state_pt) calls this function for you when the point is liquid. Use [saturated_liquid](#saturated_liquid) for liquid on the boiling line, and [region2](#region2) for steam.

### region2

**In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 100
- `t`: temperature in K, from 273.15 to 1073.15

**Result:** A `State` with density, energy, enthalpy, entropy, heat capacities and speed of sound.

**It fails when:** an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`). The function does not check that the water is really steam.

**Method:** Evaluates the IF97 region 2 equation and its derivatives.

**More detail:** The result describes steam in region 2 of IF97. The [Gibbs free energy](https://en.wikipedia.org/wiki/Gibbs_free_energy) is the sum of an ideal-gas part (9 terms) and a residual part (43 terms) that corrects for the real behaviour of steam. The reduced variables are `p / 1 MPa` and `540 K / t`. All properties follow from the derivatives of this one formula. The range is 0 to 100 MPa and 273.15 K to 1073.15 K. The function does not check the side of the saturation line or of the B23 line.

**Uncertain form:** `region2_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `region2_propagate` also gives the gradient. Warning `near_limit`: p outside 0 to 100 MPa or t outside 273.15 to 1073.15 K. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam; read directly in docs/sources (2026-12-26) (locator: Section 6.1, Eqs. (15) to (17), Tables 10 and 11 (pp. 13-14); read: direct)

**How it fits:** [state_pt](#state_pt) calls this function for you when the point is steam. Use [region5](#region5) above 1073.15 K, [saturated_vapor](#saturated_vapor) for steam on the boiling line and [region2_metastable](#region2_metastable) for steam below its boiling point.

### region2_metastable

**Bindings:** Rust and native Go.

**Call:** `ricemath_steam::region2_metastable(1.0_f64, 450.0)` gives enthalpy about 2768.81115 kJ/kg.

**In plain words:** Tells you the state of single-phase metastable vapor below saturation.

**Inputs:** `p` in MPa, 0.000611657 to 10 inclusive; `t` in K, from the 5% equilibrium moisture line to saturation inclusive. Either f32 or f64; computations use f64 and round once.

**Result:** A `State` with the same fields and units as `region2`.

**It fails when:** inputs are nonpositive or nonfinite (`InvalidInput`), outside the pressure or temperature domain (`OutOfRange`), or a result is nonfinite (`NoValue`). Checks report `p` before `t`.

**Method:** IAPWS R7-97(2012), section 6.2, equations (18), (19). The 5% boundary uses equilibrium enthalpy at the given pressure. Use `state_pt` for equilibrium states. Other language bindings are separate work.

**More detail:** Steam can stay a gas for a short time below its boiling temperature, before drops form. Physicists call this state [metastable](https://en.wikipedia.org/wiki/Metastability). IAPWS gives a supplementary equation for it in section 6.2 of release R7-97(2012). The equation covers steam down to the line where the moisture would reach 5 percent. The function finds this lower temperature by 64 bisection steps on the enthalpy at the given pressure. The result has the same fields and units as the result of `region2`. Use the function only for single-phase vapor, not for a mix of drops and steam.

**Uncertain form:** `region2_metastable_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `region2_metastable_propagate` also gives the gradient. Warning `near_limit`: p outside 0.000611657 to 10 MPa or t outside its range at that pressure (the 5 % moisture line to saturation). No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R7-97(2012), International Association for the Properties of Water and Steam; docs/sources/iapws-if97-rev.pdf (locator: section 6.2; equations (18), (19); table 10 including footnote (ideal coefficients); tables 12, 16, 17 (properties, residual coefficients and derivatives); table 18 (verification); equations (1), (9) (R and triple-point pressure); read: direct)

**How it fits:** Use [region2](#region2) or [state_pt](#state_pt) for steam in equilibrium. The upper limit of the temperature is the boiling point from [saturation_temperature](#saturation_temperature).

### region3

**In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.

**Inputs:**
- `rho`: density in kg/m³, more than 0
- `t`: temperature in K, from 623.15 to 863.15

**Result:** A `State`. Its pressure `p` is the pressure that the equation gives.

**It fails when:** an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`). The function does not check the zone boundaries.

**Method:** Evaluates the IF97 region 3 equation and its derivatives.

**More detail:** Near the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29) the density changes a lot for a small change of pressure. So region 3 works with the density and the temperature, not with the pressure. The library uses a [Helmholtz free energy](https://en.wikipedia.org/wiki/Helmholtz_free_energy) formula: the term `n1 ln(delta)` plus a sum of 39 terms, with `delta = rho / 322` and `tau = 647.096 / t`. The pressure in the result is the pressure that this formula gives. The function checks `rho` and `t` only. It does not check the B23 line, the 100 MPa limit or the two-phase part below the critical temperature.

**Uncertain form:** `region3_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `region3_propagate` also gives the gradient. Warning `near_limit`: rho at or below 0 or t outside 623.15 to 863.15 K. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam; read directly in docs/sources (2026-12-26) (locator: Section 7, Eq. (28), Table 30 (p. 30); read: direct)

**How it fits:** [region_of](#region_of) tells you when a point is in region 3, and [b23_pressure](#b23_pressure) gives its lower boundary. [state_pt](#state_pt) refuses region 3 because it has no density. The Rust module `region3` also holds `region3_pt`, which finds the density from a pressure.

### region5

**In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 50
- `t`: temperature in K, from 1073.15 to 2273.15

**Result:** A `State` with density, energy, enthalpy, entropy, heat capacities and speed of sound.

**It fails when:** an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`).

**Method:** Evaluates the IF97 region 5 equation and its derivatives.

**More detail:** The result describes very hot steam, at 1073.15 K to 2273.15 K and up to 50 MPa. The formula has the same form as the one of region 2: an ideal-gas part (6 terms) and a residual part (6 terms), but with `tau = 1000 K / t`. This is the 2007 revision of the IAPWS release. All properties follow from the derivatives of the [Gibbs free energy](https://en.wikipedia.org/wiki/Gibbs_free_energy).

**Uncertain form:** `region5_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `region5_propagate` also gives the gradient. Warning `near_limit`: p outside 0 to 50 MPa or t outside 1073.15 to 2273.15 K. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam; read directly in docs/sources (2026-12-26) (locator: Section 9, Eqs. (32) to (34), Tables 37 and 38 (pp. 36-38); read: direct)

**How it fits:** [state_pt](#state_pt) calls this function for you above 1073.15 K. Use [region2](#region2) for cooler steam.

### region_of

**In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 100 (at most 50 when `t` is above 1073.15)
- `t`: temperature in K, from 273.15 to 2273.15

**Result:** A `Region`: `One`, `Two`, `Three` or `Five`.

**It fails when:** an input is NaN, infinite or not more than 0, or an input is outside its range.

**Method:** Compares the point with the saturation line, the B23 boundary and the temperature limits.

**More detail:** IF97 splits the map of pressure and temperature into zones. This function tells you which zone holds a point, so you can choose the right equation. Up to 623.15 K the point is in region 1 when its pressure is at least the saturation pressure, and in region 2 otherwise. From 623.15 K to 863.15 K the point is in region 3 when its pressure is at least the [B23](#b23_pressure) pressure, and in region 2 otherwise. From 863.15 K up to 1073.15 K it is region 2. From 1073.15 K on, it is region 5. On the saturation line itself the liquid side wins. The result has no region 4, because the saturation line is a line, not a zone. With `f32` input, rounding near a line can change the region, so use `f64` there.

**Uncertain form:** none. `region_of` takes plain numbers only: its result is a region, not a number.

**How it fits:** [state_pt](#state_pt) calls this function and then the function of the zone. Use [region_of](#region_of) alone when you only need the zone. The lines it tests come from [saturation_pressure](#saturation_pressure) and [b23_pressure](#b23_pressure).

### state_pt

**In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 100 (at most 50 when `t` is above 1073.15)
- `t`: temperature in K, from 273.15 to 2273.15

**Result:** A `State`.

**It fails when:** an input is NaN, infinite or not more than 0, an input is outside its range, or the point is in region 3. Region 3 needs the density, so use `region3` for it.

**Method:** Finds the zone with `region_of`, then calls the function of that zone.

**More detail:** This is the function to try first. It finds the zone of the point with `region_of`, and then evaluates the equation of that zone: region 1, region 2 or region 5. The result is a `State` with all the properties of the water at that point. The point must be in the range 0 to 100 MPa (at most 50 MPa above 1073.15 K) and 273.15 K to 2273.15 K. For a point in region 3, the function fails, because that zone needs the density. On the saturation line, the liquid side wins.

**Uncertain form:** `state_pt_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `state_pt_propagate` also gives the gradient. Warning `near_limit`: p outside 0 to 100 MPa (0 to 50 MPa above 1073.15 K), t outside 273.15 to 2273.15 K, or within 2 std_dev of the saturation line or of 1073.15 K (a corner). Unavailable: an output whose value jumps across the saturation line or across 1073.15 K by more than 1 % of its std_dev has no std_dev, and the other outputs stay normal. Region 3 is an error, as in the plain call. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam; read directly in docs/sources (2026-12-26) (locator: Section 2 and Fig. 1 (pp. 4-5); Eq. (7), Eq. (15), Eq. (32); Eq. (30); read: direct)

**How it fits:** Call [region_of](#region_of) if you only need the zone. Call [region3](#region3) for region 3, and [saturated_liquid](#saturated_liquid) or [saturated_vapor](#saturated_vapor) for a chosen side of the boiling line. The `rho` in its result can feed [viscosity](#viscosity) and [thermal_conductivity_background](#thermal_conductivity_background).

### saturated_liquid

**In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.

**Inputs:**
- `t`: temperature in K, from 273.15 to 623.15

**Result:** A `State` of the liquid on the saturation line.

**It fails when:** `t` is NaN, infinite or not more than 0, or `t` is outside its range.

**Method:** Finds the saturation pressure, then evaluates the liquid equation at that point.

**More detail:** At the boiling point, liquid water and steam have the same pressure and the same temperature. This function gives the liquid one of the two states. It finds the saturation pressure for the temperature, and then evaluates the region 1 equation at that pressure and temperature. The range is 273.15 K to 623.15 K. Above that, the liquid lies in region 3, and the Rust module `region3` holds a function for it.

**Uncertain form:** `saturated_liquid_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `saturated_liquid_propagate` also gives the gradient. Warning `near_limit`: t outside 273.15 to 623.15 K. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam; read directly in docs/sources (2026-12-26) (locator: Section 2 and Fig. 1 (pp. 4-5); Eq. (7), Eq. (15), Eq. (32); Eq. (30); read: direct)

**How it fits:** Call [saturated_vapor](#saturated_vapor) for the other side. [saturation_pressure](#saturation_pressure) gives only the pressure. [region1](#region1) is the equation behind it.

### saturated_vapor

**In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.

**Inputs:**
- `t`: temperature in K, from 273.15 to 623.15

**Result:** A `State` of the steam on the saturation line.

**It fails when:** `t` is NaN, infinite or not more than 0, or `t` is outside its range.

**Method:** Finds the saturation pressure, then evaluates the steam equation at that point.

**More detail:** At the boiling point, liquid water and steam have the same pressure and the same temperature. This function gives the steam one of the two states. It finds the saturation pressure for the temperature, and then evaluates the region 2 equation at that pressure and temperature. The range is 273.15 K to 623.15 K. Above that, the steam lies in region 3, and the Rust module `region3` holds a function for it.

**Uncertain form:** `saturated_vapor_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `saturated_vapor_propagate` also gives the gradient. Warning `near_limit`: t outside 273.15 to 623.15 K. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam; read directly in docs/sources (2026-12-26) (locator: Section 2 and Fig. 1 (pp. 4-5); Eq. (7), Eq. (15), Eq. (32); Eq. (30); read: direct)

**How it fits:** Call [saturated_liquid](#saturated_liquid) for the other side. The difference of the two enthalpies is the heat of [vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization). [region2](#region2) is the equation behind it.

## Saturation line and region boundary

### saturation_pressure

**In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.

**Inputs:**
- `t`: temperature in K, from 273.15 to 647.096

**Result:** The pressure in MPa.

**It fails when:** `t` is NaN, infinite or not more than 0, or `t` is outside its range.

**Method:** Evaluates the IF97 saturation equation.

**More detail:** This is the [vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure) of water: the pressure at which water at the given temperature boils. Above it the water is liquid, below it the water is steam. The IF97 saturation equation is a quadratic in `beta = (p / 1 MPa)^(1/4)`. Its coefficients depend on `theta = t + n9 / (t - n10)`. The function solves it for `beta` and returns `p = beta^4`. The range is 273.15 K up to the critical temperature, 647.096 K.

**Uncertain form:** `saturation_pressure_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `saturation_pressure_propagate` also gives the gradient. Warning `near_limit`: t outside 273.15 to 647.096 K. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam; read directly in docs/sources (2026-12-26) (locator: Section 8, Eqs. (29) to (31), Table 34 (pp. 33-35); read: direct)

**How it fits:** [saturation_temperature](#saturation_temperature) is the inverse. [saturated_liquid](#saturated_liquid) and [saturated_vapor](#saturated_vapor) call it to get the full states. [region_of](#region_of) uses it to tell liquid from steam.

### saturation_temperature

**In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.

**Inputs:**
- `p`: pressure in MPa, from 0.000611212 to 22.064

**Result:** The temperature in K.

**It fails when:** `p` is NaN, infinite or not more than 0, or `p` is outside its range.

**Method:** Solves the IF97 saturation equation for the temperature.

**More detail:** This is the [boiling point](https://en.wikipedia.org/wiki/Boiling_point) of water at a given pressure. It is the inverse of the IF97 saturation equation, and the function solves the same quadratic in closed form. The range is 0.000611212 MPa up to the critical pressure, 22.064 MPa. For 1 MPa the result is about 453.036 K. That is about 179.9 °C.

**Uncertain form:** `saturation_temperature_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `saturation_temperature_propagate` also gives the gradient. Warning `near_limit`: p outside 0.000611212 to 22.064 MPa. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam; read directly in docs/sources (2026-12-26) (locator: Section 8, Eqs. (29) to (31), Table 34 (pp. 33-35); read: direct)

**How it fits:** [saturation_pressure](#saturation_pressure) is the inverse. Use the result as the `t` of [saturated_liquid](#saturated_liquid) or [saturated_vapor](#saturated_vapor).

### b23_pressure

**In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.

**Inputs:**
- `t`: temperature in K, from 623.15 to 863.15

**Result:** The pressure in MPa.

**It fails when:** `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite.

**Method:** Evaluates the IF97 B23 equation.

**More detail:** The B23 line is the border between region 2 (steam) and region 3 (dense water). Its equation is a quadratic: `p = n3 t^2 + n2 t + n1`. The result is the pressure of the border at the given temperature. It starts at 16.5291643 MPa at 623.15 K, where the border meets the saturation line, and it reaches 100 MPa at 863.15 K. A point above the line is in region 3, and a point below the line is in region 2.

**Uncertain form:** `b23_pressure_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `b23_pressure_propagate` also gives the gradient. Warning `near_limit`: t outside 623.15 to 863.15 K. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam; read directly in docs/sources (2026-12-26) (locator: Section 4, Eqs. (5) and (6), Table 1 (pp. 5-6); read: direct)

**How it fits:** [b23_temperature](#b23_temperature) is the inverse. [region_of](#region_of) uses this line to choose between region 2 and region 3.

### b23_temperature

**In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.

**Inputs:**
- `p`: pressure in MPa, from 16.5291643 to 100

**Result:** The temperature in K.

**It fails when:** `p` is NaN, infinite or not more than 0, `p` is outside its range, or the result is not finite.

**Method:** Evaluates the inverse of the IF97 B23 equation.

**More detail:** The B23 line is the border between region 2 (steam) and region 3 (dense water). This function is the inverse of the B23 pressure equation: `t = n4 + sqrt((p - n5) / n3)`. The result is the temperature of the border at the given pressure. The two functions are inverses of each other to about 1e-10, because the coefficients are rounded. The range is 16.5291643 MPa to 100 MPa.

**Uncertain form:** `b23_temperature_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `b23_temperature_propagate` also gives the gradient. Warning `near_limit`: p outside 16.5291643 to 100 MPa. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam; read directly in docs/sources (2026-12-26) (locator: Section 4, Eqs. (5) and (6), Table 1 (pp. 5-6); read: direct)

**How it fits:** [b23_pressure](#b23_pressure) is the inverse. [region_of](#region_of) uses the line to choose between region 2 and region 3.

## Viscosity, heat conduction and surface tension

### viscosity

**In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.

**Inputs:**
- `rho`: density in kg/m³, 0 or more
- `t`: temperature in K, from 273.15 to 1173.15

**Result:** The viscosity in Pa s (the industrial form of the IAPWS release).

**It fails when:** `rho` is NaN, infinite or negative, `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite.

**Method:** Evaluates the IAPWS 2008 viscosity equation.

**More detail:** [Viscosity](https://en.wikipedia.org/wiki/Viscosity) is the resistance of a fluid to flow. The result is the dynamic viscosity in Pa s. The equation is the IAPWS 2008 release in its industrial form, which sets the critical enhancement factor to 1. It uses the reduced temperature `t / 647.096` and the reduced density `rho / 322`. The function does not check that the density and temperature fit together. That check is up to you.

**Uncertain form:** `viscosity_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `viscosity_propagate` also gives the gradient. Warning `near_limit`: rho below 0 or t outside 273.15 to 1173.15 K. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R12-08, Release on the IAPWS Formulation 2008 for the Viscosity of Ordinary Water Substance; the industrial form (mu2 = 1), coefficients and check values as recalled by the seed author; release not read (locator: missing; read: none) The source is not yet read.

**How it fits:** Get the density from [state_pt](#state_pt) or [region3](#region3). [thermal_conductivity_background](#thermal_conductivity_background) takes the same inputs.

### thermal_conductivity_background

**In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.

**Inputs:**
- `rho`: density in kg/m³, 0 or more
- `t`: temperature in K, from 273.15 to 1173.15

**Result:** The thermal conductivity in W/(m K).

**It fails when:** `rho` is NaN, infinite or negative, `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite.

**Method:** Evaluates the IAPWS conductivity equation without the critical enhancement.

**More detail:** [Thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity) tells how fast heat flows through the water. The result is the product of a dilute-gas part and a density part, from the IAPWS 2011 release. It leaves out the critical enhancement, an extra effect near 647 K and 22 MPa. Near that point the true value is larger. The temperature range is 273.15 K to 1173.15 K, and the density can be any value from 0 up.

**Uncertain form:** `thermal_conductivity_background_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `thermal_conductivity_background_propagate` also gives the gradient. Warning `near_limit`: rho below 0 or t outside 273.15 to 1173.15 K. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R15-11, Release on the IAPWS Formulation 2011 for the Thermal Conductivity of Ordinary Water Substance; lambda0 and lambda1 and the check values with lambda2 = 0, as recalled by the seed author; read directly in docs/sources (2026-12-26) (locator: Section 2.6, Eqs. (15) to (17) (pp. 5-6), Tables 1 and 2 (p. 6); read: direct)

**How it fits:** Use [thermal_conductivity](#thermal_conductivity) instead when the state can be near the critical point. Get the density from [state_pt](#state_pt) or [region3](#region3).

### thermal_conductivity

**In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.

**Inputs:**
- `p`: pressure in MPa, more than 0 (up to 100 MPa below 1073.15 K, 50 MPa above)
- `t`: temperature in K, from 273.15 to 1173.15

**Result:** The thermal conductivity in W/(m K). Example: 20 MPa and 620 K give 0.481485 W/(m K).

**It fails when:** `p` or `t` is NaN, infinite or not more than 0, a value is outside its range, or the result is not finite.

**Method:** Evaluates the IAPWS R15-11 industrial equation with the critical enhancement.

**More detail:** This is the [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity) of the IAPWS R15-11 industrial equation. The result is the sum of the background value and a critical enhancement. The enhancement grows when the water is close to the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29), where the water reacts strongly to small changes. It is 0 in region 5 and at zero density. The pressure range is up to 100 MPa below 1073.15 K and up to 50 MPa above. For 20 MPa and 620 K the result is 0.481485 W/(m K).

**Uncertain form:** `thermal_conductivity_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `thermal_conductivity_propagate` also gives the gradient. Warning `near_limit`: an input outside the range of `state_pt` and of 1173.15 K, or within 2 std_dev of the saturation line, of 1073.15 K or of a density row of the susceptibility (a corner). Unavailable: an output whose value jumps at one of these places by more than 1 % of its std_dev has no std_dev, with the reason. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R15-11, Release on the IAPWS Formulation 2011 for the Thermal Conductivity of Ordinary Water Substance (docs/sources/iapws-thcond.pdf, sha256 in PROVENANCE.md); Eq. 15, 18 to 26, Tables 3 and 6, Tables 7 to 9 (locator: Eq. (15), (18) to (26), Table 3, Table 6, Tables 7, 8 and 9; read: direct)

**How it fits:** [thermal_conductivity_background](#thermal_conductivity_background) leaves out the enhancement. [thermal_conductivity_rho_t](#thermal_conductivity_rho_t) takes a density instead of a pressure.

### thermal_conductivity_rho_t

**In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).

**Inputs:**
- `rho`: density in kg/m³, more than 0
- `t`: temperature in K, within region 3

**Result:** The thermal conductivity in W/(m K). Example: 222 kg/m³ and 647.35 K give 0.366879 W/(m K).

**It fails when:** `rho` is NaN, infinite or not more than 0, the state is outside region 3, or the result is not finite.

**Method:** Evaluates the IAPWS R15-11 industrial equation with the critical enhancement.

**More detail:** This function gives the same value as `thermal_conductivity`, but you give the density and the temperature. It works only inside region 3, the zone near the critical point where density is the natural input. The critical enhancement is part of the result. For 222 kg/m³ and 647.35 K the result is 0.366879 W/(m K). The state must be in region 3, or the function fails.

**Uncertain form:** `thermal_conductivity_rho_t_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `thermal_conductivity_rho_t_propagate` also gives the gradient. Warning `near_limit`: rho at or below 0, t outside 623.15 to 863.15 K, or within 2 std_dev of a density row of the susceptibility (a corner). Unavailable: an output whose value jumps at a density row by more than 1 % of its std_dev has no std_dev, with the reason. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R15-11, Release on the IAPWS Formulation 2011 for the Thermal Conductivity of Ordinary Water Substance (docs/sources/iapws-thcond.pdf, sha256 in PROVENANCE.md); Eq. 15, 18 to 26, Tables 3 and 6, Tables 7 to 9 (locator: Eq. (15), (18) to (26), Table 3, Table 6, Tables 7, 8 and 9; read: direct)

**How it fits:** [thermal_conductivity](#thermal_conductivity) takes pressure and temperature. Get region 3 states from [region3](#region3).

### surface_tension

**In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.

**Inputs:**
- `t`: temperature in K, from 273.15 to 647.096

**Result:** The surface tension in N/m. It is zero at 647.096 K.

**It fails when:** `t` is NaN, infinite or not more than 0, or `t` is outside its range.

**Method:** Evaluates the IAPWS surface tension equation.

**More detail:** [Surface tension](https://en.wikipedia.org/wiki/Surface_tension) is the force per unit length at the surface of the liquid, in N/m. It is why drops are round. The equation is `sigma = 0.2358 tau^1.256 (1 - 0.625 tau)` with `tau = (647.096 - t) / 647.096`. It reaches 0 at the critical temperature, 647.096 K, because liquid and steam then look the same. The function returns 0 exactly for `tau` at or below 0. The range is 273.15 K to 647.096 K.

**Uncertain form:** `surface_tension_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `surface_tension_propagate` also gives the gradient. Warning `near_limit`: t outside 273.15 to 647.096 K. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R1-76(2014), Revised Release on Surface Tension of Ordinary Water Substance; the equation and two table values as recalled by the seed author; release not read (locator: missing; read: none) The source is not yet read.

**How it fits:** The temperature range matches [saturation_pressure](#saturation_pressure), because the surface lies between liquid and steam. [viscosity](#viscosity) is another transport property.

## Electrical and optical properties

### dielectric_constant

**In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.

**Call:** `ricemath_steam::dielectric_constant(300.0_f64, 55.317_35 * 18.015_268)` gives about 77.74735.

**Inputs:** Temperature `t` in K, from 238 to 873, and mass density `rho` in kg/m³, from 0 to 1300. The density limit is a crate bound; the IAPWS release states a pressure limit of 1000 MPa. Density and temperature alone do not check that pressure limit.

**Result:** The static dielectric constant (relative permittivity), without units. At zero density it is 1.

**It fails when:** an input is NaN or infinite, `t` is not positive, or `rho` is negative (`InvalidInput`); an input is outside the stated bounds (`OutOfRange`); or the result is not finite (`NoValue`). Input errors name `t` or `rho`, checked in that order.

**Method:** Evaluates the IAPWS R8-97 correlation factor and dielectric equation. Both `f32` and `f64` inputs are evaluated in `f64` and rounded once to the input type. It supports `no_std` and allocates nothing.

**Density:** Pass density directly. `state_pt(p, t)?.rho` supplies IF97 density where that function is valid. The release uses IAPWS-95 density, so using IF97 density changes the result slightly.

**More detail:** The [dielectric constant](https://en.wikipedia.org/wiki/Relative_permittivity) (relative permittivity) tells how much a material weakens an electric field, compared with a vacuum. Water is high because its molecules are [polar](https://en.wikipedia.org/wiki/Chemical_polarity) and turn in the field. The IAPWS R8-97 correlation uses a factor `g` for how the molecules line up. It then solves for the constant with the molecule's dipole moment and polarizability. The result is 1 at zero density. The temperature range is 238 K to 873 K.

**Uncertain form:** `dielectric_constant_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `dielectric_constant_propagate` also gives the gradient. Warning `near_limit`: t outside 238 to 873 K or rho outside 0 to 1300 kg/m³. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R8-97, Release on the Static Dielectric Constant of Ordinary Water Substance for Temperatures from 238 K to 873 K and Pressures up to 1000 MPa (docs/sources/iapws-r8-97-dielectric.pdf) (locator: Equations 3, 4, 5 and 7, Tables 1, 2 and 4, as named in the module doc of src/dielectric.rs; read: direct)

**How it fits:** [refractive_index](#refractive_index) is the optical partner of this value. Get the density from [state_pt](#state_pt) (see the Density note).

### refractive_index

**In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.

**Call:** `ricemath_steam::refractive_index(273.15_f64, 999.84, 0.589)` gives about 1.334344.

**Inputs:** Temperature `t` in K, from 261.15 to 773.15; mass density `rho` in kg/m³, from 0 to 1060; and vacuum wavelength `wavelength` in micrometres, from 0.2 to 1.1.

**Result:** The refractive index relative to vacuum, without units. At zero density it is 1.

**It fails when:** an input is NaN or infinite, `t` or `wavelength` is not positive, or `rho` is negative (`InvalidInput`); an input is outside the stated bounds (`OutOfRange`); or the result is not finite (`NoValue`). Input errors name `t`, `rho` or `wavelength`, checked in that order.

**Method:** Evaluates the IAPWS R9-97 Lorentz-Lorenz equation. Both `f32` and `f64` inputs are evaluated in `f64` and rounded once to the input type. It supports `no_std` and allocates nothing.

**Density:** Pass density directly. `state_pt(p, t)?.rho` supplies IF97 density where that function is valid. The release uses IAPWS-95 density, so using IF97 density changes the result slightly.

**More detail:** The [refractive index](https://en.wikipedia.org/wiki/Refractive_index) tells how much light slows down in the material, compared with a vacuum. The IAPWS R9-97 equation uses the [Lorentz-Lorenz equation](https://en.wikipedia.org/wiki/Lorentz%E2%80%93Lorenz_equation), which links the index to the density. A sum `X` of terms in density, temperature and wavelength feeds `n = sqrt((1 + 2 X) / (1 - X))`. The result is 1 at zero density. The wavelength is in micrometres, from 0.2 to 1.1. For 273.15 K, 999.84 kg/m³ and 0.589 micrometres the result is about 1.334344.

**Uncertain form:** `refractive_index_u` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, and gives the same value with a `std_dev`; `refractive_index_propagate` also gives the gradient. Warning `near_limit`: t outside 261.15 to 773.15 K, rho outside 0 to 1060 kg/m³ or wavelength outside 0.2 to 1.1 um. No jump: both sides of every limit are one formula, so no output is unavailable. See the [guide](../guide/numbers-with-an-uncertainty.md).
**Sources:** IAPWS R9-97, Release on the Refractive Index of Ordinary Water Substance as a Function of Wavelength, Temperature and Pressure (docs/sources/iapws-r9-97-refractive.pdf) (locator: Equation 1 and Tables 1 and 3, as named in the module doc of src/refractive.rs; read: direct)

**How it fits:** [dielectric_constant](#dielectric_constant) is the electric partner of this value. Get the density from [state_pt](#state_pt) (see the Density note).

## New in Ada: wet steam

Ada now has `Quality_Ph`, `Quality_Ps` and `Wet_Properties_Px` (see [docs/ada.md](../ada.md)). Units are MPa, kJ/kg, kJ/(kg K) and m³/kg. Errors are `Invalid_Input`, `Out_Of_Range` and `No_Value`. Example: `Wet_Properties_Px (1.0, 0.5)` gives v = 0.0977380590363968, u = 1672.16313197364, h = 1769.90119101004 and s = 4.36170517362565. Ada also has `State_Ph`, `State_Ps` and `Thermal_Coefficients_Pt`, and each of them also takes measured inputs (value, standard deviation): `Unc.State_Ph ((3.0, 0.01), (1000.0, 5.0))` gives the state with a standard deviation for each output, and `Sel.State_Ph (3.0, 1000.0)` is the plain call.

## Numbers with an uncertainty (Ada, Fortran and COBOL)

You can skip this section. The plain calls in Ada, Fortran and COBOL do not change. In Ada and Fortran, give each input as one measured number (value, standard deviation), in the order of the plain call, and the same function name gives a result with a standard deviation. In COBOL, call the `_propagate` function of the C library with the items whose names end in `-U` (copybook `RMUNCRT`). The value is the same as the plain call. A standard deviation of 0 means an exact input. A note says `near_limit` (with the input) or `unavailable` (with the reason); the status stays 0.

### Fortran: all 34 functions with a standard deviation

Each of the 34 functions of the C uncertainty header has a form with a `measured` input in Fortran, through the generic name of the plain procedure (for example `rm_steam_region5`). A function with more than one output gives an array of `measured_out`; the array must have at least as many elements as the function has outputs, or the status is `invalid_input`. The `_f32` forms with an uncertainty are not in Fortran. The list and the tests are in `fortran/README.md`, `fortran/test/uncertain_more.f90` and `tests/fortran_uncertain_coverage.rs`.

### COBOL: 23 more C functions (call and test)

COBOL has no wrapper layer: each function is the C function of `capi/include/ricemath_steam.h`, called with `CALL STATIC` and a status in `RETURNING` (0 is success; a bad input gives a non-zero status and fills `RM-STEAM-ERROR-DETAIL`, and no error crosses the call). The program `cobol/tests/missing.cob` calls all of them, and `sh cobol/tests/run_missing.sh` checks them against the reference files of the library at the bound of the Rust tests (`|y - o| <= k eps scale`) and with one invalid input for each. Units: pressure MPa, temperature K, density kg/m3, enthalpy kJ/kg, entropy kJ/(kg K), viscosity Pa s, conductivity W/(m K).

| C function | Inputs (`BY VALUE`) | Result (`BY REFERENCE`) |
| --- | --- | --- |
| `rm_steam_b23_pressure`, `rm_steam_b23_temperature` | T (K) or p (MPa) | `COMP-2`, MPa or K |
| `rm_steam_viscosity`, `rm_steam_thermal_conductivity_background` | rho (kg/m3), T (K) | `COMP-2`, Pa s or W/(m K) |
| `rm_steam_saturation_pressure_slope`, `rm_steam_saturation_temperature_slope`, `rm_steam_vaporization_enthalpy` | T (K) or p (MPa) | `COMP-2`, MPa/K, K/MPa, kJ/kg |
| `rm_steam_quality_ph`, `rm_steam_quality_ps` | p, then h or s | `COMP-2`, dryness 0 to 1 |
| `rm_steam_region_of` | p, T | `BINARY-LONG`, region number 1, 2, 3 or 5 |
| `rm_steam_state_pt`, `_state_ph`, `_state_ps`, `_region3_pt`, `_region5_ph`, `_region5_ps` | p and T, h or s | record `RM-STEAM-STATE` (copybook `RMSTATE`) |
| `rm_steam_saturated_liquid`, `_saturated_vapor`, `_saturated_liquid_region3`, `_saturated_vapor_region3` | T (K) | record `RM-STEAM-STATE` |
| `rm_steam_thermal_coefficients_pt`, `rm_steam_region5_thermal_coefficients` | p, T | table of 3 `COMP-2`: alpha (1/K), kappa (1/MPa), mu (K/MPa) |
| `rm_steam_wet_properties_px` | p, x | table of 4 `COMP-2`: v, u, h, s |

A call that gives a record or a table uses `BY REFERENCE` for the record or the table, then `BY REFERENCE RM-STEAM-ERROR-DETAIL`. The forms with an uncertainty are the `_propagate` calls described in the section on uncertain numbers below. The `_f32` forms need `COMP-1` items and are not tested here. No function of the list is left out.

Example (output of `cobol/tests/missing.cob` with T = 373.15 K; the result is kJ/kg):

    CALL STATIC "rm_steam_vaporization_enthalpy" USING BY VALUE T
         BY REFERENCE OUT1 BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

gives `2256.472874223131`. With p = 1 MPa and h = 1500 kJ/kg, `rm_steam_quality_ph` gives `0.3660165435324292`. With T = 700 K, `rm_steam_b23_pressure` gives `30.4771966184141` MPa. With p = 1 MPa and T = 300 K, `rm_steam_state_pt` gives `RM-STATE-V` = `0.001003048947481398` m3/kg.

### COBOL: state pairs, ionization, property lookup and bulk calls

The [COBOL page](../../cobol/README.md) gives complete `CALL STATIC` forms for
`region1`, `region2`, `region5`, `saturation_pressure`, `saturation_temperature`,
`thermal_conductivity`, `state_px`, `state_tx`, `state_ts`, `state_tv`, `state_trho`,
`state_pv`, `state_hs`, `pressures_ts`, `ionization_pkw`, `ionization_pkw_pt`,
`ionization_pkw_saturated_liquid`, `neutral_ph`, `property` and `property_text`.
It also documents `version`, `function_count`, `function_id`, `function_shape`,
`call_batch`, `call_batch_stats`, `summary_merge` and `stats_merge`.

`RMBULK` and `RMSUM` describe the bulk records for the 64-bit `size_t` ABI.
`sh cobol/tests/run_gaps.sh` replays the state-pair and ionization reference data,
property compatibility pins, row errors and bulk statistics and merges. The existing
uncertainty examples replay the region, saturation and conductivity plain and
`_propagate` calls. For the six corresponding `_u` calls, GnuCOBOL cannot pass
C measured structs by value; use the array-based `_propagate` interface instead.
The technical reasons are recorded in `docs/language-coverage.md`.

### COBOL: uncertainty forms

All 34 functions with an uncertainty form have a `-U` entry in COBOL: `b23_pressure`, `b23_temperature`, `dielectric_constant`, `quality_ph`, `quality_ps`, `refractive_index`, `region1`, `region2`, `region2_metastable`, `region3`, `region3_pt`, `region5`, `region5_ph`, `region5_ps`, `region5_thermal_coefficients`, `saturated_liquid`, `saturated_liquid_region3`, `saturated_vapor`, `saturated_vapor_region3`, `saturation_pressure`, `saturation_pressure_slope`, `saturation_temperature`, `saturation_temperature_slope`, `state_ph`, `state_ps`, `state_pt`, `surface_tension`, `thermal_coefficients_pt`, `thermal_conductivity`, `thermal_conductivity_background`, `thermal_conductivity_rho_t`, `vaporization_enthalpy`, `viscosity`, `wet_properties_px`. The `_f32` form is counted with its f64 form. The plain call does not change. The call with an uncertainty is the C function with the ending `_propagate`, with the items of copybook `RMUNCRT`. The value has the same bits as the plain result. The standard deviation uses the full gradient and the correlation matrix (`BY VALUE 0` is the identity). A note says `near_limit` or `unavailable`; the status stays 0. The test `tests/cobol_uncertainty_coverage.rs` runs in the gate and fails when a function has no `-U` entry.

Plain call (surface tension, T in K):

    CALL STATIC "rm_steam_surface_tension" USING BY VALUE T
         BY REFERENCE OUT1 BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

Call with an uncertainty (`RM-IN-STD-DEV-U (1)` is the standard deviation of T; the result and its standard deviation are `RM-OUT-VALUE-U (1)` and `RM-OUT-STD-DEV-U (1)`):

    CALL STATIC "rm_steam_surface_tension_propagate"
         USING BY REFERENCE RM-IN-VALUE-U (1) BY REFERENCE RM-IN-STD-DEV-U (1) BY VALUE 0
         BY REFERENCE RM-OUT-VALUE-U (1) BY REFERENCE RM-OUT-STD-DEV-U (1)
         BY REFERENCE RM-OUT-NOTE-U (1) BY REFERENCE RM-GRAD-U (1)
         BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC

## Numbers with an uncertainty (Rust)

You can skip this section. The calls above need no uncertainty and do not change. A Rust program that has a measured number with a standard deviation can use the `_u` form of these functions. Give each input as `Measured::new(value, std_dev)`, in the order of the plain call. The result has the same value as the plain call, and a standard deviation for each output. The `_propagate` form takes arrays and returns the gradient too. A standard deviation of 0 means an exact input.

Plain call: `let h = state_pt(10.0, 500.0)?.h;`. Uncertain call: `let h = state_pt_u(Measured::new(10.0, 0.01)?, Measured::new(500.0, 0.5)?)?.h?;`.

- `state_pt_u`, `state_ph_u`, `state_ps_u`, `saturated_liquid_u`, `saturated_vapor_u`, `region5_ph_u`, `region5_ps_u`: each gives the ten fields of a state with a standard deviation. For `state_ph_u`, `state_ps_u`, `region5_ph_u` and `region5_ps_u` the slope is the implicit one of the equation that the plain call solves.
- `thermal_coefficients_pt_u` and `region5_thermal_coefficients_u`: the coefficients with a standard deviation.
- `quality_ph_u` and `quality_ps_u`: the vapor quality with a standard deviation. `wet_properties_px_u`: volume, internal energy, enthalpy and entropy of wet steam.
- `surface_tension_u` and `viscosity_u`: the value with a standard deviation.
- `region1_u`, `region2_u`, `region2_metastable_u`: the ten fields of a state with a standard deviation. These calls have no formula seam; only a range limit gives the `near_limit` warning. For `region2_metastable_u` the limits of `t` are those at the nominal pressure (the 5 % moisture line and saturation).
- `region3_u`, `region3_pt_u`, `saturated_liquid_region3_u`, `saturated_vapor_region3_u`, `region5_u`: the ten fields of a state with a standard deviation. These calls have no formula seam; only a range limit gives the `near_limit` warning. The density of `region3_pt_u` and of the two saturated calls has the implicit slope of the equation that the plain call solves. Near the critical point that slope is not finite, and the outputs that need it are unavailable.
- `thermal_conductivity_background_u`: the value with a standard deviation; no formula seam. `thermal_conductivity_rho_t_u` and `thermal_conductivity_u`: the value with a standard deviation. Within 2 standard deviations of a density row of the susceptibility, of the saturation line or of 1073.15 K the corner rule gives the `near_limit` warning and the jump rule makes the result unavailable. The `_propagate` form of each call gives the gradient.
- `saturation_pressure_u`, `saturation_pressure_slope_u`, `saturation_temperature_u`, `saturation_temperature_slope_u`, `vaporization_enthalpy_u`: the value with a standard deviation. The slope of `saturation_temperature_u` is the implicit one, `1 / (dp/dT)`. There is no seam at 595 K: both sides are the same equation.
- `refractive_index_u` and `dielectric_constant_u`: the value with a standard deviation. A density of 0 is the edge of the range and gives the `near_limit` warning when its standard deviation is above 0.

A warning `near_limit` comes with the result when the number, plus or minus 2 standard deviations, leaves the range of an input. Near the saturation line (`state_pt_u` in regions 1 and 2) or near 1073.15 K (regions 2 and 5) the formula changes. When the output changes by at most 1 % of its standard deviation (a corner) the result comes with the warning. When it changes by more (a jump) that output is unavailable, with a reason, and the other outputs stay normal. The table of these places is in `docs/uncertainty-scope.md`. `region_of` has no `_u` form: its result is a region name, not a number. `thermal_conductivity` and `thermal_conductivity_rho_t` have no `_u` form yet.

### Numbers with an uncertainty in Java

You can skip this part. The plain Java calls do not change. A Java program that has a measured number with a standard deviation can call the same method with `Measured` arguments. Plain call: `double h = Steam.region1(3.0, 300.0).h();`. Uncertain call: `UncertainResult h = Steam.region1(new Measured(3.0, 0.05), new Measured(300.0, 2.0)).h();`. The result has `value()`, `stdDev()` and `gradient()`. The `near_limit` warning and the unavailable output follow the rules above. The [Java README](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) has the full example.

## Rust batch functions

Pass equally sized input and output slices. Empty slices are valid. Each output has the scalar bits or error. A `BatchError::LengthMismatch` leaves all outputs unchanged. Input rules and units match the scalar functions. Both `f32` and `f64` use scalar arithmetic.

### b23_pressure_batch

**In plain words:** Gives boundary pressures for a list of temperatures.

**More detail:** This is [b23_pressure](#b23_pressure) on a list of temperatures. The function writes one result for each input. The result is the scalar value or the scalar error. If the two slices differ in length, the function writes nothing and returns `BatchError::LengthMismatch`. Empty slices are valid.

**Uncertain form:** none. `b23_pressure_batch` takes plain numbers only: it works on lists.

**How it fits:** The scalar function is [b23_pressure](#b23_pressure). [b23_temperature_batch](#b23_temperature_batch) does the opposite way.

### b23_temperature_batch

**In plain words:** Gives boundary temperatures for a list of pressures.

**More detail:** This is [b23_temperature](#b23_temperature) on a list of pressures. The function writes one result for each input. The result is the scalar value or the scalar error. If the two slices differ in length, the function writes nothing and returns `BatchError::LengthMismatch`. Empty slices are valid.

**Uncertain form:** none. `b23_temperature_batch` takes plain numbers only: it works on lists.

**How it fits:** The scalar function is [b23_temperature](#b23_temperature). [b23_pressure_batch](#b23_pressure_batch) does the opposite way.

### saturation_pressure_batch

**In plain words:** Gives saturation pressures for a list of temperatures.

**More detail:** This is [saturation_pressure](#saturation_pressure) on a list of temperatures. The function writes one result for each input. The result is the scalar value or the scalar error. If the two slices differ in length, the function writes nothing and returns `BatchError::LengthMismatch`. Empty slices are valid.

**Uncertain form:** none. `saturation_pressure_batch` takes plain numbers only: it works on lists.

**How it fits:** The scalar function is [saturation_pressure](#saturation_pressure). [saturation_temperature_batch](#saturation_temperature_batch) does the opposite way.

### saturation_temperature_batch

**In plain words:** Gives saturation temperatures for a list of pressures.

**More detail:** This is [saturation_temperature](#saturation_temperature) on a list of pressures. The function writes one result for each input. The result is the scalar value or the scalar error. If the two slices differ in length, the function writes nothing and returns `BatchError::LengthMismatch`. Empty slices are valid.

**Uncertain form:** none. `saturation_temperature_batch` takes plain numbers only: it works on lists.

**How it fits:** The scalar function is [saturation_temperature](#saturation_temperature). [saturation_pressure_batch](#saturation_pressure_batch) does the opposite way.

### batch_kernel

**In plain words:** Tells which batch kernel is active. It returns `"scalar"` and takes no inputs.

**More detail:** A batch function runs a small routine, called a kernel, on each value. This function names the kernel in use. Without the Cargo feature `simd`, it always returns `"scalar"`. With the feature, the documented values are also `"avx2"` and `"neon"`. The kernel never changes the results.

**Uncertain form:** none. `batch_kernel` takes plain numbers only: it is a helper, not a calculation.

**How it fits:** Call it next to the batch functions, for example [saturation_pressure_batch](#saturation_pressure_batch), to log which kernel ran.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->


## by_name: one call by property name

**Uncertain form:** none. The `by_name` functions take plain numbers only.

`ricemath_steam::by_name::property(output, input1, value1, input2, value2) -> Result<f64, Error>`
gives any property from any supported pair (P,T), (P,H), (P,S), (P,Quality), (T,Quality), (T,S),
(T,Volume), (T,Density), (P,Volume), (H,S), in either order. Units: SI of the crate (see
`docs/expansion/property-by-name-rs.md`); values are IAPWS-IF97, not CoolProp.

```rust
use ricemath_steam::by_name::{Property, property};
let rho = property(Property::Density, Property::Pressure, 10.0, Property::Temperature, 700.0)?;
```

`property_text(output, input1, value1, input2, value2)` takes names: `"density"` or `"D"`,
`"P"`, `"T"`. Example: `property_text("D", "P", 10.0, "T", 700.0)?`.

## All properties in one call (Rust now)

This function is in Rust now (`ricemath_steam::whole_task`). The other languages do not have it yet.

**Uncertain form:** `steam_state_u` takes `Measured` values for `p` and `t`. The C forms do not cover it: the result is a record, and each part has its own form for uncertain numbers.

`ricemath_steam::whole_task::steam_state(p, t) -> Result<SteamState, Error>` gives the phase (`Liquid`, `Vapor` or `Supercritical`), the region, the state (`rho`, `v`, `u`, `h`, `s`, `cp`, `cv`, `w`), the saturation temperature at `p`, the saturation pressure at `t`, the difference to saturation (above 0 is superheat, below 0 is subcooling), the viscosity in Pa s and the thermal conductivity in W/(m K), all in one record. `p` is in MPa (absolute, not bar or Pa) and `t` is in K (not degC).

```rust
use ricemath_steam::whole_task::{Phase, steam_state};
let s = steam_state(1.0_f64, 300.0)?;
assert_eq!(s.phase, Phase::Liquid); // rho = 996.96 kg/m3, saturation temperature 453.04 K
```

It fails when `p` or `t` is NaN, infinite or not more than 0, when a value is outside the range of `state_pt` or `t` is above 1173.15 K, and in region 3 below 647.096 K (the error names `region3`, which needs the density). On the saturation line the liquid side wins; use `saturated_vapor`, `state_px` or `state_tx` for wet steam.

**Sources:** no new source; the function joins the other functions of this page. The critical point values are those of IAPWS-IF97 (locator missing, read none).

## Ionization constant of water (Rust)

**Uncertain form:** none. The ionization functions take plain numbers only.

The ionization constant of water, pKw = -log10(Kw), and the neutral pH (pKw / 2), by IAPWS R11-24 (2024). The molal standard state is used for the ions. Module `ricemath_steam::ionization`.

- `ionization_pkw(t, rho)`: t in K, rho (mass density) in kg/m^3. Range 273.15 <= t <= 1273.15 K and 0 <= rho <= 1690 kg/m^3; outside it returns an error.
  ```rust
  let pkw = ricemath_steam::ionization::ionization_pkw(300.0_f64, 1000.0).unwrap(); // 13.906672
  ```
- `ionization_pkw_pt(p, t)`: p in MPa, t in K; the density is that of `state_pt`. Range 0 < p <= 1000 MPa, 273.15 <= t <= 1273.15 K.
  ```rust
  let pkw = ricemath_steam::ionization::ionization_pkw_pt(0.1_f64, 298.15).unwrap();
  ```
- `ionization_pkw_saturated_liquid(t)`: t in K, 273.15 <= t <= 647.096 K.
  ```rust
  let pkw = ricemath_steam::ionization::ionization_pkw_saturated_liquid(298.15_f64).unwrap();
  ```
- `neutral_ph(p, t)`: pKw / 2 at p in MPa and t in K (range as `ionization_pkw_pt`).
  ```rust
  let ph = ricemath_steam::ionization::neutral_ph(0.1_f64, 298.15).unwrap();
  ```

## State pairs, by-name call and ionization constant in C and Python

The C library has all of these functions, each with an `_f32` twin: `rm_steam_state_px`, `rm_steam_state_tx`, `rm_steam_state_tv`, `rm_steam_state_trho`, `rm_steam_state_pv`, `rm_steam_state_hs`, `rm_steam_state_ts`, `rm_steam_pressures_ts`, `rm_steam_ionization_pkw`, `rm_steam_ionization_pkw_pt`, `rm_steam_ionization_pkw_saturated_liquid`, `rm_steam_neutral_ph`, `rm_steam_property` (property and inputs as integer codes 0 to 14) and `rm_steam_property_text` (the same with names as text). Units and ranges are those of the Rust functions above. Each call returns a status code, writes the result to a caller buffer and fills the error detail.

When `state_ts` finds two pressures for one entropy, it returns the error `ambiguous`; the detail has both pressures in `expected_value` and `found_value` (flags 8 and 16 of `set`). `pressures_ts` gives both pressures directly.

Python (ctypes layer, same names, with `_f32` twins) has all of them: `steam.state_px(1.0, 0.5)`, `steam.ionization_pkw_pt(0.1, 298.15)`, `steam.property_text("D", "P", 10.0, "T", 700.0)`. The Python page has the examples whose output the tests check. The pyo3 module does not have them: when the pyo3 module is used, these functions need the C library as well.

Not yet available in C#, Java, MATLAB and Octave, R, Fortran, COBOL and the Excel XLL: the bindings were not written in this change. The C functions exist, so those languages can call them.

JavaScript and TypeScript (WebAssembly): all functions of this section, as `statePx`, `stateTx`, `stateTs`, `stateTv`, `stateTrho`, `statePv`, `stateHs`, `pressuresTs`, `ionizationPkw`, `ionizationPkwPt`, `ionizationPkwSaturatedLiquid`, `neutralPh`, `property` (integer codes 0 to 14) and `propertyText` (names as text). Example: `steam.f64.propertyText("D", "P", 10, "T", 700)` gives 35.3507 kg/m3. The test `wasm/tests/pairs.mjs` checks them against the reference files. The page `wasm/js/README.md` has the details.

Excel add-in (Office.js): `STEAM.STATE_PX`, `STEAM.STATE_TX`, `STEAM.STATE_TS`, `STEAM.STATE_TV`, `STEAM.STATE_TRHO`, `STEAM.STATE_PV`, `STEAM.STATE_HS`, `STEAM.PRESSURES_TS`, `STEAM.IONIZATION_PKW`, `STEAM.IONIZATION_PKW_PT`, `STEAM.IONIZATION_PKW_SATURATED_LIQUID` and `STEAM.NEUTRAL_PH` take the same inputs as the Rust functions. The by-name call is one worksheet function with five arguments: `=STEAM.PROPERTY("D", "P", 10, "T", 700)` gives 35.350699875 (output name, input name 1, value 1, input name 2, value 2). The page `docs/excel.md` has an example for each, and `excel/tests/page_examples.test.ts` replays them. The `_U` forms and the Excel XLL do not have these functions yet: the XLL needs a C wrapper for each one. A wet state has `cp`, `cv` and `w` as #NUM! in the cells.

Go (native port, no cgo): all functions of this section, as `StatePx`, `StateTx`, `StateTs`, `PressuresTs`, `StateTv`, `StateTrho`, `StatePv`, `StateHs`, `StateFrom`, `PropertyOf`, `PropertyText`, `IonizationPkw`, `IonizationPkwPt`, `IonizationPkwSaturatedLiquid` and `NeutralPh`. Example: `steam.PropertyText("D", "P", 10.0, "T", 700.0)` gives 35.350700 kg/m3. The Go README has an example for each, and its test checks the output. In Go, `PropertyOf` and `PropertyText` take the `Prop...` constants or names; the `_f32` twins are the same functions with `float32` arguments.

Ada (native port): the generic packages `Generic_State_Pairs` (`State_Px`, `State_Tx`, `State_Ts`, `State_Tv`, `State_Trho`, `State_Pv`, `State_Hs`, `Pressures_Ts`), `Generic_By_Name` (`State_From`, `Property_Of`, `Property_Text`) and `Generic_Ionization` (`Pkw`, `Pkw_Pt`, `Pkw_Saturated_Liquid`, `Neutral_Ph`) have all of the functions of this section. Example: `Pkw (300.0, 1000.0)` gives 13.906672; the AUnit test checks it against the reference file. The page `docs/ada.md` has the details.

## Bulk statistics in the call

`ricemath_steam::bulk::call_batch_stats` and `merge_statistics` (C: `rm_steam_call_batch_stats`,
`rm_steam_stats_merge`; Go: `steamcgo.BulkStats` and `steamcgo.StatsMerge`; Java: `Steam.bulkStats` and `BulkStatistics.merge`; Python: the keywords `summary`, `limits`, `histogram`, `groups`, `values`
and `first_row` of `call_array` and `call_batch`) record the bulk statistics of one result column
in the same pass. The statistics describe the results of the formula, not the uncertainty of the
inputs; a failed row is counted and left out; a percentile from a histogram is a range between two
bin edges. See [docs/guide/bulk-data.md](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/bulk-data.md).

- `call_batch_stats`: **Sources:** Welford, B. P. (1962), Technometrics 4(3), 419-420, doi:10.1080/00401706.1962.10490022 (locator: missing; read: none); Chan, T. F., Golub, G. H. and LeVeque, R. J. (1983), The American Statistician 37(3), 242-247, doi:10.1080/00031305.1983.10483115 (locator: missing; read: none) The source is not yet read.
- `merge_statistics`: **Sources:** Chan, T. F., Golub, G. H. and LeVeque, R. J. (1983), The American Statistician 37(3), 242-247, doi:10.1080/00031305.1983.10483115 (locator: missing; read: none) The source is not yet read.

## Bulk functions in R, MATLAB, Fortran, Go and JavaScript

The 45 functions of the bulk table are available as one call for a whole column in R (`steam_bulk`),
MATLAB (`ricemath_steam_bulk`), Fortran (`steam_bulk`), Go (`steamcgo.Bulk`) JavaScript (`bulk` of
the wasm module), Java (`Steam.bulk`) and C# (`Steam.Bulk`), as in Rust, C and Python. Each row uses the plain function of the same name, so the
sources below are the sources of the row. Ada has the optional `Ricemath_Steam.C_API` bindings `Function_Count`, `Function_Id`,
`Function_Shape`, `Call_Batch`, `Call_Batch_Stats`, `Summary_Merge` and `Stats_Merge`.
The same package provides `Steam_State` with phase, region and transport properties;
see [the Ada README](../../ada/README.md) for linking and replay instructions.
Perl exposes `call_batch`, `call_batch_stats`, `summary_merge` and `stats_merge`. Excel does not have the bulk call yet, and lists `call_batch_stats` and `merge_statistics` as missing. COBOL exposes the bulk call and merges directly with `CALL STATIC` (see above).

## Sources of the other functions of the bulk table

These functions have no section above. Each row of a bulk call uses the plain
function of the same name.

- `saturation_pressure_slope`: **Sources:** IAPWS-IF97 (locator: missing; read: none) The source is not yet read.
- `saturation_temperature_slope`: **Sources:** IAPWS-IF97 (locator: missing; read: none) The source is not yet read.
- `vaporization_enthalpy`: **Sources:** IAPWS-IF97 (locator: missing; read: none) The source is not yet read.
- `ionization_pkw`: **Sources:** IAPWS R11-24, Revised Release on the Ionization Constant of H2O; Eqs. (2) to (4), Table 1 and Table 2 read directly in docs/sources/iapws-r11-24-ionization-constant-release.pdf (locator: Section 3, Eqs. (2) to (4) and Table 1 (p. 3); Table 2 (p. 4) for checks; read: direct)
- `ionization_pkw_pt`: **Sources:** IAPWS R11-24, Revised Release on the Ionization Constant of H2O; Eqs. (2) to (4), Table 1 and Table 2 read directly in docs/sources/iapws-r11-24-ionization-constant-release.pdf (locator: Section 3, Eqs. (2) to (4) and Table 1 (p. 3); Table 2 (p. 4) for checks; read: direct)
- `ionization_pkw_saturated_liquid`: **Sources:** IAPWS R11-24, Revised Release on the Ionization Constant of H2O; Eqs. (2) to (4), Table 1 and Table 2 read directly in docs/sources/iapws-r11-24-ionization-constant-release.pdf (locator: Section 3, Eqs. (2) to (4) and Table 1 (p. 3); Table 2 (p. 4) for checks; read: direct)
- `neutral_ph`: **Sources:** IAPWS R11-24, Revised Release on the Ionization Constant of H2O; Eqs. (2) to (4), Table 1 and Table 2 read directly in docs/sources/iapws-r11-24-ionization-constant-release.pdf (locator: Section 3, Eqs. (2) to (4) and Table 1 (p. 3); Table 2 (p. 4) for checks; read: direct)
- `region5_thermal_coefficients`: **Sources:** IAPWS R7-97(2012), equations recalled in region modules and oracle. (locator: missing; read: none) The source is not yet read.
- `thermal_coefficients_pt`: **Sources:** IAPWS R7-97(2012), equations recalled in region modules and oracle. (locator: missing; read: none) The source is not yet read.
- `quality_ph`: **Sources:** IAPWS R7-97(2012), equations recalled in region modules and oracle. (locator: missing; read: none) The source is not yet read.
- `quality_ps`: **Sources:** IAPWS R7-97(2012), equations recalled in region modules and oracle. (locator: missing; read: none) The source is not yet read.
- `wet_properties_px`: **Sources:** IAPWS R7-97(2012), equations recalled in region modules and oracle. (locator: missing; read: none) The source is not yet read.
- `region3_pt`: **Sources:** IAPWS R7-97(2012), equations recalled in region3 and the independent oracle. (locator: missing; read: none) The source is not yet read.
- `region5_ph`: **Sources:** IAPWS R7-97(2012), equations recalled in region5 and the independent oracle. (locator: missing; read: none) The source is not yet read.
- `region5_ps`: **Sources:** IAPWS R7-97(2012), equations recalled in region5 and the independent oracle. (locator: missing; read: none) The source is not yet read.
- `saturated_liquid_region3`: **Sources:** IAPWS R7-97(2012), equations recalled in region3 and the independent oracle. (locator: missing; read: none) The source is not yet read.
- `saturated_vapor_region3`: **Sources:** IAPWS R7-97(2012), equations recalled in region3 and the independent oracle. (locator: missing; read: none) The source is not yet read.
- `state_ph`: **Sources:** IAPWS R7-97(2012), equations recalled in the region modules and independent oracle. (locator: missing; read: none) The source is not yet read.
- `state_ps`: **Sources:** IAPWS R7-97(2012), equations recalled in the region modules and independent oracle. (locator: missing; read: none) The source is not yet read.
- `state_px`: **Sources:** none is listed yet. The source is not yet read.
- `state_tx`: **Sources:** none is listed yet. The source is not yet read.
- `state_ts`: **Sources:** none is listed yet. The source is not yet read.
- `state_tv`: **Sources:** none is listed yet. The source is not yet read.
- `state_trho`: **Sources:** none is listed yet. The source is not yet read.
- `state_pv`: **Sources:** none is listed yet. The source is not yet read.
- `state_hs`: **Sources:** none is listed yet. The source is not yet read.

<<<<<<< HEAD
## Additional Perl C API functions

Perl (`Math::RiceMath::Steam`) exposes the double precision functions
`function_count`, `function_id`, `function_shape`, `call_batch`, `call_batch_stats`, `summary_merge`, `stats_merge`, `ionization_pkw`, `ionization_pkw_pt`, `ionization_pkw_saturated_liquid`, `neutral_ph`, `pressures_ts`, `property_text`, `state_hs`, `state_pv`, `state_px`, `state_trho`, `state_ts`, `state_tv`, `state_tx`, `steam_state`, `thermal_conductivity`.
The measured and independent propagated conductivity forms use
`thermal_conductivity({value, std_dev}, {value, std_dev})`.
See [the Perl guide](../perl.md) for signatures, result fields, statistics options
and runnable examples. State pairs use the C solvers; batch and statistics calls
use the native table and merge routines.
=======
The Excel XLL also exposes `STEAM.PROPERTY` (integer property codes),
`STEAM.PROPERTY_TEXT` (text names), `STEAM.FUNCTION_COUNT`, `STEAM.FUNCTION_ID`,
`STEAM.FUNCTION_SHAPE` (a two-cell row of input and output counts), and `STEAM.VERSION`.
See the [XLL guide](../excel-xll.md) for argument order, units and C bulk API exclusions.
>>>>>>> 9ed003b9a7df54f07c21189b52c7b2c42845f6f0
