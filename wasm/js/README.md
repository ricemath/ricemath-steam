# @ricemath/steam, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md <<cut 1493 chars by kit>>

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that  <<cut 368 chars by kit>>

## Install

```sh
npm install @ricemath/steam
```

- Version 0.1.1 is on npm (released 2026-12-10).
- The package needs Node 22 or later, or a browser with WebAssembly and ES modules.
- The package is an ES module only, has no dependency and has TypeScript types (`steam.d.ts`).
- The code is a WebAssembly module (`steam.wasm`). It has no native part, so it runs on every platform that runs Node or a browser.

Import line:

```js
import {load, SteamError, STATUS} from '@ricemath/steam';
```

## Quick start

In Node, call `load()` with no argument. It reads `steam.wasm` next to `steam.js`.

```js
import {load} from '@ricemath/steam';

const steam = await load();
const state = steam.f64.region1(3, 300);
console.log(state.h, state.rho);
console.log(steam.f64.saturationPressure(300));
```

```text
115.33127302143839 997.8529400984821
0.003536589413013015
```

This program shows an error. A failed call throws `SteamError`:

```js
import {load, SteamError} from '@ricemath/steam';

const steam = await load();
try {
  steam.f64.region1(-1, 300);
} catch (e) {
  if (e instanceof SteamError) console.log(e.status, e.code, e.input, e.reason);
  else throw e;
}
```

```text
257 invalid_input p must be finite and greater than 0
```

In a browser, `load()` with no argument fetches `steam.wasm` next to `steam.js`.
A bundler can move the file. Then read the bytes yourself and pass them to `load`.
`load` accepts an `ArrayBuffer`, a typed-array view or a `WebAssembly.Module`.

```js
import {load} from '@ricemath/steam';

const bytes = await (await fetch('/assets/steam.wasm')).arrayBuffer();
const steam = await load(bytes);
// Or: const steam = await load(await WebAssembly.compileStreaming(fetch('/assets/steam.wasm')));
```

## Functions

`steam.f64` holds each function in double precision. `steam.f32` holds the same functions in single precision: each argument and each result is rounded to a 32-bit float. Every example below assumes `const steam = await load();` and prints  <<cut 163 chars by kit>>

| Function | What it gives |
| --- | --- |
| [`region1`](#region1) | Tells you the full state of liquid water. |
| [`region2`](#region2) | Tells you the full state of steam. |
| [`region3`](#region3) | Tells you the full state of dense water near the critical point. |
| [`region3Pt`](#region3pt) | Tells you the state of dense water near the critical point. |
| [`region5`](#region5) | Tells you the full state of very hot steam. |
| [`region5Ph`](#region5ph) | Tells you the state of very hot steam. |
| [`region5Ps`](#region5ps) | Tells you the state of very hot steam. |
| [`regionOf`](#regionof) | Tells you which IF97 zone holds a point. |
| [`statePt`](#statept) | Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.. |
| [`statePh`](#stateph) | Tells you the state of water. |
| [`statePs`](#stateps) | Tells you the state of water. |
| [`saturatedLiquid`](#saturatedliquid) | Tells you the state of liquid water at its boiling point. |
| [`saturatedVapor`](#saturatedvapor) | Tells you the state of steam at its boiling point. |
| [`saturatedLiquidRegion3`](#saturatedliquidregion3) | Tells you the state of liquid water at its boiling point near the critical point. |
| [`saturatedVaporRegion3`](#saturatedvaporregion3) | Tells you the state of steam at its boiling point near the critical point. |
| [`saturationPressure`](#saturationpressure) | Tells you at which pressure water boils. |
| [`saturationTemperature`](#saturationtemperature) | Tells you at which temperature water boils. |
| [`saturationPressureSlope`](#saturationpressureslope) | Tells you how fast the boiling pressure grows with the temperature. |
| [`saturationTemperatureSlope`](#saturationtemperatureslope) | Tells you how fast the boiling temperature grows with the pressure. |
| [`vaporizationEnthalpy`](#vaporizationenthalpy) | Tells you how much heat turns one kilogram of boiling water into steam. |
| [`b23Pressure`](#b23pressure) | Tells you the pressure on the line between steam and dense water. |
| [`b23Temperature`](#b23temperature) | Tells you the temperature on the line between steam and dense water. |
| [`thermalCoefficientsPt`](#thermalcoefficientspt) | Tells you three thermal coefficients of water or steam. |
| [`region5ThermalCoefficients`](#region5thermalcoefficients) | Tells you three thermal coefficients of very hot steam. |
| [`qualityPh`](#qualityph) | Tells you the share of steam in a boiling mixture by mass. |
| [`qualityPs`](#qualityps) | Tells you the share of steam in a boiling mixture by mass. |
| [`wetPropertiesPx`](#wetpropertiespx) | Tells you the volume. |
| [`viscosity`](#viscosity) | Tells you how thick the water or steam is. |
| [`thermalConductivityBackground`](#thermalconductivitybackground) | Tells you how well water or steam carries heat. |
| [`surfaceTension`](#surfacetension) | Tells you how strongly the surface of liquid water pulls. |

### `region1`

- **In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.
- **Call:** `steam.f64.region1(p, t)`. For single precision, use `steam.f32.region1(...)`. TypeScript type: `region1(p: number, t: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | more than 0 and at most 100 |
| `t` | `number` | K | temperature | from 273.15 to 623.15 |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`). The function does not check that the water is really liquid.
- **Example:**

```js
const state = steam.f64.region1(3, 300);
console.log(state.rho, state.h, state.w);
```

```text
997.8529400984821 115.33127302143839 1507.7392096690307
```

- **Method:** Evaluates the IF97 region 1 equation and its derivatives.

### `region2`

- **In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.
- **Call:** `steam.f64.region2(p, t)`. For single precision, use `steam.f32.region2(...)`. TypeScript type: `region2(p: number, t: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | more than 0 and at most 100 |
| `t` | `number` | K | temperature | from 273.15 to 1073.15 |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`). The function does not check that the water is really steam.
- **Example:**

```js
const state = steam.f64.region2(1, 450);
console.log(state.rho, state.h, state.w);
```

```text
5.1950256055483255 2768.7421965423277 497.8560266672745
```

- **Method:** Evaluates the IF97 region 2 equation and its derivatives.

### `region3`

- **In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.
- **Call:** `steam.f64.region3(rho, t)`. For single precision, use `steam.f32.region3(...)`. TypeScript type: `region3(rho: number, t: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `number` | kg/m³ | density | more than 0 |
| `t` | `number` | K | temperature | from 623.15 to 863.15 |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`). The function does not check the zone boundaries.
- **Example:**

```js
const state = steam.f64.region3(500, 650);
console.log(state.rho, state.h, state.w);
```

```text
500 1863.43018983341 502.00555375780544
```

- **Method:** Evaluates the IF97 region 3 equation and its derivatives.

### `region3Pt`

- **In plain words:** Tells you the state of dense water near the critical point, when you know pressure and temperature. You need it when you have no density.
- **Call:** `steam.f64.region3Pt(p, t)`. For single precision, use `steam.f32.region3Pt(...)`. TypeScript type: `region3Pt(p: number, t: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | at most 100, on the region 3 side of the B23 line |
| `t` | `number` | K | temperature | from 647.096 to 863.15 |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
- **Example:**

```js
const state = steam.f64.region3Pt(25, 650);
console.log(state.rho, state.h, state.w);
```

```text
488.87505207909084 1876.3591225169603 478.9802546548987
```

- **Method:** Finds the density in region 3 for the given pressure, then evaluates the region 3 equation.

### `region5`

- **In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.
- **Call:** `steam.f64.region5(p, t)`. For single precision, use `steam.f32.region5(...)`. TypeScript type: `region5(p: number, t: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | more than 0 and at most 50 |
| `t` | `num
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 36417 bytes)
