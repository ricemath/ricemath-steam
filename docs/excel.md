# STEAM, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md <<cut 1493 chars by kit>>

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that  <<cut 368 chars by kit>>

This page is for the Excel functions `STEAM.<NAME>`. You type them in a cell like any Excel formula. It lists every function with its formula, inputs, result, errors and an example.

## Install

There are two ways to add the functions to Excel. Neither is in a store or a package registry. You build both from a checkout of the repository.

- **Office add-in (Office.js):** works in Excel on the web, on Mac and on Windows, where the host supports custom functions with a shared runtime. It runs the library as WebAssembly. Choose it for Excel on the web or on Mac, or when you wan <<cut 50 chars by kit>>
- **XLL add-in:** a native add-in for 64-bit Excel for Windows only. It needs no web server. Choose it for Windows desktop Excel when you prefer a local file. The XLL is not signed. For its build and install steps, read the [XLL page](https <<cut 67 chars by kit>>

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

[`B23_PRESSURE`](#b23_pressure) | [`B23_TEMPERATURE`](#b23_temperature) | [`THERMAL_CONDUCTIVITY_BACKGROUND`](#thermal_conductivity_background) | [`REGION1`](#region1) | [`REGION2`](#region2) | [`SATURATION_PRESSURE`](#saturation_pressure)  <<cut 965 chars by kit>>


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
| `STEAM.THERMAL_COEFFICIENTS_PT` | `p`: Pressure in MPa, 0 < p <= 100; `t`: Temperature in K, 273.15 <= t <= 1073.15; regions 1 and 2 only. | `thermal_coefficients_pt` |
| `STEAM.QUALITY_PH` | `p`: Pressure in MPa, saturation at 273.15 K through 623.15 K; `h`: Finite enthalpy in kJ/kg, between saturated liquid and vapor values. | `quality_ph` |
| `STEAM.QUALITY_PS` | `p`: Pressure in MPa, saturation at 273.15 K through 623.15 K; `s`: Finite entropy in kJ/(kg K), between saturated liquid and vapor values. | `quality_ps` |
| `STEAM.WET_PROPERTIES_PX` | `p`: Pressure in MPa, saturation at 273.15 K through 623.15 K; `x`: Dimensionless vapor mass fraction, 0 <= x <= 1. | `wet_properties_px` |
| `STEAM.SURFACE_TENSION` | `t`: Temperature in K, 273.15 <= t <= 647.096. | `surface_tension` |
| `STEAM.VISCOSITY` | `rho`: Finite density in kg/m^3, rho >= 0; `t`: Temperature in K, 273.15 <= t <= 1173.15. | `viscosity` |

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

### `THERMAL_CONDUCTIVIT
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 47393 bytes)
