# ricemathsteam

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

`ricemathsteam` calculates the properties of water and steam in R.
It is for engineers and scientists.
It uses the IAPWS-IF97 standard and the IAPWS releases for viscosity, thermal conductivity and surface tension.
You do not need to know Rust to use it.

## Install

You need R, a C compiler and Rust (`cargo`). The package uses the C library of the project, so first build that library, then install the package. Run these commands from a terminal, in an empty folder:

```sh
git clone https://github.com/ricemath/ricemath-steam.git
cd ricemath-steam
cargo build --release -p ricemath-steam-capi
export RICEMATH_STEAM_LIB_DIR="$PWD/target/release"
R CMD INSTALL r
```

- The package needs the `testthat` package only to run its tests.
- It has no other R package to install.
- The library is linked into the package when you install it. You can then delete the folder `ricemath-steam`.

Load it like this:

```r
library(ricemathsteam)
```

## Quick start

This program asks for the state of liquid water at 3 MPa and 300 K. It also finds a boiling temperature.

```r
library(ricemathsteam)

water <- state_pt(3.0, 300.0) # pressure in MPa, temperature in K
cat(sprintf("density: %.3f kg/m^3\n", water[["rho"]]))
cat(sprintf("enthalpy: %.3f kJ/kg\n", water[["h"]]))
cat(sprintf("region: %d\n", region_of(3.0, 300.0)))
cat(sprintf("boiling temperature at 1 MPa: %.3f K\n", saturation_temperature(1.0)))
```

It prints this:

```text
density: 997.853 kg/m^3
enthalpy: 115.331 kJ/kg
region: 1
boiling temperature at 1 MPa: 453.036 K
```

## How to read an error

When the library rejects an input, the function stops with an R error of class `ricemathsteam_error`. The R session goes on. You can catch the error with `tryCatch`. The error has the fields `kind` (`InvalidInput`, `OutOfRange` or `NoValue`), `field` (the name of the input, or `NA`), `status` and `message`.

```r
library(ricemathsteam)

result <- tryCatch(
  state_pt(200.0, 300.0),
  ricemathsteam_error = function(e) conditionMessage(e)
)
print(result)
```

An input that is not one number, for example a text or a list of numbers, also stops with an error.

## Functions

Each function also has an `_f32` form, for example `state_pt_f32`. It takes and gives single precision numbers. Its inputs, limits and errors are the same.
The units are: pressure in MPa, temperature in K, density in kg/m³, enthalpy and internal energy in kJ/kg, entropy in kJ/(kg K).
A function that gives a state returns a named numeric vector with the names `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv` and `w`.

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

### surface_tension

**In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.

**Inputs:**
- `t`: temperature in K, from 273.15 to 647.096

**Result:** The surface tension in N/m. It is zero at 647.096 K.

**It fails when:** `t` is NaN, infinite or not more than 0, or `t` is outside its range.

**Method:** Evaluates the IAPWS surface tension equation.

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: b23_pressure_batch, b23_temperature_batch, saturation_pressure_batch, saturation_temperature_batch, batch_kernel


## Bulk call for a column

`steam_bulk` also takes optional named parameters that ask for the statistics of the results: `summary = TRUE`, `limits = c(...)`, `histogram = c(low, high, bins)`, `groups = <group number for each row>`, `values = FALSE` (keep no result column), `column` and `first_row`. The library calculates them inside the same one call; nothing is calculated in R. They come back as the attribute `"statistics"` of the data frame, with the fields `summary` (`count`, `failed`, `mean`, `variance`, `std_dev`, `min_row`, `min`, `max_row`, `max`; `NA` when not defined), `limits`, `histogram` and `groups`. `steam_stats_merge(a, b)` joins the statistics of two parts of equal shape. A call with none of these parameters works as before.

```r
out <- steam_bulk("saturation_pressure", t, summary = TRUE, limits = 1)
attr(out, "statistics")$summary$mean
```

`steam_bulk("saturation_pressure", t)` runs a function on a whole column with one call into the C
library. It returns a data frame with the result columns and a `status` column; a failed row has `NA`
in the results and its code in `status`. A vector of length 1 is used for every row. See
[docs/guide/bulk-data.md](../docs/guide/bulk-data.md).

## Measured inputs

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md) says when to use this, what `std_dev` means and how a warning looks.

Plain calls do not change. A call with plain numbers has the same type and the same result bits as before.

You can also pass a measured value in place of a number, under the same function name. The package uses the S3 functions `nominal_value`, `std_dev` and `covariance` of the object that you pass. The call then gives a result that has a nominal value and a standard deviation for each output.

```r
plain <- state_pt(3.0, 300.0)
# `t` and `p` are measured objects of your own uncertainty package.
measured <- state_pt(p, t)
```

The variance of an output is the sum of `g[i] * g[j] * u[i] * u[j] * r[i][j]` over all pairs of inputs. Here `g` is the gradient, `u` the standard deviation and `r` the correlation. A measured value used in two calls gives correlated results, so the difference of the results has the standard deviation of the combined derivative. A temperature difference has the unit of a difference.

When a nominal value is inside its range but its interval of two standard deviations is not, the call gives the full result and a warning of class `near_limit`. The same holds near a corner or a jump of the formulas. When a nominal value is outside its range, the call stops with the same `ricemathsteam_error` as a plain call.

## Release notes

- **0.1.1** (2026-12-17): the first release of `ricemathsteam`. It wraps the C library of the project.

The [full change log](https://github.com/ricemath/ricemath-steam/blob/main/CHANGELOG.md) has the rest.

## Source

The source is in the folder [r](https://github.com/ricemath/ricemath-steam/tree/main/r).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-steam/issues).

## Added functions

### thermal_conductivity_rho_t

**In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).

**Call:** `thermal_conductivity_rho_t(rho, t)`. The single precision form is `thermal_conductivity_rho_t_f32`.

**Inputs:** rho: kg/m^3, density, 0 or more; t: K, temperature, 623.15 to 863.15.

**Result:** the thermal conductivity in W/(m K).

**Errors:** an R error of class `ricemathsteam_error` that names the argument.

**Example:** `thermal_conductivity_rho_t(500.0, 700.0)` gives `0.390463789` (the field `rho` for a state).

### region2_metastable

Gives the state of metastable steam (steam that is cooler than its saturation temperature).

**Call:** `region2_metastable(p, t)`. The single precision form is `region2_metastable_f32`.

**Inputs:** p: MPa, pressure; t: K, temperature, inside the metastable region.

**Result:** a state with p, t, rho, v, u, h, s, cp, cv and w.

**Errors:** an R error of class `ricemathsteam_error` that names the argument.

**Example:** `region2_metastable(1.0, 450.0)[['rho']]` gives `5.194358883` (the field `rho` for a state).

### dielectric_constant

**In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.

**Call:** `dielectric_constant(t, rho)`. The single precision form is `dielectric_constant_f32`.

**Inputs:** t: K, temperature, 238 to 873; rho: kg/m^3, density, 0 to 1300.

**Result:** the dielectric constant (no unit).

**Errors:** an R error of class `ricemathsteam_error` that names the argument.

**Example:** `dielectric_constant(300.0, 997.0)` gives `77.784061626` (the field `rho` for a state).

### refractive_index

**In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.

**Call:** `refractive_index(t, rho, wavelength)`. The single precision form is `refractive_index_f32`.

**Inputs:** t: K, 261.15 to 773.15; rho: kg/m^3, 0 to 1060; wavelength: um, 0.2 to 1.1.

**Result:** the refractive index (no unit).

**Errors:** an R error of class `ricemathsteam_error` that names the argument.

**Example:** `refractive_index(293.15, 998.0, 0.589)` gives `1.333290917` (the field `rho` for a state).

## Additional scalar calls

These calls use double precision. State results have the ten names listed above; rejected
inputs raise `ricemathsteam_error`.

| Function | Inputs and result |
| --- | --- |
| `ionization_pkw(t, rho)` | Temperature (K) and density (kg/m³); returns pKw. |
| `ionization_pkw_pt(p, t)` | Pressure (MPa) and temperature (K); returns pKw. |
| `ionization_pkw_saturated_liquid(t)` | Saturation temperature (K); returns liquid pKw. |
| `neutral_ph(p, t)` | Pressure (MPa) and temperature (K); returns half of pKw. |
| `state_hs(h, s)` | Enthalpy (kJ/kg) and entropy (kJ/(kg K)); returns a state. |
| `state_pv(p, v)` | Pressure (MPa) and specific volume (m³/kg); returns a state. |
| `state_px(p, x)` | Pressure (MPa) and quality (0 to 1); returns a wet state. |
| `state_trho(t, rho)` | Temperature (K) and density (kg/m³); returns a state. |
| `state_ts(t, s)` | Temperature (K) and entropy (kJ/(kg K)); returns an unambiguous state. |
| `state_tv(t, v)` | Temperature (K) and specific volume (m³/kg); returns a state. |
| `state_tx(t, x)` | Temperature (K) and quality (0 to 1); returns a wet state. |
| `pressures_ts(t, s)` | Temperature (K) and entropy (kJ/(kg K)); returns two pressures (MPa), with `NaN` in the second slot for one root. |
| `property(output, input1, value1, input2, value2)` | Selects a scalar property using integer codes below. |
| `property_text(output, input1, value1, input2, value2)` | Selects a scalar property using text names, for example `property_text("H", "P", 3, "T", 300)`. |
| `thermal_conductivity(p, t)` | Pressure (MPa) and temperature (K); returns conductivity (W/(m K)), including the critical enhancement. |
| `function_count()` | Number of functions in the C bulk registry; ids start at zero. |
| `summary_merge(a, b)` | Merges summaries from two `ricemathsteam_statistics` objects or earlier `summary_merge` results; returns a summary list. Retains its private accumulator as an attribute. |

Property codes are: 0 temperature, 1 pressure, 2 enthalpy, 3 entropy, 4 specific volume,
5 density, 6 internal energy, 7 cp, 8 cv, 9 speed of sound, 10 quality, 11 viscosity,
12 thermal conductivity, 13 surface tension and 14 Prandtl number. Text names accept the
full names and letters `T`, `P`, `H`, `S`, `D`, `U`, `C`, `O`, `A`, `Q`, `V`, `L`, `I`.
Units follow the scalar functions above. An ambiguous `state_ts` raises an error; use
`pressures_ts` to obtain both roots.

For conductivity with uncertainty (`thermal_conductivity_u` and
`thermal_conductivity_propagate` in C), call `thermal_conductivity(p, t)` with measured scalar
inputs, as for the existing R functions. It preserves shared sources and correlations.
`summary_merge` accepts different limit or histogram requests because it merges only the
summaries. Keep the returned attribute when merging again; for row indices across chunks,
set `first_row` on each `steam_bulk` call.

### thermal_conductivity

**In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.

**Call:** `thermal_conductivity(p, t)`.

**Inputs:** Pressure `p` in MPa and temperature `t` in K. Pressure must be more than
0 and at most 100 through 1073.15 K, or at most 50 above that temperature.
Temperature must be from 273.15 to 1173.15 K.

**Result:** Thermal conductivity in W/(m K), including the extra effect near the
critical point. Measured scalar inputs give a measured result and preserve shared
sources and correlations.

**It fails when:** an input is NaN, infinite or outside its range, or the result is
not finite. The error has class `ricemathsteam_error`.

**Method:** Calls the C library for the IAPWS conductivity equation with the
critical enhancement and the IF97 state.

## Technical notes

The source of the functions above is in the Source section.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
