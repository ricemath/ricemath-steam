# STEAM, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that point. Engineers use it for boilers, turbines, pipes and heating plants. Scientists use it for models and checks. For example, you ask what water is like at 3 MPa and 300 K. The library says the water is liquid and gives its density and its energy. The library uses the standard equations of IAPWS (the International Association for the Properties of Water and Steam).

This page is for the Excel functions `STEAM.<NAME>`. You type them in a cell like any Excel formula. It lists every function with its formula, inputs, result, errors and an example.

## Install

There are two ways to add the functions to Excel. Neither is in a store or a package registry. You build both from a checkout of the repository.

- **Office add-in (Office.js):** works in Excel on the web, on Mac and on Windows, where the host supports custom functions with a shared runtime. It runs the library as WebAssembly. Choose it for Excel on the web or on Mac, or when you want one add-in for all systems. The steps are below.
- **XLL add-in:** a native add-in for 64-bit Excel for Windows only. It needs no web server. Choose it for Windows desktop Excel when you prefer a local file. The XLL is not signed. For its build and install steps, read the [XLL page](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel-xll.md).

Both add-ins give the same function names, the same arguments and the same results. Do not load both at the same time.

The supported build system is Linux with Node 22, Cargo and the Rust target `wasm32-unknown-unknown`. The import line is the namespace `STEAM`: type `=STEAM.SATURATION_PRESSURE(300)` in a cell.

### Build and sideload the Office add-in


These are **owner steps**, not sideload operations run by the gate. Run commands from the repository
root. Node 22 with TypeScript stripping, Rust with the wasm target, and the host tools below are needed.
The build compiles TypeScript and copies local assets; it does not start a server or install the add-in.

```sh
rustup target add wasm32-unknown-unknown
cargo build --offline --locked --release -j 2 --target wasm32-unknown-unknown -p ricemath-steam-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_steam_wasm.wasm target/wasm/steam.wasm
node excel/tools/addin.mjs functions-json --check
node excel/tools/addin.mjs check-manifest
node excel/tools/addin.mjs build target/excel/dist
```

The wasm copy must exist before the add-in build; otherwise that build prints a wasm skip message.
Serve `target/excel/dist` as the HTTPS document root on `localhost:3000` with a locally trusted
certificate. The `https://localhost:3000` URLs in the manifest are sideload placeholders;
retain the directory structure so `/excel/src/functions.html`, `/excel/src/register.js`,
`/excel/generated/functions.json` and `/excel/src/steam.wasm` resolve. Office.js loads from its
hosted Microsoft URL, so the Excel host needs access to that resource.

In a compatible Excel host with CustomFunctionsRuntime and SharedRuntime support, use
Insert > Add-ins > Upload My Add-in and select `target/excel/dist/excel/manifest.xml`.
Enter `=STEAM.SATURATION_PRESSURE(300)` in a cell. The owner checks registration, spill rows
and error hover messages in Excel. Host menus and sideload availability depend on the Excel host.

The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` is an owner check,
with that tool supplied by the owner. It is not run by the offline gate. Local manifest checks do not
replace validation in the host. Nothing here publishes or uploads a package.


## Quick start

A complete program that gets a result: type this formula in a cell.

```excel
=STEAM.SATURATION_PRESSURE(300)
```

Cell values:

```text
0.00353658941301
```

A complete program that shows an error: a pressure of `-1` is not valid, so the cell shows an error. Hover over the cell to see the message.

```excel
=STEAM.B23_PRESSURE(-1)
```

Cell values:

```text
#NUM!: t: must be finite and greater than 0
```

## Functions

Every function uses the namespace `STEAM`. Click a name to go to its section.

[`B23_PRESSURE`](#b23_pressure) | [`B23_TEMPERATURE`](#b23_temperature) | [`THERMAL_CONDUCTIVITY_BACKGROUND`](#thermal_conductivity_background) | [`REGION1`](#region1) | [`REGION2`](#region2) | [`SATURATION_PRESSURE`](#saturation_pressure) | [`SATURATION_PRESSURE_SLOPE`](#saturation_pressure_slope) | [`SATURATION_TEMPERATURE_SLOPE`](#saturation_temperature_slope) | [`VAPORIZATION_ENTHALPY`](#vaporization_enthalpy) | [`SATURATION_TEMPERATURE`](#saturation_temperature) | [`REGION3`](#region3) | [`REGION3_PT`](#region3_pt) | [`SATURATED_LIQUID_REGION3`](#saturated_liquid_region3) | [`SATURATED_VAPOR_REGION3`](#saturated_vapor_region3) | [`REGION5`](#region5) | [`REGION5_THERMAL_COEFFICIENTS`](#region5_thermal_coefficients) | [`REGION5_PH`](#region5_ph) | [`REGION5_PS`](#region5_ps) | [`REGION_OF`](#region_of) | [`STATE_PT`](#state_pt) | [`SATURATED_LIQUID`](#saturated_liquid) | [`SATURATED_VAPOR`](#saturated_vapor) | [`STATE_PH`](#state_ph) | [`STATE_PS`](#state_ps) | [`THERMAL_COEFFICIENTS_PT`](#thermal_coefficients_pt) | [`QUALITY_PH`](#quality_ph) | [`QUALITY_PS`](#quality_ps) | [`WET_PROPERTIES_PX`](#wet_properties_px) | [`SURFACE_TENSION`](#surface_tension) | [`VISCOSITY`](#viscosity) | [`STATE_PX`](#state_px) | [`STATE_TX`](#state_tx) | [`STATE_TS`](#state_ts) | [`STATE_TV`](#state_tv) | [`STATE_TRHO`](#state_trho) | [`STATE_PV`](#state_pv) | [`STATE_HS`](#state_hs) | [`PRESSURES_TS`](#pressures_ts) | [`IONIZATION_PKW`](#ionization_pkw) | [`IONIZATION_PKW_PT`](#ionization_pkw_pt) | [`IONIZATION_PKW_SATURATED_LIQUID`](#ionization_pkw_saturated_liquid) | [`NEUTRAL_PH`](#neutral_ph) | [`PROPERTY`](#property)


All functions use namespace `STEAM`, for example `=STEAM.SATURATION_PRESSURE(300)`.
Only double precision (`f64`) is exposed. Inputs and outputs use IF97 units (MPa and kJ),
not Pa and J. Every numeric input must be finite. Arguments appear in signature order.
The Rust function column names crate-root functions of `ricemath_steam`.

State functions spill one row in this order: `p, t, rho, v, u, h, s, cp, cv, w`.
Units are MPa, K, kg/m³, m³/kg, kJ/kg, kJ/kg, kJ/(kg K), kJ/(kg K), kJ/(kg K), m/s.
Thermal coefficient functions spill `[alpha, kappa, mu]`, in 1/K, 1/MPa, K/MPa.
`WET_PROPERTIES_PX` spills `[v, u, h, s]`, in m³/kg, kJ/kg, kJ/kg, kJ/(kg K).
Other functions return a scalar: B23 and saturation pressure in MPa, temperature in K,
pressure slope in MPa/K, temperature slope in K/MPa, vaporization enthalpy in kJ/kg,
conductivity in W/(m K), surface tension in N/m and viscosity in Pa s.
Quality is dimensionless; region numbers are 1, 2, 3 or 5.

| Excel name | Arguments, units and ranges | Rust function |
| --- | --- | --- |
| `STEAM.B23_PRESSURE` | `t`: Temperature in K, 623.15 <= t <= 863.15. | `b23_pressure` |
| `STEAM.B23_TEMPERATURE` | `p`: Pressure in MPa, 16.5291643 <= p <= 100. | `b23_temperature` |
| `STEAM.THERMAL_CONDUCTIVITY_BACKGROUND` | `rho`: Finite density in kg/m^3, rho >= 0; `t`: Temperature in K, 273.15 <= t <= 1173.15. | `thermal_conductivity_background` |
| `STEAM.REGION1` | `p`: Pressure in MPa, 0 < p <= 100; `t`: Temperature in K, 273.15 <= t <= 623.15. | `region1` |
| `STEAM.REGION2` | `p`: Pressure in MPa, 0 < p <= 100; `t`: Temperature in K, 273.15 <= t <= 1073.15. | `region2` |
| `STEAM.SATURATION_PRESSURE` | `t`: Temperature in K, 273.15 <= t <= 647.096. | `saturation_pressure` |
| `STEAM.SATURATION_PRESSURE_SLOPE` | `t`: Temperature in K, 273.15 <= t <= 647.096. | `saturation_pressure_slope` |
| `STEAM.SATURATION_TEMPERATURE_SLOPE` | `p`: Pressure in MPa, 0.000611212 <= p <= 22.064. | `saturation_temperature_slope` |
| `STEAM.VAPORIZATION_ENTHALPY` | `t`: Temperature in K, 273.15 <= t <= 623.15. | `vaporization_enthalpy` |
| `STEAM.SATURATION_TEMPERATURE` | `p`: Pressure in MPa, 0.000611212 <= p <= 22.064. | `saturation_temperature` |
| `STEAM.REGION3` | `rho`: Finite density in kg/m^3, rho > 0; `t`: Temperature in K, 623.15 <= t <= 863.15. | `region3` |
| `STEAM.REGION3_PT` | `p`: Pressure in MPa, 0 < p <= 100 and p >= B23(t); `t`: Temperature in K, 647.096 <= t <= 863.15. | `region3_pt` |
| `STEAM.SATURATED_LIQUID_REGION3` | `t`: Temperature in K, 623.15 <= t <= 647.0. | `saturated_liquid_region3` |
| `STEAM.SATURATED_VAPOR_REGION3` | `t`: Temperature in K, 623.15 <= t <= 647.0. | `saturated_vapor_region3` |
| `STEAM.REGION5` | `p`: Pressure in MPa, 0 < p <= 50; `t`: Temperature in K, 1073.15 <= t <= 2273.15. | `region5` |
| `STEAM.REGION5_THERMAL_COEFFICIENTS` | `p`: Pressure in MPa, 0 < p <= 50; `t`: Temperature in K, 1073.15 <= t <= 2273.15. | `region5_thermal_coefficients` |
| `STEAM.REGION5_PH` | `p`: Pressure in MPa, 0 < p <= 50; `h`: Finite enthalpy in kJ/kg, between region5(p, 1073.15) and region5(p, 2273.15). | `region5_ph` |
| `STEAM.REGION5_PS` | `p`: Pressure in MPa, 0 < p <= 50; `s`: Finite entropy in kJ/(kg K), between region5(p, 1073.15) and region5(p, 2273.15). | `region5_ps` |
| `STEAM.REGION_OF` | `p`: Pressure in MPa, 0 < p <= 100; p <= 50 when t > 1073.15; `t`: Temperature in K, 273.15 <= t <= 2273.15. | `region_of` |
| `STEAM.STATE_PT` | `p`: Pressure in MPa, 0 < p <= 100; p <= 50 when t > 1073.15; `t`: Temperature in K, 273.15 <= t <= 2273.15. | `state_pt` |
| `STEAM.SATURATED_LIQUID` | `t`: Temperature in K, 273.15 <= t <= 623.15. | `saturated_liquid` |
| `STEAM.SATURATED_VAPOR` | `t`: Temperature in K, 273.15 <= t <= 623.15. | `saturated_vapor` |
| `STEAM.STATE_PH` | `p`: Pressure in MPa, 0 < p <= 100; `h`: Finite enthalpy in kJ/kg, within regions 1 or 2 at 273.15 <= t <= 1073.15 K. | `state_ph` |
| `STEAM.STATE_PS` | `p`: Pressure in MPa, 0 < p <= 100; `s`: Finite entropy in kJ/(kg K), within regions 1 or 2 at 273.15 <= t <= 1073.15 K. | `state_ps` |
| `STEAM.STATE_PX` | `p`: Pressure in MPa, saturation at 273.15 K through 623.15 K; `x`: Dimensionless vapor mass fraction, 0 <= x <= 1 | `state_px` |
| `STEAM.STATE_TX` | `t`: Temperature in K, 273.15 <= t <= 623.15; `x`: Dimensionless vapor mass fraction, 0 <= x <= 1 | `state_tx` |
| `STEAM.STATE_TS` | `t`: Temperature in K, 273.15 <= t <= 1073.15; `s`: Finite entropy in kJ/(kg K) | `state_ts` |
| `STEAM.STATE_TV` | `t`: Temperature in K, 273.15 <= t <= 1073.15; `v`: Finite specific volume in m^3/kg, v > 0 | `state_tv` |
| `STEAM.STATE_TRHO` | `t`: Temperature in K, 273.15 <= t <= 1073.15; `rho`: Finite density in kg/m^3, rho > 0 | `state_trho` |
| `STEAM.STATE_PV` | `p`: Pressure in MPa, 0 < p <= 100; `v`: Finite specific volume in m^3/kg, v > 0 | `state_pv` |
| `STEAM.STATE_HS` | `h`: Finite enthalpy in kJ/kg; `s`: Finite entropy in kJ/(kg K) | `state_hs` |
| `STEAM.PRESSURES_TS` | `t`: Temperature in K, 273.15 <= t <= 1073.15; `s`: Finite entropy in kJ/(kg K) | `pressures_ts` |
| `STEAM.IONIZATION_PKW` | `t`: Temperature in K; `rho`: Density in kg/m^3 | `ionization_pkw` |
| `STEAM.IONIZATION_PKW_PT` | `p`: Pressure in MPa; `t`: Temperature in K | `ionization_pkw_pt` |
| `STEAM.IONIZATION_PKW_SATURATED_LIQUID` | `t`: Temperature in K | `ionization_pkw_saturated_liquid` |
| `STEAM.NEUTRAL_PH` | `p`: Pressure in MPa; `t`: Temperature in K | `neutral_ph` |
| `STEAM.PROPERTY` | `output`: Name of the property to return, such as D, H, S or density; `input1`: Name of the first input property, such as P or T; `value1`: Value of the first input, in the unit of its property; `input2`: Name of the second input property, such as P or T; `value2`: Value of the second input, in the unit of its property | `property` |
| `STEAM.THERMAL_COEFFICIENTS_PT` | `p`: Pressure in MPa, 0 < p <= 100; `t`: Temperature in K, 273.15 <= t <= 1073.15; regions 1 and 2 only. | `thermal_coefficients_pt` |
| `STEAM.QUALITY_PH` | `p`: Pressure in MPa, saturation at 273.15 K through 623.15 K; `h`: Finite enthalpy in kJ/kg, between saturated liquid and vapor values. | `quality_ph` |
| `STEAM.QUALITY_PS` | `p`: Pressure in MPa, saturation at 273.15 K through 623.15 K; `s`: Finite entropy in kJ/(kg K), between saturated liquid and vapor values. | `quality_ps` |
| `STEAM.WET_PROPERTIES_PX` | `p`: Pressure in MPa, saturation at 273.15 K through 623.15 K; `x`: Dimensionless vapor mass fraction, 0 <= x <= 1. | `wet_properties_px` |
| `STEAM.SURFACE_TENSION` | `t`: Temperature in K, 273.15 <= t <= 647.096. | `surface_tension` |
| `STEAM.VISCOSITY` | `rho`: Finite density in kg/m^3, rho >= 0; `t`: Temperature in K, 273.15 <= t <= 1173.15. | `viscosity` |
| `STEAM.DIELECTRIC_CONSTANT` | `t`: Temperature in K; `rho`: Density in kg/m^3. | `dielectric_constant` |
| `STEAM.REFRACTIVE_INDEX` | `t`: Temperature in K; `rho`: Density in kg/m^3; `wavelength`: Wavelength in micrometres, 0.2 <= wavelength <= 1.1. | `refractive_index` |
| `STEAM.REGION2_METASTABLE` | `p`: Pressure in MPa, 0.000611657 <= p <= 10; `t`: Temperature in K. | `region2_metastable` |
| `STEAM.THERMAL_CONDUCTIVITY_RHO_T` | `rho`: Density in kg/m^3; `t`: Temperature in K, 623.15 <= t <= 863.15. | `thermal_conductivity_rho_t` |

The direct region functions do not check phase boundaries: region 1 does not check the saturation
side, region 2 checks neither saturation nor B23, and region 3 from density checks no phase boundary.
`STATE_PT` excludes region 3; use `REGION3` with density or `REGION3_PT` in its supercritical range.
`STATE_PH`, `STATE_PS` and `THERMAL_COEFFICIENTS_PT` cover regions 1 and 2 only; the region 5
inverse functions have separate names. Quality and wet properties use saturation through 623.15 K.
`VISCOSITY` uses the industrial form, with no critical enhancement. The background conductivity
also omits critical enhancement; the caller must choose a physically valid density and temperature.


### `B23_PRESSURE`

**In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.

- **Call:** `=STEAM.B23_PRESSURE(A1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | K | Temperature in K | 623.15 <= t <= 863.15 |

**Result:** One number, in MPa.

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.B23_PRESSURE(623.15)
```

Cell values:

```text
16.5291642526
```

**Method:** Evaluates the IF97 equation of the region 2 and region 3 boundary (B23).

### `B23_TEMPERATURE`

**In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.

- **Call:** `=STEAM.B23_TEMPERATURE(A1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 16.5291643 <= p <= 100 |

**Result:** One number, in K.

**Errors:**

- `p` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.B23_TEMPERATURE(20)
```

Cell values:

```text
649.784702501
```

**Method:** Evaluates the inverse of the IF97 B23 boundary equation.

### `THERMAL_CONDUCTIVITY_BACKGROUND`

**In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.

- **Call:** `=STEAM.THERMAL_CONDUCTIVITY_BACKGROUND(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | number (cell or typed value) | kg/m³ | Finite density in kg/m³ | rho >= 0 |
| `t` | number (cell or typed value) | K | Temperature in K | 273.15 <= t <= 1173.15 |

**Result:** One number, in W/(m K).

**Errors:**

- `rho` or `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `rho` or `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.THERMAL_CONDUCTIVITY_BACKGROUND(998, 300)
```

Cell values:

```text
0.611300069296
```

**Method:** Evaluates the IAPWS industrial thermal conductivity formula without the critical enhancement.

### `REGION1`

**In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.

- **Call:** `=STEAM.REGION1(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0 < p <= 100 |
| `t` | number (cell or typed value) | K | Temperature in K | 273.15 <= t <= 623.15 |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.REGION1(3, 300)
```

Cell values:

```text
3, 300, 997.852940098, 0.00100215167969, 112.324817982, 115.331273021, 0.392294792403, 4.17301218407, 4.12120160359, 1507.73920967
```

**Method:** Evaluates the IF97 region 1 equation and its derivatives.

### `REGION2`

**In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.

- **Call:** `=STEAM.REGION2(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0 < p <= 100 |
| `t` | number (cell or typed value) | K | Temperature in K | 273.15 <= t <= 1073.15 |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.REGION2(3, 500)
```

Cell values:

```text
3, 500, 15.4453355262, 0.064744465946, 2582.05619296, 2776.2895908, 6.13220365977, 4.14102713801, 2.6162324842, 493.929718951
```

**Method:** Evaluates the IF97 region 2 equation and its derivatives.

### `SATURATION_PRESSURE`

**In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.

- **Call:** `=STEAM.SATURATION_PRESSURE(A1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | K | Temperature in K | 273.15 <= t <= 647.096 |

**Result:** One number, in MPa.

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.SATURATION_PRESSURE(300)
```

Cell values:

```text
0.00353658941301
```

**Method:** Evaluates the IF97 saturation equation.

### `SATURATION_PRESSURE_SLOPE`

**In plain words:** Tells you how fast the boiling pressure rises with temperature, when you know the temperature.

- **Call:** `=STEAM.SATURATION_PRESSURE_SLOPE(A1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | K | Temperature in K | 273.15 <= t <= 647.096 |

**Result:** One number, in MPa/K.

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.SATURATION_PRESSURE_SLOPE(300)
```

Cell values:

```text
0.000207883881342
```

**Method:** Differentiates the IF97 saturation pressure equation.

### `SATURATION_TEMPERATURE_SLOPE`

**In plain words:** Tells you how fast the boiling temperature rises with pressure, when you know the pressure.

- **Call:** `=STEAM.SATURATION_TEMPERATURE_SLOPE(A1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0.000611212 <= p <= 22.064 |

**Result:** One number, in K/MPa.

**Errors:**

- `p` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.SATURATION_TEMPERATURE_SLOPE(1)
```

Cell values:

```text
43.4553897489
```

**Method:** Differentiates the IF97 saturation temperature equation.

### `VAPORIZATION_ENTHALPY`

**In plain words:** Tells you the heat that one kilogram of boiling water needs to become steam, when you know the temperature.

- **Call:** `=STEAM.VAPORIZATION_ENTHALPY(A1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | K | Temperature in K | 273.15 <= t <= 623.15 |

**Result:** One number, in kJ/kg.

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.VAPORIZATION_ENTHALPY(373.15)
```

Cell values:

```text
2256.47287422
```

**Method:** Takes the difference of the saturated vapor and saturated liquid enthalpies.

### `SATURATION_TEMPERATURE`

**In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.

- **Call:** `=STEAM.SATURATION_TEMPERATURE(A1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0.000611212 <= p <= 22.064 |

**Result:** One number, in K.

**Errors:**

- `p` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.SATURATION_TEMPERATURE(0.1)
```

Cell values:

```text
372.755918611
```

**Method:** Evaluates the IF97 inverse saturation equation.

### `REGION3`

**In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.

- **Call:** `=STEAM.REGION3(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | number (cell or typed value) | kg/m³ | Finite density in kg/m³ | rho > 0 |
| `t` | number (cell or typed value) | K | Temperature in K | 623.15 <= t <= 863.15 |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `rho` or `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `rho` or `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.REGION3(500, 650)
```

Cell values:

```text
25.5837018185, 650, 500, 0.002, 1812.2627862, 1863.43018983, 4.05427273334, 13.8935717442, 3.19131787189, 502.005553758
```

**Method:** Evaluates the IF97 region 3 equation and its derivatives.

### `REGION3_PT`

**In plain words:** Tells you the full state of dense water above the critical point, when you know its pressure and temperature.

- **Call:** `=STEAM.REGION3_PT(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0 < p <= 100 and p >= B23(t) |
| `t` | number (cell or typed value) | K | Temperature in K | 647.096 <= t <= 863.15 |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.REGION3_PT(25, 650)
```

Cell values:

```text
25, 650, 488.875052079, 0.0020455124387, 1825.22131155, 1876.35912252, 4.07597900031, 15.7310241409, 3.24406665006, 478.980254655
```

**Method:** Finds the density in region 3 that matches the pressure, then evaluates the IF97 region 3 equation.

### `SATURATED_LIQUID_REGION3`

**In plain words:** Tells you the state of boiling liquid water close to the critical point, when you know the temperature.

- **Call:** `=STEAM.SATURATED_LIQUID_REGION3(A1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | K | Temperature in K | 623.15 <= t <= 647.0 |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.SATURATED_LIQUID_REGION3(640)
```

Cell values:

```text
20.2659421673, 640, 481.612172212, 0.00207635948113, 1799.90465573, 1841.98403689, 4.03780122179, 26.4683971197, 3.48426237676, 409.348579991
```

**Method:** Solves the IF97 region 3 equation for the saturated liquid density.

### `SATURATED_VAPOR_REGION3`

**In plain words:** Tells you the state of dry steam close to the critical point, when you know the temperature.

- **Call:** `=STEAM.SATURATED_VAPOR_REGION3(A1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | K | Temperature in K | 623.15 <= t <= 647.0 |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.SATURATED_VAPOR_REGION3(640)
```

Cell values:

```text
20.2659421673, 640, 177.40124275, 0.00563693909072, 2280.17855348, 2394.41643509, 4.90097405214, 52.5208184758, 4.27173373955, 380.127891343
```

**Method:** Solves the IF97 region 3 equation for the saturated vapor density.

### `REGION5`

**In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.

- **Call:** `=STEAM.REGION5(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0 < p <= 50 |
| `t` | number (cell or typed value) | K | Temperature in K | 1073.15 <= t <= 2273.15 |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.REGION5(1, 1500)
```

Cell values:

```text
1, 1500, 1.44453918225, 0.692262288408, 4526.60060436, 5218.86289277, 9.33358850423, 2.61797308466, 2.1540645153, 917.234620796
```

**Method:** Evaluates the IF97 region 5 equation and its derivatives.

### `REGION5_THERMAL_COEFFICIENTS`

**In plain words:** Tells you how the very hot steam changes with temperature and pressure, when you know its pressure and temperature.

- **Call:** `=STEAM.REGION5_THERMAL_COEFFICIENTS(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0 < p <= 50 |
| `t` | number (cell or typed value) | K | Temperature in K | 1073.15 <= t <= 2273.15 |

**Result:** One row of 3 cells: `alpha` (1/K), `kappa` (1/MPa) and `mu` (K/MPa).

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.REGION5_THERMAL_COEFFICIENTS(1, 1500)
```

Cell values:

```text
0.000668410655509, 1.00003745695, 0.691736126507
```

**Method:** Evaluates the derivatives of the IF97 region 5 equation.

### `REGION5_PH`

**In plain words:** Tells you the full state of very hot steam, when you know its pressure and enthalpy.

- **Call:** `=STEAM.REGION5_PH(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0 < p <= 50 |
| `h` | number (cell or typed value) | kJ/kg | Finite enthalpy in kJ/kg | between region5(p, 1073.15) and region5(p, 2273.15) |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `h` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `h` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.REGION5_PH(1, 5500)
```

Cell values:

```text
1, 1606.23458386, 1.34878902399, 0.741405796022, 4758.59420398, 5500, 9.51465200453, 2.67397624769, 2.21053208509, 947.074138515
```

**Method:** Solves the IF97 region 5 equation for the temperature that matches the enthalpy.

### `REGION5_PS`

**In plain words:** Tells you the full state of very hot steam, when you know its pressure and entropy.

- **Call:** `=STEAM.REGION5_PS(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0 < p <= 50 |
| `s` | number (cell or typed value) | kJ/(kg K) | Finite entropy in kJ/(kg K) | between region5(p, 1073.15) and region5(p, 2273.15) |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `s` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `s` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.REGION5_PS(1, 9.8)
```

Cell values:

```text
1, 1784.18044183, 1.21406824283, 0.823676927476, 5159.73209942, 5983.4090269, 9.8, 2.7570605713, 2.29416176977, 995.063336907
```

**Method:** Solves the IF97 region 5 equation for the temperature that matches the entropy.

### `REGION_OF`

**In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.

- **Call:** `=STEAM.REGION_OF(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0 < p <= 100; p <= 50 when t > 1073.15 |
| `t` | number (cell or typed value) | K | Temperature in K | 273.15 <= t <= 2273.15 |

**Result:** One number: the region code 1, 2, 3 or 5. The unit is none.

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.REGION_OF(3, 300)
```

Cell values:

```text
1
```

**Method:** Compares the pressure and temperature with the IF97 region boundaries.

### `STATE_PT`

**In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.

- **Call:** `=STEAM.STATE_PT(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0 < p <= 100; p <= 50 when t > 1073.15 |
| `t` | number (cell or typed value) | K | Temperature in K | 273.15 <= t <= 2273.15 |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.STATE_PT(3, 300)
```

Cell values:

```text
3, 300, 997.852940098, 0.00100215167969, 112.324817982, 115.331273021, 0.392294792403, 4.17301218407, 4.12120160359, 1507.73920967
```

**Method:** Picks the IF97 region of the point, then evaluates that region equation.

### `SATURATED_LIQUID`

**In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.

- **Call:** `=STEAM.SATURATED_LIQUID(A1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | K | Temperature in K | 273.15 <= t <= 623.15 |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.SATURATED_LIQUID(373.15)
```

Cell values:

```text
0.101417977921, 373.15, 958.354277286, 0.00104345545661, 418.993329855, 419.099154998, 1.30701432784, 4.21664511892, 3.76770022014, 1545.09224919
```

**Method:** Evaluates the IF97 saturation equation, then the region 1 equation at that point.

### `SATURATED_VAPOR`

**In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.

- **Call:** `=STEAM.SATURATED_VAPOR(A1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | K | Temperature in K | 273.15 <= t <= 623.15 |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.SATURATED_VAPOR(373.15)
```

Cell values:

```text
0.101417977921, 373.15, 0.598135992526, 1.67186060109, 2506.01530769, 2675.57202922, 7.35407705096, 2.07749186848, 1.55369869603, 472.255949239
```

**Method:** Evaluates the IF97 saturation equation, then the region 2 equation at that point.

### `STATE_PH`

**In plain words:** Tells you the full state of liquid water or steam, when you know its pressure and enthalpy.

- **Call:** `=STEAM.STATE_PH(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0 < p <= 100 |
| `h` | number (cell or typed value) | kJ/kg | Finite enthalpy in kJ/kg | within regions 1 or 2 at 273.15 <= t <= 1073.15 K |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `h` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `h` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.STATE_PH(3, 500)
```

Cell values:

```text
3, 391.791991375, 945.589039946, 0.00105754186835, 496.827374395, 500, 1.51061382664, 4.23699702255, 3.67128238046, 1529.30483153
```

**Method:** Solves the IF97 region 1 or region 2 equation for the temperature that matches the enthalpy.

### `STATE_PS`

**In plain words:** Tells you the full state of liquid water or steam, when you know its pressure and entropy.

- **Call:** `=STEAM.STATE_PS(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0 < p <= 100 |
| `s` | number (cell or typed value) | kJ/(kg K) | Finite entropy in kJ/(kg K) | within regions 1 or 2 at 273.15 <= t <= 1073.15 K |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `s` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `s` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.STATE_PS(3, 1.5)
```

Cell values:

```text
3, 390.811579766, 946.369499807, 0.00105666972594, 492.676783346, 495.846792524, 1.5, 4.23538192858, 3.6760520579, 1530.68310581
```

**Method:** Solves the IF97 region 1 or region 2 equation for the temperature that matches the entropy.

### `STATE_PX`

**In plain words:** Tells you the full state of wet or saturated water, when you know its pressure and the share of steam by mass.

- **Call:** `=STEAM.STATE_PX(A1, A2)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | see meaning | Pressure in MPa, saturation at 273.15 K through 623.15 K | see meaning |
| `x` | number (cell or typed value) | see meaning | Dimensionless vapor mass fraction, 0 <= x <= 1 | see meaning |

**Result:** One row of 10 cells: `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` and `h` (kJ/kg), `s`, `cp` and `cv` (kJ/(kg K)), `w` (m/s). A wet state has no `cp`, `cv` or `w`: those three cells show #NUM!.

**Errors:**

- An input is NaN or infinite: `#NUM!`. Give a finite number.
- An input is outside its limits, or no state fits the pair: `#VALUE!`. Give numbers that fit one state of water.

**Example:**

```excel
=STEAM.STATE_PX(3, 0.5)
```

Cell values:

```text
3, 507.008445006, 29.4634211185, 0.0339403898814, 1803.9968848, 1905.81805445, 4.4157041748, NaN, NaN, NaN
```

**Method:** The Rust function of the same name, built for WebAssembly and called from the add-in. The state pairs search for the state with the IF97 `(p, t)` equations; see `docs/expansion/states-from-other-pairs-rs.md`.

### `STATE_TX`

**In plain words:** Tells you the full state of wet or saturated water, when you know its temperature and the share of steam by mass.

- **Call:** `=STEAM.STATE_TX(A1, A2)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | see meaning | Temperature in K, 273.15 <= t <= 623.15 | see meaning |
| `x` | number (cell or typed value) | see meaning | Dimensionless vapor mass fraction, 0 <= x <= 1 | see meaning |

**Result:** One row of 10 cells: `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` and `h` (kJ/kg), `s`, `cp` and `cv` (kJ/(kg K)), `w` (m/s). A wet state has no `cp`, `cv` or `w`: those three cells show #NUM!.

**Errors:**

- An input is NaN or infinite: `#NUM!`. Give a finite number.
- An input is outside its limits, or no state fits the pair: `#VALUE!`. Give numbers that fit one state of water.

**Example:**

```excel
=STEAM.STATE_TX(400, 0.5)
```

Cell values:

```text
0.245753186304, 400, 2.73450535334, 0.365696852186, 1534.45787107, 1624.32903772, 4.32967334941, NaN, NaN, NaN
```

**Method:** The Rust function of the same name, built for WebAssembly and called from the add-in. The state pairs search for the state with the IF97 `(p, t)` equations; see `docs/expansion/states-from-other-pairs-rs.md`.

### `STATE_TS`

**In plain words:** Tells you the full state of water, when you know its temperature and entropy.

- **Call:** `=STEAM.STATE_TS(A1, A2)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | see meaning | Temperature in K, 273.15 <= t <= 1073.15 | see meaning |
| `s` | number (cell or typed value) | see meaning | Finite entropy in kJ/(kg K) | see meaning |

**Result:** One row of 10 cells: `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` and `h` (kJ/kg), `s`, `cp` and `cv` (kJ/(kg K)), `w` (m/s). A wet state has no `cp`, `cv` or `w`: those three cells show #NUM!.

**Errors:**

- An input is NaN or infinite: `#NUM!`. Give a finite number.
- An input is outside its limits, or no state fits the pair: `#VALUE!`. Give numbers that fit one state of water.
- Two states fit the pair: `#VALUE!` with the reason `ambiguous`. Use `PRESSURES_TS` or give a different pair.

**Example:**

```excel
=STEAM.STATE_TS(300, 0.5)
```

Cell values:

```text
0.00353658941301, 300, 1.9413195601, 0.515113544702, 142.816087548, 144.637832656, 0.5, NaN, NaN, NaN
```

**Method:** The Rust function of the same name, built for WebAssembly and called from the add-in. The state pairs search for the state with the IF97 `(p, t)` equations; see `docs/expansion/states-from-other-pairs-rs.md`.

### `STATE_TV`

**In plain words:** Tells you the full state of water, when you know its temperature and the volume of one kilogram.

- **Call:** `=STEAM.STATE_TV(A1, A2)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | see meaning | Temperature in K, 273.15 <= t <= 1073.15 | see meaning |
| `v` | number (cell or typed value) | see meaning | Finite specific volume in m^3/kg, v > 0 | see meaning |

**Result:** One row of 10 cells: `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` and `h` (kJ/kg), `s`, `cp` and `cv` (kJ/(kg K)), `w` (m/s). A wet state has no `cp`, `cv` or `w`: those three cells show #NUM!.

**Errors:**

- An input is NaN or infinite: `#NUM!`. Give a finite number.
- An input is outside its limits, or no state fits the pair: `#VALUE!`. Give numbers that fit one state of water.
- Two states fit the pair: `#VALUE!` with the reason `ambiguous`. Use `PRESSURES_TS` or give a different pair.

**Example:**

```excel
=STEAM.STATE_TV(300, 0.001)
```

Cell values:

```text
7.84348175301, 300, 1000, 0.001, 111.929453729, 119.772935482, 0.390938065675, 4.15987911838, 4.1057015587, 1515.47270643
```

**Method:** The Rust function of the same name, built for WebAssembly and called from the add-in. The state pairs search for the state with the IF97 `(p, t)` equations; see `docs/expansion/states-from-other-pairs-rs.md`.

### `STATE_TRHO`

**In plain words:** Tells you the full state of water, when you know its temperature and density.

- **Call:** `=STEAM.STATE_TRHO(A1, A2)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | see meaning | Temperature in K, 273.15 <= t <= 1073.15 | see meaning |
| `rho` | number (cell or typed value) | see meaning | Finite density in kg/m^3, rho > 0 | see meaning |

**Result:** One row of 10 cells: `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` and `h` (kJ/kg), `s`, `cp` and `cv` (kJ/(kg K)), `w` (m/s). A wet state has no `cp`, `cv` or `w`: those three cells show #NUM!.

**Errors:**

- An input is NaN or infinite: `#NUM!`. Give a finite number.
- An input is outside its limits, or no state fits the pair: `#VALUE!`. Give numbers that fit one state of water.
- Two states fit the pair: `#VALUE!` with the reason `ambiguous`. Use `PRESSURES_TS` or give a different pair.

**Example:**

```excel
=STEAM.STATE_TRHO(300, 998)
```

Cell values:

```text
3.33026563821, 300, 998, 0.00100200400802, 112.297731327, 115.634670844, 0.392202945563, 4.17210182331, 4.12013103921, 1508.26526055
```

**Method:** The Rust function of the same name, built for WebAssembly and called from the add-in. The state pairs search for the state with the IF97 `(p, t)` equations; see `docs/expansion/states-from-other-pairs-rs.md`.

### `STATE_PV`

**In plain words:** Tells you the full state of water, when you know its pressure and the volume of one kilogram.

- **Call:** `=STEAM.STATE_PV(A1, A2)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | see meaning | Pressure in MPa, 0 < p <= 100 | see meaning |
| `v` | number (cell or typed value) | see meaning | Finite specific volume in m^3/kg, v > 0 | see meaning |

**Result:** One row of 10 cells: `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` and `h` (kJ/kg), `s`, `cp` and `cv` (kJ/(kg K)), `w` (m/s). A wet state has no `cp`, `cv` or `w`: those three cells show #NUM!.

**Errors:**

- An input is NaN or infinite: `#NUM!`. Give a finite number.
- An input is outside its limits, or no state fits the pair: `#VALUE!`. Give numbers that fit one state of water.
- Two states fit the pair: `#VALUE!` with the reason `ambiguous`. Use `PRESSURES_TS` or give a different pair.

**Example:**

```excel
=STEAM.STATE_PV(3, 0.001)
```

Cell values:

```text
3, 290.772472638, 1000, 0.001, 73.8074530759, 76.8074530759, 0.261865369167, 4.17733874708, 4.1554567014, 1480.27333189
```

**Method:** The Rust function of the same name, built for WebAssembly and called from the add-in. The state pairs search for the state with the IF97 `(p, t)` equations; see `docs/expansion/states-from-other-pairs-rs.md`.

### `STATE_HS`

**In plain words:** Tells you the full state of water, when you know its enthalpy and entropy.

- **Call:** `=STEAM.STATE_HS(A1, A2)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | number (cell or typed value) | see meaning | Finite enthalpy in kJ/kg | see meaning |
| `s` | number (cell or typed value) | see meaning | Finite entropy in kJ/(kg K) | see meaning |

**Result:** One row of 10 cells: `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` and `h` (kJ/kg), `s`, `cp` and `cv` (kJ/(kg K)), `w` (m/s). A wet state has no `cp`, `cv` or `w`: those three cells show #NUM!.

**Errors:**

- An input is NaN or infinite: `#NUM!`. Give a finite number.
- An input is outside its limits, or no state fits the pair: `#VALUE!`. Give numbers that fit one state of water.
- Two states fit the pair: `#VALUE!` with the reason `ambiguous`. Use `PRESSURES_TS` or give a different pair.

**Example:**

```excel
=STEAM.STATE_HS(2800, 6.5)
```

Cell values:

```text
1.37101180013, 471.364328369, 6.87065308932, 0.145546571337, 2600.45393323, 2800, 6.5, 2.78720114881, 1.95344299723, 507.247356902
```

**Method:** The Rust function of the same name, built for WebAssembly and called from the add-in. The state pairs search for the state with the IF97 `(p, t)` equations; see `docs/expansion/states-from-other-pairs-rs.md`.

### `PRESSURES_TS`

**In plain words:** Tells you the pressures that fit one temperature and one entropy. Some pairs fit two states.

- **Call:** `=STEAM.PRESSURES_TS(A1, A2)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | see meaning | Temperature in K, 273.15 <= t <= 1073.15 | see meaning |
| `s` | number (cell or typed value) | see meaning | Finite entropy in kJ/(kg K) | see meaning |

**Result:** One row of 2 cells: `p1` and `p2`, in MPa. When only one state fits, `p2` shows #NUM!.

**Errors:**

- An input is NaN or infinite: `#NUM!`. Give a finite number.
- An input is outside its limits, or no state fits the pair: `#VALUE!`. Give numbers that fit one state of water.
- The pair fits more than two states or none: `#VALUE!`.

**Example:**

```excel
=STEAM.PRESSURES_TS(500, 7)
```

Cell values:

```text
0.713891415941, NaN
```

**Method:** The Rust function of the same name, built for WebAssembly and called from the add-in. The state pairs search for the state with the IF97 `(p, t)` equations; see `docs/expansion/states-from-other-pairs-rs.md`.

### `IONIZATION_PKW`

**In plain words:** Tells you the ionization constant of water (pKw), when you know its temperature and density.

- **Call:** `=STEAM.IONIZATION_PKW(A1, A2)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | see meaning | Temperature in K | see meaning |
| `rho` | number (cell or typed value) | see meaning | Density in kg/m^3 | see meaning |

**Result:** One number, dimensionless.

**Errors:**

- An input is NaN or infinite: `#NUM!`. Give a finite number.
- An input is outside its limits, or no state fits the pair: `#VALUE!`. Give numbers that fit one state of water.

**Example:**

```excel
=STEAM.IONIZATION_PKW(300, 1000)
```

Cell values:

```text
13.9066722852
```

**Method:** The Rust function of the same name, built for WebAssembly and called from the add-in. The state pairs search for the state with the IF97 `(p, t)` equations; see `docs/expansion/states-from-other-pairs-rs.md`.

### `IONIZATION_PKW_PT`

**In plain words:** Tells you the ionization constant of water (pKw), when you know its pressure and temperature.

- **Call:** `=STEAM.IONIZATION_PKW_PT(A1, A2)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | see meaning | Pressure in MPa | see meaning |
| `t` | number (cell or typed value) | see meaning | Temperature in K | see meaning |

**Result:** One number, dimensionless.

**Errors:**

- An input is NaN or infinite: `#NUM!`. Give a finite number.
- An input is outside its limits, or no state fits the pair: `#VALUE!`. Give numbers that fit one state of water.

**Example:**

```excel
=STEAM.IONIZATION_PKW_PT(10, 300)
```

Cell values:

```text
13.8992181499
```

**Method:** The Rust function of the same name, built for WebAssembly and called from the add-in. The state pairs search for the state with the IF97 `(p, t)` equations; see `docs/expansion/states-from-other-pairs-rs.md`.

### `IONIZATION_PKW_SATURATED_LIQUID`

**In plain words:** Tells you the ionization constant of water (pKw) on the line of saturated liquid, when you know the temperature.

- **Call:** `=STEAM.IONIZATION_PKW_SATURATED_LIQUID(A1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | see meaning | Temperature in K | see meaning |

**Result:** One number, dimensionless.

**Errors:**

- An input is NaN or infinite: `#NUM!`. Give a finite number.
- An input is outside its limits, or no state fits the pair: `#VALUE!`. Give numbers that fit one state of water.

**Example:**

```excel
=STEAM.IONIZATION_PKW_SATURATED_LIQUID(300)
```

Cell values:

```text
13.933992778
```

**Method:** The Rust function of the same name, built for WebAssembly and called from the add-in. The state pairs search for the state with the IF97 `(p, t)` equations; see `docs/expansion/states-from-other-pairs-rs.md`.

### `NEUTRAL_PH`

**In plain words:** Tells you the pH of neutral water, when you know its pressure and temperature.

- **Call:** `=STEAM.NEUTRAL_PH(A1, A2)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | see meaning | Pressure in MPa | see meaning |
| `t` | number (cell or typed value) | see meaning | Temperature in K | see meaning |

**Result:** One number, dimensionless.

**Errors:**

- An input is NaN or infinite: `#NUM!`. Give a finite number.
- An input is outside its limits, or no state fits the pair: `#VALUE!`. Give numbers that fit one state of water.

**Example:**

```excel
=STEAM.NEUTRAL_PH(10, 300)
```

Cell values:

```text
6.94960907493
```

**Method:** The Rust function of the same name, built for WebAssembly and called from the add-in. The state pairs search for the state with the IF97 `(p, t)` equations; see `docs/expansion/states-from-other-pairs-rs.md`.

### `PROPERTY`

**In plain words:** Tells you one property of water, when you give the name of the property you want and two other properties with their names.

- **Call:** `=STEAM.PROPERTY(A1, A2, A3, A4, A5)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `output` | text (cell or typed value) | see meaning | Name of the property to return, such as D, H, S or density | see meaning |
| `input1` | text (cell or typed value) | see meaning | Name of the first input property, such as P or T | see meaning |
| `value1` | number (cell or typed value) | see meaning | Value of the first input, in the unit of its property | see meaning |
| `input2` | text (cell or typed value) | see meaning | Name of the second input property, such as P or T | see meaning |
| `value2` | number (cell or typed value) | see meaning | Value of the second input, in the unit of its property | see meaning |

**Result:** One number, in the unit of the output property (units as in the `State` fields: MPa, K, kJ/kg, kJ/(kg K), kg/m³, m³/kg, m/s, Pa s, W/(m K), N/m).

**Errors:**

- A name is not a property name: `#NUM!` with the list of names. Names: temperature, pressure, enthalpy, entropy, volume, density, internal_energy, cp, cv, speed_of_sound, quality, viscosity, thermal_conductivity, surface_tension, prandtl, or the letters T, P, H, S, D, U, Q, C, O, A, V, L, I.
- A value is NaN or infinite: `#NUM!`.
- The pair fits no state, or the output has no value there (for example quality of a single-phase state): `#NUM!` or `#VALUE!` as the status says.

**Example:**

```excel
=STEAM.PROPERTY("D", "P", 10, "T", 700)
```

Cell values:

```text
35.350699875
```

**Method:** The Rust function of the same name, built for WebAssembly and called from the add-in. The state pairs search for the state with the IF97 `(p, t)` equations; see `docs/expansion/states-from-other-pairs-rs.md`.

### `THERMAL_COEFFICIENTS_PT`

**In plain words:** Tells you how liquid water or steam changes with temperature and pressure, when you know its pressure and temperature.

- **Call:** `=STEAM.THERMAL_COEFFICIENTS_PT(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0 < p <= 100 |
| `t` | number (cell or typed value) | K | Temperature in K | 273.15 <= t <= 1073.15; regions 1 and 2 only |

**Result:** One row of 3 cells: `alpha` (1/K), `kappa` (1/MPa) and `mu` (K/MPa).

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.THERMAL_COEFFICIENTS_PT(3, 300)
```

Cell values:

```text
0.000277354533427, 0.000446382122802, -0.220168608597
```

**Method:** Evaluates the derivatives of the IF97 region 1 or region 2 equation.

### `QUALITY_PH`

**In plain words:** Tells you which part of a wet mixture is steam, when you know the pressure and the enthalpy.

- **Call:** `=STEAM.QUALITY_PH(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | saturation at 273.15 K through 623.15 K |
| `h` | number (cell or typed value) | kJ/kg | Finite enthalpy in kJ/kg | between saturated liquid and vapor values |

**Result:** One number, in dimensionless.

**Errors:**

- `p` or `h` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `h` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.QUALITY_PH(0.1, 1500)
```

Cell values:

```text
0.479538075682
```

**Method:** Interpolates the enthalpy between the saturated liquid and saturated vapor values.

### `QUALITY_PS`

**In plain words:** Tells you which part of a wet mixture is steam, when you know the pressure and the entropy.

- **Call:** `=STEAM.QUALITY_PS(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | saturation at 273.15 K through 623.15 K |
| `s` | number (cell or typed value) | kJ/(kg K) | Finite entropy in kJ/(kg K) | between saturated liquid and vapor values |

**Result:** One number, in dimensionless.

**Errors:**

- `p` or `s` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `s` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.QUALITY_PS(0.1, 4)
```

Cell values:

```text
0.445397960732
```

**Method:** Interpolates the entropy between the saturated liquid and saturated vapor values.

### `WET_PROPERTIES_PX`

**In plain words:** Tells you the properties of a wet mixture of water and steam, when you know the pressure and the steam fraction.

- **Call:** `=STEAM.WET_PROPERTIES_PX(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | saturation at 273.15 K through 623.15 K |
| `x` | number (cell or typed value) | dimensionless | Dimensionless vapor mass fraction | 0 <= x <= 1 |

**Result:** One row of 4 cells: `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg) and `s` (kJ/(kg K)).

**Errors:**

- `p` or `x` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `x` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.WET_PROPERTIES_PX(0.1, 0.5)
```

Cell values:

```text
0.847532835371, 1461.43977979, 1546.19306332, 4.33068340742
```

**Method:** Mixes the saturated liquid and saturated vapor values by the vapor mass fraction.

### `SURFACE_TENSION`

**In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.

- **Call:** `=STEAM.SURFACE_TENSION(A1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | K | Temperature in K | 273.15 <= t <= 647.096 |

**Result:** One number, in N/m.

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.SURFACE_TENSION(300)
```

Cell values:

```text
0.0716859625272
```

**Method:** Evaluates the IAPWS surface tension formula.

### `VISCOSITY`

**In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.

- **Call:** `=STEAM.VISCOSITY(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | number (cell or typed value) | kg/m³ | Finite density in kg/m³ | rho >= 0 |
| `t` | number (cell or typed value) | K | Temperature in K | 273.15 <= t <= 1173.15 |

**Result:** One number, in Pa s.

**Errors:**

- `rho` or `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `rho` or `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.VISCOSITY(998, 300)
```

Cell values:

```text
0.000853465964633
```

**Method:** Evaluates the IAPWS industrial viscosity formula, without the critical enhancement.

### `DIELECTRIC_CONSTANT`

**In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.

- **Call:** `=STEAM.DIELECTRIC_CONSTANT(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | K | Temperature in K | see IAPWS R8-97 |
| `rho` | number (cell or typed value) | kg/m³ | Density in kg/m³ | rho >= 0 |

**Result:** One number, without a unit.

**Errors:**

- `t` or `rho` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `t` or `rho` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.DIELECTRIC_CONSTANT(300, 998)
```

Cell values:

```text
77.8669904587
```

**Method:** Evaluates the IAPWS R8-97 static dielectric constant formula.

### `REFRACTIVE_INDEX`

**In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.

- **Call:** `=STEAM.REFRACTIVE_INDEX(A1, B1, C1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | number (cell or typed value) | K | Temperature in K | see IAPWS R9-97 |
| `rho` | number (cell or typed value) | kg/m³ | Density in kg/m³ | rho >= 0 |
| `wavelength` | number (cell or typed value) | µm | Wavelength in micrometres | 0.2 <= wavelength <= 1.1 |

**Result:** One number, without a unit.

**Errors:**

- `t`, `rho` or `wavelength` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `t`, `rho` or `wavelength` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.REFRACTIVE_INDEX(298.15, 997, 0.589)
```

Cell values:

```text
1.33285203699
```

**Method:** Evaluates the IAPWS R9-97 refractive index formula.

### `REGION2_METASTABLE`

**In plain words:** Tells you the state of single-phase metastable vapor below saturation.

- **Call:** `=STEAM.REGION2_METASTABLE(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (cell or typed value) | MPa | Pressure in MPa | 0.000611657 <= p <= 10 |
| `t` | number (cell or typed value) | K | Temperature in K | metastable range of region 2 |

**Result:** One row of 10 cells, in this order:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.REGION2_METASTABLE(0.1, 370)
```

Cell values:

```text
0.1, 370, 0.59511051594, 1.680360157, 2501.15809695, 2669.19411265, 7.34330919933, 2.10110651545, 1.57187246127, 469.864916312
```

**Method:** Evaluates the IAPWS metastable steam equation of region 2.

### `THERMAL_CONDUCTIVITY_RHO_T`

**In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).

- **Call:** `=STEAM.THERMAL_CONDUCTIVITY_RHO_T(A1, B1)`, with each input in its own cell.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | number (cell or typed value) | kg/m³ | Density in kg/m³ | rho > 0 |
| `t` | number (cell or typed value) | K | Temperature in K | 623.15 <= t <= 863.15 |

**Result:** One number, in W/(m K).

**Errors:**

- `rho` or `t` is NaN, infinite or has an invalid sign: `#NUM!`. Give a finite number that is inside the limits.
- `rho` or `t` is outside its limits: `#VALUE!`. Give a number that is inside the limits in the table.
- The result is not a finite number: `#NUM!`. Move the inputs away from the edge of the valid range.

**Example:**

```excel
=STEAM.THERMAL_CONDUCTIVITY_RHO_T(322, 650)
```

Cell values:

```text
0.54933840852
```

**Method:** Evaluates the IAPWS thermal conductivity with the critical enhancement.

## Uncertainty

Existing formulas do not change: the name, the arguments and the result of every function above stay as they are.

A cell holds one number, so the same name cannot take a value and a standard deviation. Each function that has an uncertain form has a second function with `_U` at the end. Its arguments are the inputs in the same order as the plain function, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0 (an exact input). The standard deviation has the unit of its input; for a temperature it is a difference in K.

The result is a row of three cells for each output: value, std_dev and note. The value has the same bits as the plain result. The note cell is empty, or it has the near_limit warning as text when an input is within 2 standard deviations of the edge of its range. An output that is unavailable (for example when a jump of the result lies within 2 standard deviations of the input) has #N/A in the first two cells and the reason in the note cell. A standard deviation that is negative, infinite or not a number gives the error that the add-in uses for bad input, with the input name and the reason in the text.

Plain call and uncertain call, side by side:

```excel
=STEAM.SATURATION_PRESSURE(300)
=STEAM.SATURATION_PRESSURE_U(300, 0.5)
```

The first formula gives the pressure. The second formula spills one row: the same pressure, its standard deviation for a temperature that is 0.5 K uncertain, and an empty note.

The functions with `_U` are: `STEAM.B23_PRESSURE_U`, `STEAM.B23_TEMPERATURE_U`, `STEAM.THERMAL_CONDUCTIVITY_BACKGROUND_U`, `STEAM.REGION1_U`, `STEAM.REGION2_U`, `STEAM.SATURATION_PRESSURE_U`, `STEAM.SATURATION_PRESSURE_SLOPE_U`, `STEAM.SATURATION_TEMPERATURE_SLOPE_U`, `STEAM.VAPORIZATION_ENTHALPY_U`, `STEAM.SATURATION_TEMPERATURE_U`, `STEAM.REGION3_U`, `STEAM.REGION3_PT_U`, `STEAM.SATURATED_LIQUID_REGION3_U`, `STEAM.SATURATED_VAPOR_REGION3_U`, `STEAM.REGION5_U`, `STEAM.REGION5_THERMAL_COEFFICIENTS_U`, `STEAM.REGION5_PH_U`, `STEAM.REGION5_PS_U`, `STEAM.STATE_PT_U`, `STEAM.SATURATED_LIQUID_U`, `STEAM.SATURATED_VAPOR_U`, `STEAM.STATE_PH_U`, `STEAM.STATE_PS_U`, `STEAM.THERMAL_COEFFICIENTS_PT_U`, `STEAM.QUALITY_PH_U`, `STEAM.QUALITY_PS_U`, `STEAM.WET_PROPERTIES_PX_U`, `STEAM.SURFACE_TENSION_U`, `STEAM.VISCOSITY_U`, `STEAM.DIELECTRIC_CONSTANT_U`, `STEAM.REFRACTIVE_INDEX_U`, `STEAM.REGION2_METASTABLE_U`, `STEAM.THERMAL_CONDUCTIVITY_RHO_T_U`.

`STEAM.REGION_OF` has no uncertain form: it returns a region code, and a code has no standard deviation. The functions that this add-in does not have today (`thermal_conductivity` with pressure and temperature) are in the [XLL](excel-xll.md) only and have no `_U` function here.

## Errors

An input that Excel cannot use gives a cell error. The cell shows the code. The hover message has the form `input: reason`.

- `#NUM!`: an input is NaN, infinite or has an invalid sign (`InvalidInput`), or the result is not a finite number (`NoValue`). Correct the input value.
- `#VALUE!`: an input is outside its limits (`OutOfRange`), or another error. Read the limits in the section of the function.


| Core error | Excel cell |
| --- | --- |
| `InvalidInput` (NaN, infinity or an invalid sign) | `#NUM!` |
| `NoValue` (nonfinite result) | `#NUM!` |
| `OutOfRange` | `#VALUE!` |
| Other `SteamError` kinds, including bad call and panic status | `#VALUE!` |

The hover message is `input: reason`, for example `t: must be finite and greater than 0`.
The first invalid input in signature order is reported. `#N/A` is supported by the registration
adapter but is not emitted by the current core-error mapping. Non-`SteamError` exceptions are
rethrown; a native WebAssembly trap is not converted into a core error cell.
The Node example shows the cell code followed by its hover message on the same line.

## Number types

- The functions use double precision (`f64`) only. The single-precision type of the library is not in Excel.
- Each input is one number: a typed value or a reference to one cell. To calculate a column, copy the formula down.
- State functions fill one row of cells to the right. Keep those cells empty.
- Units are the IF97 units: MPa, K, kg/m³, kJ/kg and kJ/(kg K), not Pa, J or Celsius. Add 273.15 to a Celsius value to get K.

## Accuracy

The library compares its results with an independent calculation at 60 digits. It also checks the printed IAPWS verification values. The Rust core does all the work. The Excel layer only passes numbers and gives the same bits as the core. The largest compared error is 2.22e+6 for double numbers. These numbers count units of the rounding step of the number type. They are not a relative error. The comparison does not cover 15 functions. Other tests of the core check them. Region 3 near the critical point is hard to calculate. See the [validation report](https://github.com/ricemath/ricemath-steam/blob/main/docs/validation-report.json).

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: b23_pressure_batch, b23_temperature_batch, saturation_pressure_batch, saturation_temperature_batch, batch_kernel, thermal_conductivity, thermal_conductivity_rho_t
Not in this language yet: `thermal_conductivity`.
Not in this language yet: `thermal_conductivity_rho_t`.

Not in this language: dielectric_constant, refractive_index

These electrical and optical functions are available through the Rust API. This binding does not expose them.

## Release notes

- **Unreleased:** plain-language pages for every function; the state pairs, the ionization constant and `STEAM.PROPERTY`.
- **0.1.1 (2026-12-13):** the Excel add-in and XLL is in this repository. It is not in a package registry. Build it from a checkout.
- **0.1.0 (2026-12-08):** first release of the core. The functions of this page are the functions of the core: states of regions 1, 2, 3 and 5, saturation, the B23 boundary, region selection, viscosity, thermal conductivity and surface tension.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-steam/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-steam/issues).

## Technical notes

### Status

The private `excel/` Office.js add-in is not published. Nothing has been uploaded to AppSource
or npm. The XLL chain follows this Office.js chain; there is no XLL in this add-in.
The checks here run under Node without Excel. Sideloading and the Excel host remain owner checks.

### How it works

`excel/manifest.xml` declares namespace `STEAM` and a long-lived shared runtime page,
`excel/src/functions.html`. That page loads Office.js and the compiled `register.js` module.
On `Office.onReady`, registration loads `steam.wasm`, calls `setEngine`, installs the
`CustomFunctions.Error` factory and associates all 30 ids with their functions.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json` from the
`@customfunction`, `@param` and return types in the TypeScript JSDoc. Never edit that JSON by hand.
The manifest points Excel to the metadata, script and shared runtime page.

The functions call `engine().f64` through `wasm/js/steam.js`. The Rust `wasm/` workspace member
uses the `capi/` boundary and the core equations; the JavaScript layer supplies no property formulas.
See [the WebAssembly document](wasm.md) for the ABI, buffer ownership and validation routes.
One shared runtime uses one module instance and its mutable call buffer.

### Lint and tests

The host tool prefix is installed by the owner, outside the repository:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can override that prefix for the gate and ESLint config. There are no runtime
npm dependencies. The gate never runs `npm install`.

Run `nice -n 10 tools/gate.sh`. Its Excel steps are:

1. **Excel: functions.json matches the JSDoc**: generation with `--check` checks exact metadata.
2. **Excel: tsc --strict --noEmit**: strict, erasable TypeScript checks for source and test files.
3. **Excel: eslint (typescript-eslint strict) and prettier --check**: source and test lint,
   plus formatting throughout `excel/`. Exceptions require
   `// eslint-disable-next-line <rule> -- <reason>`; do not use a blanket suppression.
4. **Excel: manifest check**: checks local XML, resources, namespace and version, without a network.
5. **Excel: custom functions under Node over the wasm module**: runs every `excel/tests/*.test.ts`
   with `node --experimental-strip-types --test`. Dispatch checks errors and spill order;
   fixture replay compares f64 bits and mapped errors with native results. Add-in tests check metadata,
   manifest rejection, registration parity and build layout. Document tests compare the example output
   line by line, prove a changed line fails with its number, check the source block and all function ids.
6. **Excel: add-in build**: compiles and copies the assets to `target/excel/dist`.

Missing host tools print `SKIPPED:`. The wasm-dependent tests skip when Node or the wasm target is
missing; test type checks skip without `@types/node`. A successful full gate ends with `GATE GREEN`.
The preceding WebAssembly step builds `target/wasm/steam.wasm` and native fixture results for replay.
No Excel installation is needed for these Node tests.

For the document check alone after building the module:

```sh
RICEMATH_STEAM_WASM="$PWD/target/wasm/steam.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

### Example

`excel/examples/example.ts` takes the wasm module path as its first argument, sets the engine and
calls the same functions as Excel. Five scalar formulas cover different modules, followed by two
error cells. Numeric values use 12 significant digits; this display rounding does not change the
calculation precision. The errors include the hover message after the code.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/steam.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value (hover message for errors)
=STEAM.B23_PRESSURE(623.15) | 16.5291642526
=STEAM.SATURATION_PRESSURE(300) | 0.00353658941301
=STEAM.SURFACE_TENSION(300) | 0.0716859625272
=STEAM.VISCOSITY(998,300) | 0.000853465964633
=STEAM.THERMAL_CONDUCTIVITY_BACKGROUND(998,300) | 0.611300069296
=STEAM.B23_PRESSURE(-1) | #NUM!: t: must be finite and greater than 0
=STEAM.B23_PRESSURE(600) | #VALUE!: t: 623.15 <= t <= 863.15 K
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/steam.js";
import { setEngine } from "../src/engine.ts";
import {
  b23_pressure,
  saturation_pressure,
  surface_tension,
  viscosity,
  thermal_conductivity_background,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

const cells: readonly [string, () => number][] = [
  ["=STEAM.B23_PRESSURE(623.15)", (): number => b23_pressure(623.15)],
  ["=STEAM.SATURATION_PRESSURE(300)", (): number => saturation_pressure(300)],
  ["=STEAM.SURFACE_TENSION(300)", (): number => surface_tension(300)],
  ["=STEAM.VISCOSITY(998,300)", (): number => viscosity(998, 300)],
  [
    "=STEAM.THERMAL_CONDUCTIVITY_BACKGROUND(998,300)",
    (): number => thermal_conductivity_background(998, 300),
  ],
  ["=STEAM.B23_PRESSURE(-1)", (): number => b23_pressure(-1)],
  ["=STEAM.B23_PRESSURE(600)", (): number => b23_pressure(600)],
];
console.log("Formula | Cell value (hover message for errors)");
for (const [formula, calculate] of cells) {
  let value: string;
  try {
    value = calculate().toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    value = error.message;
  }
  console.log(`${formula} | ${value}`);
}
```


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
