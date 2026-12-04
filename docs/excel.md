# Excel add-in

## Status

The private `excel/` Office.js add-in is not published. Nothing has been uploaded to AppSource
or npm. The XLL chain follows this Office.js chain; there is no XLL in this add-in.
The checks here run under Node without Excel. Sideloading and the Excel host remain owner checks.

## Functions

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

| Excel name (id after `STEAM.`) | Arguments, units and ranges | Rust function |
| --- | --- | --- |
| `STEAM.B23_PRESSURE` | `t`: Temperature in K, 623.15 <= t <= 863.15. | `b23_pressure` |
| `STEAM.B23_TEMPERATURE` | `p`: Pressure in MPa, 16.5291643 <= p <= 100. | `b23_temperature` |
| `STEAM.THERMAL_CONDUCTIVITY_BACKGROUND` | `rho`: Finite density in kg/m^3, rho >= 0.; `t`: Temperature in K, 273.15 <= t <= 1173.15. | `thermal_conductivity_background` |
| `STEAM.REGION1` | `p`: Pressure in MPa, 0 < p <= 100.; `t`: Temperature in K, 273.15 <= t <= 623.15. | `region1` |
| `STEAM.REGION2` | `p`: Pressure in MPa, 0 < p <= 100.; `t`: Temperature in K, 273.15 <= t <= 1073.15. | `region2` |
| `STEAM.SATURATION_PRESSURE` | `t`: Temperature in K, 273.15 <= t <= 647.096. | `saturation_pressure` |
| `STEAM.SATURATION_PRESSURE_SLOPE` | `t`: Temperature in K, 273.15 <= t <= 647.096. | `saturation_pressure_slope` |
| `STEAM.SATURATION_TEMPERATURE_SLOPE` | `p`: Pressure in MPa, 0.000611213 <= p <= 22.064. | `saturation_temperature_slope` |
| `STEAM.VAPORIZATION_ENTHALPY` | `t`: Temperature in K, 273.15 <= t <= 623.15. | `vaporization_enthalpy` |
| `STEAM.SATURATION_TEMPERATURE` | `p`: Pressure in MPa, 0.000611213 <= p <= 22.064. | `saturation_temperature` |
| `STEAM.REGION3` | `rho`: Finite density in kg/m^3, rho > 0.; `t`: Temperature in K, 623.15 <= t <= 863.15. | `region3` |
| `STEAM.REGION3_PT` | `p`: Pressure in MPa, 0 < p <= 100 and p >= B23(t).; `t`: Temperature in K, 647.096 <= t <= 863.15. | `region3_pt` |
| `STEAM.SATURATED_LIQUID_REGION3` | `t`: Temperature in K, 623.15 <= t <= 647.0. | `saturated_liquid_region3` |
| `STEAM.SATURATED_VAPOR_REGION3` | `t`: Temperature in K, 623.15 <= t <= 647.0. | `saturated_vapor_region3` |
| `STEAM.REGION5` | `p`: Pressure in MPa, 0 < p <= 50.; `t`: Temperature in K, 1073.15 <= t <= 2273.15. | `region5` |
| `STEAM.REGION5_THERMAL_COEFFICIENTS` | `p`: Pressure in MPa, 0 < p <= 50.; `t`: Temperature in K, 1073.15 <= t <= 2273.15. | `region5_thermal_coefficients` |
| `STEAM.REGION5_PH` | `p`: Pressure in MPa, 0 < p <= 50.; `h`: Finite enthalpy in kJ/kg, between region5(p, 1073.15) and region5(p, 2273.15). | `region5_ph` |
| `STEAM.REGION5_PS` | `p`: Pressure in MPa, 0 < p <= 50.; `s`: Finite entropy in kJ/(kg K), between region5(p, 1073.15) and region5(p, 2273.15). | `region5_ps` |
| `STEAM.REGION_OF` | `p`: Pressure in MPa, 0 < p <= 100; p <= 50 when t > 1073.15.; `t`: Temperature in K, 273.15 <= t <= 2273.15. | `region_of` |
| `STEAM.STATE_PT` | `p`: Pressure in MPa, 0 < p <= 100; p <= 50 when t > 1073.15.; `t`: Temperature in K, 273.15 <= t <= 2273.15. | `state_pt` |
| `STEAM.SATURATED_LIQUID` | `t`: Temperature in K, 273.15 <= t <= 623.15. | `saturated_liquid` |
| `STEAM.SATURATED_VAPOR` | `t`: Temperature in K, 273.15 <= t <= 623.15. | `saturated_vapor` |
| `STEAM.STATE_PH` | `p`: Pressure in MPa, 0 < p <= 100.; `h`: Finite enthalpy in kJ/kg, within regions 1 or 2 at 273.15 <= t <= 1073.15 K. | `state_ph` |
| `STEAM.STATE_PS` | `p`: Pressure in MPa, 0 < p <= 100.; `s`: Finite entropy in kJ/(kg K), within regions 1 or 2 at 273.15 <= t <= 1073.15 K. | `state_ps` |
| `STEAM.THERMAL_COEFFICIENTS_PT` | `p`: Pressure in MPa, 0 < p <= 100.; `t`: Temperature in K, 273.15 <= t <= 1073.15; regions 1 and 2 only. | `thermal_coefficients_pt` |
| `STEAM.QUALITY_PH` | `p`: Pressure in MPa, saturation at 273.15 K through 623.15 K.; `h`: Finite enthalpy in kJ/kg, between saturated liquid and vapor values. | `quality_ph` |
| `STEAM.QUALITY_PS` | `p`: Pressure in MPa, saturation at 273.15 K through 623.15 K.; `s`: Finite entropy in kJ/(kg K), between saturated liquid and vapor values. | `quality_ps` |
| `STEAM.WET_PROPERTIES_PX` | `p`: Pressure in MPa, saturation at 273.15 K through 623.15 K.; `x`: Dimensionless vapor mass fraction, 0 <= x <= 1. | `wet_properties_px` |
| `STEAM.SURFACE_TENSION` | `t`: Temperature in K, 273.15 <= t <= 647.096. | `surface_tension` |
| `STEAM.VISCOSITY` | `rho`: Finite density in kg/m^3, rho >= 0.; `t`: Temperature in K, 273.15 <= t <= 1173.15. | `viscosity` |

The direct region functions do not check phase boundaries: region 1 does not check the saturation
side, region 2 checks neither saturation nor B23, and region 3 from density checks no phase boundary.
`STATE_PT` excludes region 3; use `REGION3` with density or `REGION3_PT` in its supercritical range.
`STATE_PH`, `STATE_PS` and `THERMAL_COEFFICIENTS_PT` cover regions 1 and 2 only; the region 5
inverse functions have separate names. Quality and wet properties use saturation through 623.15 K.
`VISCOSITY` uses the industrial form, with no critical enhancement. The background conductivity
also omits critical enhancement; the caller must choose a physically valid density and temperature.

## Errors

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

## How it works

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

## Build and sideload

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

## Lint and tests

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

## Example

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
