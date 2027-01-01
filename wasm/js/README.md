# @ricemath/steam, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that point. Engineers use it for boilers, turbines, pipes and heating plants. Scientists use it for models and checks. For example, you ask what water is like at 3 MPa and 300 K. The library says the water is liquid and gives its density and its energy. The library uses the standard equations of IAPWS (the International Association for the Properties of Water and Steam).

## Install

```sh
npm install @ricemath/steam
```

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

`steam.f64` holds each function in double precision. `steam.f32` holds the same functions in single precision: each argument and each result is rounded to a 32-bit float. Every example below assumes `const steam = await load();` and prints with `console.log`. `steam.call(name, args)` calls a function by name with a list of numbers. The object `steam` also has `version`, `functionNames` and `exports`.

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
| [`statePx`](#statepx) | Tells you the state of wet steam, when you know pressure and vapor fraction. |
| [`stateTx`](#statetx) | Tells you the state of wet steam, when you know temperature and vapor fraction. |
| [`stateTs`](#statets) | Tells you the state, when you know temperature and entropy. |
| [`stateTv`](#statetv) | Tells you the state, when you know temperature and specific volume. |
| [`stateTrho`](#statetrho) | Tells you the state, when you know temperature and density. |
| [`statePv`](#statepv) | Tells you the state, when you know pressure and specific volume. |
| [`stateHs`](#statehs) | Tells you the state, when you know enthalpy and entropy. Use it for a turbine or a compressor. |
| [`pressuresTs`](#pressurests) | Tells you the pressures of the states that have one temperature and one entropy. Use it when `stateTs` says `ambiguous`. |
| [`ionizationPkw`](#ionizationpkw) | Tells you the ionization constant of water as pKw, when you know temperature and density. |
| [`ionizationPkwPt`](#ionizationpkwpt) | Tells you pKw of water, when you know pressure and temperature. |
| [`ionizationPkwSaturatedLiquid`](#ionizationpkwsaturatedliquid) | Tells you pKw of boiling liquid water, when you know the temperature. |
| [`neutralPh`](#neutralph) | Tells you the pH of neutral water, when you know pressure and temperature. |
| [`property`](#property) | Tells you one property of water, when you know two other properties. The properties are given by integer code. |
| [`propertyText`](#propertytext) | Tells you one property of water by name, when you know two other properties by name. Names are not case sensitive. |
| [`steamState`](#steamstate) | Gives all properties of water or steam at a pressure and a temperature, with the phase, in one record. |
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
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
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
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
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
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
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
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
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
| `t` | `number` | K | temperature | from 1073.15 to 2273.15 |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`).
- **Example:**

```js
const state = steam.f64.region5(1, 1500);
console.log(state.rho, state.h, state.w);
```

```text
1.4445391822517328 5218.862892769621 917.2346207958503
```

- **Method:** Evaluates the IF97 region 5 equation and its derivatives.

### `region5Ph`

- **In plain words:** Tells you the state of very hot steam, when you know its pressure and enthalpy. You need it when enthalpy is the known value.
- **Call:** `steam.f64.region5Ph(p, h)`. For single precision, use `steam.f32.region5Ph(...)`. TypeScript type: `region5Ph(p: number, h: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | more than 0 and at most 50 |
| `h` | `number` | kJ/kg | specific enthalpy | inside the region 5 range |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
- **Example:**

```js
const state = steam.f64.region5Ph(1, 5000);
console.log(state.rho, state.h, state.w);
```

```text
1.5308867225470673 5000 892.8097490785672
```

- **Method:** Solves the region 5 equation for the temperature that gives the enthalpy.

### `region5Ps`

- **In plain words:** Tells you the state of very hot steam, when you know its pressure and entropy. You need it when entropy is the known value.
- **Call:** `steam.f64.region5Ps(p, s)`. For single precision, use `steam.f32.region5Ps(...)`. TypeScript type: `region5Ps(p: number, s: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | more than 0 and at most 50 |
| `s` | `number` | kJ/(kg K) | specific entropy | inside the region 5 range |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
- **Example:**

```js
const state = steam.f64.region5Ps(1, 10);
console.log(state.rho, state.h, state.w);
```

```text
1.1298362073772987 6353.416648697999 1029.4694100248064
```

- **Method:** Solves the region 5 equation for the temperature that gives the entropy.

### `regionOf`

- **In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.
- **Call:** `steam.f64.regionOf(p, t)`. For single precision, use `steam.f32.regionOf(...)`. TypeScript type: `regionOf(p: number, t: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | more than 0 and at most 100 (at most 50 when `t` is above 1073.15) |
| `t` | `number` | K | temperature | from 273.15 to 2273.15 |

- **Result:** A `number`: the region code, 1 (liquid), 2 (steam), 3 (dense fluid) or 5 (high-temperature steam).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - In detail: an input is NaN, infinite or not more than 0, or an input is outside its range.
- **Example:**

```js
console.log(steam.f64.regionOf(3, 300));
```

```text
1
```

- **Method:** Compares the point with the saturation line, the B23 boundary and the temperature limits.

### `statePt`

- **In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.
- **Call:** `steam.f64.statePt(p, t)`. For single precision, use `steam.f32.statePt(...)`. TypeScript type: `statePt(p: number, t: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | more than 0 and at most 100 (at most 50 when `t` is above 1073.15) |
| `t` | `number` | K | temperature | from 273.15 to 2273.15 |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - In detail: an input is NaN, infinite or not more than 0, an input is outside its range, or the point is in region 3. Region 3 needs the density, so use `region3` for it.
- **Example:**

```js
const state = steam.f64.statePt(3, 300);
console.log(state.rho, state.h, state.w);
```

```text
997.8529400984821 115.33127302143839 1507.7392096690307
```

- **Method:** Finds the zone with `region_of`, then calls the function of that zone.

### `statePh`

- **In plain words:** Tells you the state of water, when you know its pressure and enthalpy. You do not need to know the zone first.
- **Call:** `steam.f64.statePh(p, h)`. For single precision, use `steam.f32.statePh(...)`. TypeScript type: `statePh(p: number, h: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | more than 0 and at most 100 |
| `h` | `number` | kJ/kg | specific enthalpy | inside the one-phase range |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
- **Example:**

```js
const state = steam.f64.statePh(3, 500);
console.log(state.rho, state.h, state.w);
```

```text
945.58903994612 499.99999999999983 1529.304831532956
```

- **Method:** Solves for the temperature that gives the enthalpy, then calls the function of that zone.

### `statePs`

- **In plain words:** Tells you the state of water, when you know its pressure and entropy. You do not need to know the zone first.
- **Call:** `steam.f64.statePs(p, s)`. For single precision, use `steam.f32.statePs(...)`. TypeScript type: `statePs(p: number, s: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | more than 0 and at most 100 |
| `s` | `number` | kJ/(kg K) | specific entropy | inside the one-phase range |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
- **Example:**

```js
const state = steam.f64.statePs(3, 6.5);
console.log(state.rho, state.h, state.w);
```

```text
12.599349011014267 2970.9184049545624 554.1673082614278
```

- **Method:** Solves for the temperature that gives the entropy, then calls the function of that zone.

### `saturatedLiquid`

- **In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.
- **Call:** `steam.f64.saturatedLiquid(t)`. For single precision, use `steam.f32.saturatedLiquid(...)`. TypeScript type: `saturatedLiquid(t: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `number` | K | temperature | from 273.15 to 623.15 |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - In detail: `t` is NaN, infinite or not more than 0, or `t` is outside its range.
- **Example:**

```js
const state = steam.f64.saturatedLiquid(373.15);
console.log(state.rho, state.h, state.w);
```

```text
958.3542772858905 419.09915499770307 1545.0922491938695
```

- **Method:** Finds the saturation pressure, then evaluates the liquid equation at that point.

### `saturatedVapor`

- **In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.
- **Call:** `steam.f64.saturatedVapor(t)`. For single precision, use `steam.f32.saturatedVapor(...)`. TypeScript type: `saturatedVapor(t: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `number` | K | temperature | from 273.15 to 623.15 |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - In detail: `t` is NaN, infinite or not more than 0, or `t` is outside its range.
- **Example:**

```js
const state = steam.f64.saturatedVapor(373.15);
console.log(state.rho, state.h, state.w);
```

```text
0.5981359925257038 2675.572029220834 472.2559492389438
```

- **Method:** Finds the saturation pressure, then evaluates the steam equation at that point.

### `saturatedLiquidRegion3`

- **In plain words:** Tells you the state of liquid water at its boiling point near the critical point, when you know the temperature. You need it above 623.15 K, where `saturated_liquid` stops.
- **Call:** `steam.f64.saturatedLiquidRegion3(t)`. For single precision, use `steam.f32.saturatedLiquidRegion3(...)`. TypeScript type: `saturatedLiquidRegion3(t: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `number` | K | temperature | from 623.15 to 647.0 |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
- **Example:**

```js
const state = steam.f64.saturatedLiquidRegion3(640);
console.log(state.rho, state.h, state.w);
```

```text
481.6121722124134 1841.9840368939047 409.348579990879
```

- **Method:** Evaluates the IF97 region 3 equation on the saturation line.

### `saturatedVaporRegion3`

- **In plain words:** Tells you the state of steam at its boiling point near the critical point, when you know the temperature. You need it above 623.15 K, where `saturated_vapor` stops.
- **Call:** `steam.f64.saturatedVaporRegion3(t)`. For single precision, use `steam.f32.saturatedVaporRegion3(...)`. TypeScript type: `saturatedVaporRegion3(t: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `number` | K | temperature | from 623.15 to 647.0 |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
- **Example:**

```js
const state = steam.f64.saturatedVaporRegion3(640);
console.log(state.rho, state.h, state.w);
```

```text
177.4012427499897 2394.416435090383 380.12789134309287
```

- **Method:** Evaluates the IF97 region 3 equation on the saturation line.

### `saturationPressure`

- **In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.
- **Call:** `steam.f64.saturationPressure(t)`. For single precision, use `steam.f32.saturationPressure(...)`. TypeScript type: `saturationPressure(t: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `number` | K | temperature | from 273.15 to 647.096 |

- **Result:** A `number` in MPa.
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - In detail: `t` is NaN, infinite or not more than 0, or `t` is outside its range.
- **Example:**

```js
console.log(steam.f64.saturationPressure(373.15));
```

```text
0.10141797792131028
```

- **Method:** Evaluates the IF97 saturation equation.

### `saturationTemperature`

- **In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.
- **Call:** `steam.f64.saturationTemperature(p)`. For single precision, use `steam.f32.saturationTemperature(...)`. TypeScript type: `saturationTemperature(p: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | from 0.000611212 to 22.064 |

- **Result:** A `number` in K.
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - In detail: `p` is NaN, infinite or not more than 0, or `p` is outside its range.
- **Example:**

```js
console.log(steam.f64.saturationTemperature(0.1));
```

```text
372.75591861133773
```

- **Method:** Solves the IF97 saturation equation for the temperature.

### `saturationPressureSlope`

- **In plain words:** Tells you how fast the boiling pressure grows with the temperature, when you know the temperature. You need it to estimate the boiling pressure at a nearby temperature.
- **Call:** `steam.f64.saturationPressureSlope(t)`. For single precision, use `steam.f32.saturationPressureSlope(...)`. TypeScript type: `saturationPressureSlope(t: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `number` | K | temperature | from 273.15 to 647.096 |

- **Result:** A `number` in MPa/K.
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
- **Example:**

```js
console.log(steam.f64.saturationPressureSlope(300));
```

```text
0.0002078838813416436
```

- **Method:** Evaluates the derivative of the IF97 saturation equation.

### `saturationTemperatureSlope`

- **In plain words:** Tells you how fast the boiling temperature grows with the pressure, when you know the pressure. You need it to estimate the boiling point at a nearby pressure.
- **Call:** `steam.f64.saturationTemperatureSlope(p)`. For single precision, use `steam.f32.saturationTemperatureSlope(...)`. TypeScript type: `saturationTemperatureSlope(p: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | from 0.000611212 to 22.064 |

- **Result:** A `number` in K/MPa.
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
- **Example:**

```js
console.log(steam.f64.saturationTemperatureSlope(1));
```

```text
43.4553897489188
```

- **Method:** Evaluates the derivative of the IF97 saturation equation, solved for the temperature.

### `vaporizationEnthalpy`

- **In plain words:** Tells you how much heat turns one kilogram of boiling water into steam, when you know the temperature. You need it to size a boiler or a condenser.
- **Call:** `steam.f64.vaporizationEnthalpy(t)`. For single precision, use `steam.f32.vaporizationEnthalpy(...)`. TypeScript type: `vaporizationEnthalpy(t: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `number` | K | temperature | from 273.15 to 623.15 |

- **Result:** A `number` in kJ/kg.
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
- **Example:**

```js
console.log(steam.f64.vaporizationEnthalpy(300));
```

```text
2437.3180174949193
```

- **Method:** Takes the difference of the saturated steam and saturated liquid enthalpies.

### `b23Pressure`

- **In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.
- **Call:** `steam.f64.b23Pressure(t)`. For single precision, use `steam.f32.b23Pressure(...)`. TypeScript type: `b23Pressure(t: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `number` | K | temperature | from 623.15 to 863.15 |

- **Result:** A `number` in MPa.
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite.
- **Example:**

```js
console.log(steam.f64.b23Pressure(623.15));
```

```text
16.529164252621626
```

- **Method:** Evaluates the IF97 B23 equation.

### `b23Temperature`

- **In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.
- **Call:** `steam.f64.b23Temperature(p)`. For single precision, use `steam.f32.b23Temperature(...)`. TypeScript type: `b23Temperature(p: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | from 16.5291643 to 100 |

- **Result:** A `number` in K.
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: `p` is NaN, infinite or not more than 0, `p` is outside its range, or the result is not finite.
- **Example:**

```js
console.log(steam.f64.b23Temperature(25));
```

```text
676.8104859069274
```

- **Method:** Evaluates the inverse of the IF97 B23 equation.

### `thermalCoefficientsPt`

- **In plain words:** Tells you three thermal coefficients of water or steam, when you know pressure and temperature. You need them for expansion and throttling.
- **Call:** `steam.f64.thermalCoefficientsPt(p, t)`. For single precision, use `steam.f32.thermalCoefficientsPt(...)`. TypeScript type: `thermalCoefficientsPt(p: number, t: number): ThermalCoefficients`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | more than 0 and at most 100 (at most 50 when `t` is above 1073.15) |
| `t` | `number` | K | temperature | from 273.15 to 2273.15 |

- **Result:** A frozen array `[alpha, kappa, mu]` of three numbers: the three thermal coefficients.
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
- **Example:**

```js
console.log(steam.f64.thermalCoefficientsPt(3, 300));
```

```text
[
  0.00027735453342661256,
  0.00044638212280219354,
  -0.22016860859688067
]
```

- **Method:** Finds the zone, then evaluates the derivatives of its equation.

### `region5ThermalCoefficients`

- **In plain words:** Tells you three thermal coefficients of very hot steam, when you know its pressure and temperature. You need them for expansion and throttling.
- **Call:** `steam.f64.region5ThermalCoefficients(p, t)`. For single precision, use `steam.f32.region5ThermalCoefficients(...)`. TypeScript type: `region5ThermalCoefficients(p: number, t: number): ThermalCoefficients`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | more than 0 and at most 50 |
| `t` | `number` | K | temperature | from 1073.15 to 2273.15 |

- **Result:** A frozen array `[alpha, kappa, mu]` of three numbers: the three thermal coefficients.
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
- **Example:**

```js
console.log(steam.f64.region5ThermalCoefficients(1, 1500));
```

```text
[ 0.0006684106555094392, 1.0000374569525432, 0.6917361265070612 ]
```

- **Method:** Evaluates the derivatives of the IF97 region 5 equation.

### `qualityPh`

- **In plain words:** Tells you the share of steam in a boiling mixture by mass, when you know pressure and enthalpy. You need it to see how wet steam is.
- **Call:** `steam.f64.qualityPh(p, h)`. For single precision, use `steam.f32.qualityPh(...)`. TypeScript type: `qualityPh(p: number, h: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | from 0.000611212 to 22.064 |
| `h` | `number` | kJ/kg | specific enthalpy | between the saturated liquid and the saturated steam |

- **Result:** A `number` in kg/kg, from 0 to 1.
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
- **Example:**

```js
console.log(steam.f64.qualityPh(1, 1500));
```

```text
0.3660165435324292
```

- **Method:** Compares the enthalpy with the saturated liquid and steam enthalpies.

### `qualityPs`

- **In plain words:** Tells you the share of steam in a boiling mixture by mass, when you know pressure and entropy. You need it to see how wet steam is.
- **Call:** `steam.f64.qualityPs(p, s)`. For single precision, use `steam.f32.qualityPs(...)`. TypeScript type: `qualityPs(p: number, s: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | from 0.000611212 to 22.064 |
| `s` | `number` | kJ/(kg K) | specific entropy | between the saturated liquid and the saturated steam |

- **Result:** A `number` in kg/kg, from 0 to 1.
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
- **Example:**

```js
console.log(steam.f64.qualityPs(1, 5));
```

```text
0.6435484059250011
```

- **Method:** Compares the entropy with the saturated liquid and steam entropies.

### `wetPropertiesPx`

- **In plain words:** Tells you the volume, energy, enthalpy and entropy of a boiling mixture, when you know pressure and steam share. You need it for wet steam.
- **Call:** `steam.f64.wetPropertiesPx(p, x)`. For single precision, use `steam.f32.wetPropertiesPx(...)`. TypeScript type: `wetPropertiesPx(p: number, x: number): WetProperties`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
| `x` | `number` | none | steam share by mass | no unit, from 0 to 1 |

- **Result:** A frozen array `[v, u, h, s]` of four numbers: volume (m³/kg), energy (kJ/kg), enthalpy (kJ/kg), entropy (kJ/(kg K)).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
- **Example:**

```js
console.log(steam.f64.wetPropertiesPx(1, 0.5));
```

```text
[
  0.09773805903639679,
  1672.1631319736398,
  1769.9011910100367,
  4.36170517362565
]
```

- **Method:** Mixes the saturated liquid and steam values by the steam share.

### `viscosity`

- **In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.
- **Call:** `steam.f64.viscosity(rho, t)`. For single precision, use `steam.f32.viscosity(...)`. TypeScript type: `viscosity(rho: number, t: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `number` | kg/m³ | density | 0 or more |
| `t` | `number` | K | temperature | from 273.15 to 1173.15 |

- **Result:** A `number` in Pa s.
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: `rho` is NaN, infinite or negative, `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite.
- **Example:**

```js
console.log(steam.f64.viscosity(1000, 300));
```

```text
0.0008531314524796113
```

- **Method:** Evaluates the IAPWS 2008 viscosity equation.

### `thermalConductivityBackground`

- **In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.
- **Call:** `steam.f64.thermalConductivityBackground(rho, t)`. For single precision, use `steam.f32.thermalConductivityBackground(...)`. TypeScript type: `thermalConductivityBackground(rho: number, t: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `number` | kg/m³ | density | 0 or more |
| `t` | `number` | K | temperature | from 273.15 to 1173.15 |

- **Result:** A `number` in W/(m K).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: `rho` is NaN, infinite or negative, `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite.
- **Example:**

```js
console.log(steam.f64.thermalConductivityBackground(1000, 300));
```

```text
0.6137847515076141
```

- **Method:** Evaluates the IAPWS conductivity equation without the critical enhancement.

### `surfaceTension`

- **In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.
- **Call:** `steam.f64.surfaceTension(t)`. For single precision, use `steam.f32.surfaceTension(...)`. TypeScript type: `surfaceTension(t: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `number` | K | temperature | from 273.15 to 647.096 |

- **Result:** A `number` in N/m.
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - In detail: `t` is NaN, infinite or not more than 0, or `t` is outside its range.
- **Example:**

```js
console.log(steam.f64.surfaceTension(300));
```

```text
0.07168596252716257
```

- **Method:** Evaluates the IAPWS surface tension equation.

### `dielectricConstant`

- **In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.
- **Call:** `steam.f64.dielectricConstant(t, rho)`. For single precision, use `steam.f32.dielectricConstant(...)`. TypeScript type: `dielectricConstant(t: number, rho: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `number` | K | temperature | from 238 to 873 |
| `rho` | `number` | kg/m³ | density | from 0 to 1300 |

- **Result:** A `number` without a unit (relative permittivity).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 (`rho`: negative). Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```js
console.log(steam.f64.dielectricConstant(298.15, 997));
```

```text
78.404533646841
```

- **Method:** Evaluates the IAPWS release on the static dielectric constant of water.

### `refractiveIndex`

- **In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum. You need the temperature, the density and the wavelength of the light.
- **Call:** `steam.f64.refractiveIndex(t, rho, wavelength)`. For single precision, use `steam.f32.refractiveIndex(...)`. TypeScript type: `refractiveIndex(t: number, rho: number, wavelength: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `number` | K | temperature | from 261.15 to 773.15 |
| `rho` | `number` | kg/m³ | density | from 0 to 1060 |
| `wavelength` | `number` | µm | wavelength of the light | from 0.2 to 1.1 |

- **Result:** A `number` without a unit.
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 (`rho`: negative). Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```js
console.log(steam.f64.refractiveIndex(298.15, 997, 0.589));
```

```text
1.332852036994769
```

- **Method:** Evaluates the IAPWS release on the refractive index of water and steam.

### `region2Metastable`

- **In plain words:** Tells you the state of steam that is cooler than its boiling point and has not yet formed drops, when you know pressure and temperature.
- **Call:** `steam.f64.region2Metastable(p, t)`. For single precision, use `steam.f32.region2Metastable(...)`. TypeScript type: `region2Metastable(p: number, t: number): State`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | MPa | pressure | from 0.000611657 to 10 |
| `t` | `number` | K | temperature | from the 5% moisture line to the saturation temperature at `p` |

- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```js
const state = steam.f64.region2Metastable(1, 450);
console.log(state.rho, state.h, state.w);
```

```text
5.194358883084776 2768.8111511169227 498.40810066232143
```

- **Method:** Evaluates the metastable steam equation of the IAPWS supplementary release.

### `thermalConductivityRhoT`

- **In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).
- **Call:** `steam.f64.thermalConductivityRhoT(rho, t)`. For single precision, use `steam.f32.thermalConductivityRhoT(...)`. TypeScript type: `thermalConductivityRhoT(rho: number, t: number): number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `number` | kg/m³ | density | 0 or more |
| `t` | `number` | K | temperature | from 623.15 to 863.15 |

- **Result:** A `number` in W/(m K).
- **Errors:** the function throws `SteamError`.
  - `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 (`rho`: negative). Give a finite number.
  - `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.
  - `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```js
console.log(steam.f64.thermalConductivityRhoT(222, 647.35));
```

```text
0.3668794110348154
```

- **Method:** Evaluates the IAPWS conductivity equation with the critical enhancement.

### `statePx`
- **In plain words:** Tells you the state of wet steam, when you know pressure and vapor fraction.
- **Call:** `steam.f64.statePx(p, x)`. For single precision, use `steam.f32.statePx(...)`. TypeScript type: `statePx(p: number, x: number): State`.
- **Inputs:** `p`: `number`; MPa; pressure; from the saturation pressure at 273.15 K to that at 623.15 K; `x`: `number`; vapor mass fraction; from 0 to 1
- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). A wet state has `cp`, `cv` and `w` as NaN.
- **Errors:** the function throws `SteamError`: `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 where it must be. Give a finite number.; `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.; `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**
```js
const s = steam.f64.statePx(1, 0.5);
console.log(s.t, s.h);
```
```text
453.03563239146666 1769.9011910100367
```
- **Method:** Calls the function `state_px` of the Rust crate. The section of this function in docs/pages/functions.md gives the method and the sources.

### `stateTx`
- **In plain words:** Tells you the state of wet steam, when you know temperature and vapor fraction.
- **Call:** `steam.f64.stateTx(t, x)`. For single precision, use `steam.f32.stateTx(...)`. TypeScript type: `stateTx(t: number, x: number): State`.
- **Inputs:** `t`: `number`; K; temperature; from 273.15 to 623.15; `x`: `number`; vapor mass fraction; from 0 to 1
- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). A wet state has `cp`, `cv` and `w` as NaN.
- **Errors:** the function throws `SteamError`: `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 where it must be. Give a finite number.; `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.; `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**
```js
console.log(steam.f64.stateTx(373.15, 1).p);
```
```text
0.10141797792131028
```
- **Method:** Calls the function `state_tx` of the Rust crate. The section of this function in docs/pages/functions.md gives the method and the sources.

### `stateTs`
- **In plain words:** Tells you the state, when you know temperature and entropy.
- **Call:** `steam.f64.stateTs(t, s)`. For single precision, use `steam.f32.stateTs(...)`. TypeScript type: `stateTs(t: number, s: number): State`.
- **Inputs:** `t`: `number`; K; temperature; from 273.15 to 2273.15; `s`: `number`; kJ/(kg K); entropy; finite
- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). A wet state has `cp`, `cv` and `w` as NaN.
- **Errors:** the function throws `SteamError`: `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 where it must be. Give a finite number.; `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.; `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**
```js
const a = steam.f64.region2(1, 700);
console.log(steam.f64.stateTs(a.t, a.s).p);
```
```text
1
```
- **Method:** Calls the function `state_ts` of the Rust crate. The section of this function in docs/pages/functions.md gives the method and the sources.

### `stateTv`
- **In plain words:** Tells you the state, when you know temperature and specific volume.
- **Call:** `steam.f64.stateTv(t, v)`. For single precision, use `steam.f32.stateTv(...)`. TypeScript type: `stateTv(t: number, v: number): State`.
- **Inputs:** `t`: `number`; K; temperature; from 273.15 to 2273.15; `v`: `number`; m³/kg; specific volume; more than 0
- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). A wet state has `cp`, `cv` and `w` as NaN.
- **Errors:** the function throws `SteamError`: `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 where it must be. Give a finite number.; `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.; `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**
```js
const a = steam.f64.region2(1, 700);
console.log(steam.f64.stateTv(a.t, a.v).p);
```
```text
1
```
- **Method:** Calls the function `state_tv` of the Rust crate. The section of this function in docs/pages/functions.md gives the method and the sources.

### `stateTrho`
- **In plain words:** Tells you the state, when you know temperature and density.
- **Call:** `steam.f64.stateTrho(t, rho)`. For single precision, use `steam.f32.stateTrho(...)`. TypeScript type: `stateTrho(t: number, rho: number): State`.
- **Inputs:** `t`: `number`; K; temperature; from 273.15 to 2273.15; `rho`: `number`; kg/m³; density; more than 0
- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). A wet state has `cp`, `cv` and `w` as NaN.
- **Errors:** the function throws `SteamError`: `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 where it must be. Give a finite number.; `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.; `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**
```js
const a = steam.f64.region2(1, 700);
console.log(steam.f64.stateTrho(a.t, a.rho).p);
```
```text
1
```
- **Method:** Calls the function `state_trho` of the Rust crate. The section of this function in docs/pages/functions.md gives the method and the sources.

### `statePv`
- **In plain words:** Tells you the state, when you know pressure and specific volume.
- **Call:** `steam.f64.statePv(p, v)`. For single precision, use `steam.f32.statePv(...)`. TypeScript type: `statePv(p: number, v: number): State`.
- **Inputs:** `p`: `number`; MPa; pressure; more than 0, at most 100; `v`: `number`; m³/kg; specific volume; more than 0
- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). A wet state has `cp`, `cv` and `w` as NaN.
- **Errors:** the function throws `SteamError`: `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 where it must be. Give a finite number.; `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.; `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**
```js
const a = steam.f64.region2(1, 700);
console.log(steam.f64.statePv(a.p, a.v).t);
```
```text
700
```
- **Method:** Calls the function `state_pv` of the Rust crate. The section of this function in docs/pages/functions.md gives the method and the sources.

### `stateHs`
- **In plain words:** Tells you the state, when you know enthalpy and entropy. Use it for a turbine or a compressor.
- **Call:** `steam.f64.stateHs(h, s)`. For single precision, use `steam.f32.stateHs(...)`. TypeScript type: `stateHs(h: number, s: number): State`.
- **Inputs:** `h`: `number`; kJ/kg; enthalpy; finite; `s`: `number`; kJ/(kg K); entropy; finite
- **Result:** A frozen `State` object with the number fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). A wet state has `cp`, `cv` and `w` as NaN.
- **Errors:** the function throws `SteamError`: `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 where it must be. Give a finite number.; `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.; `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**
```js
const a = steam.f64.region2(1, 700);
console.log(steam.f64.stateHs(a.h, a.s).p);
```
```text
1
```
- **Method:** Calls the function `state_hs` of the Rust crate. The section of this function in docs/pages/functions.md gives the method and the sources.

### `pressuresTs`
- **In plain words:** Tells you the pressures of the states that have one temperature and one entropy. Use it when `stateTs` says `ambiguous`.
- **Call:** `steam.f64.pressuresTs(t, s)`. For single precision, use `steam.f32.pressuresTs(...)`. TypeScript type: `pressuresTs(t: number, s: number): readonly [number, number]`.
- **Inputs:** `t`: `number`; K; temperature; from 273.15 to 2273.15; `s`: `number`; kJ/(kg K); entropy; finite
- **Result:** A frozen array `[p1, p2]` in MPa. `p2` is NaN when only one state has this entropy.
- **Errors:** the function throws `SteamError`: `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 where it must be. Give a finite number.; `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.; `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**
```js
const [p1, p2] = steam.f64.pressuresTs(275, steam.f64.region1(2, 275).s);
console.log(p1, p2);
```
```text
1.9999999999992064 18.88655275613995
```
- **Method:** Calls the function `pressures_ts` of the Rust crate. The section of this function in docs/pages/functions.md gives the method and the sources.

### `ionizationPkw`
- **In plain words:** Tells you the ionization constant of water as pKw, when you know temperature and density.
- **Call:** `steam.f64.ionizationPkw(t, rho)`. For single precision, use `steam.f32.ionizationPkw(...)`. TypeScript type: `ionizationPkw(t: number, rho: number): number`.
- **Inputs:** `t`: `number`; K; temperature; from 273.15 to 1273.15; `rho`: `number`; kg/m³; density; from 0 to 1690
- **Result:** A `number`, pKw with no unit.
- **Errors:** the function throws `SteamError`: `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 where it must be. Give a finite number.; `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.; `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**
```js
console.log(steam.f64.ionizationPkw(300, 1000));
```
```text
13.906672285187998
```
- **Method:** Calls the function `ionization_pkw` of the Rust crate. The section of this function in docs/pages/functions.md gives the method and the sources.

### `ionizationPkwPt`
- **In plain words:** Tells you pKw of water, when you know pressure and temperature.
- **Call:** `steam.f64.ionizationPkwPt(p, t)`. For single precision, use `steam.f32.ionizationPkwPt(...)`. TypeScript type: `ionizationPkwPt(p: number, t: number): number`.
- **Inputs:** `p`: `number`; MPa; pressure; more than 0, at most 1000; `t`: `number`; K; temperature; from 273.15 to 1273.15
- **Result:** A `number`, pKw with no unit.
- **Errors:** the function throws `SteamError`: `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 where it must be. Give a finite number.; `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.; `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**
```js
console.log(steam.f64.ionizationPkwPt(10, 400));
```
```text
11.85000961955274
```
- **Method:** Calls the function `ionization_pkw_pt` of the Rust crate. The section of this function in docs/pages/functions.md gives the method and the sources.

### `ionizationPkwSaturatedLiquid`
- **In plain words:** Tells you pKw of boiling liquid water, when you know the temperature.
- **Call:** `steam.f64.ionizationPkwSaturatedLiquid(t)`. For single precision, use `steam.f32.ionizationPkwSaturatedLiquid(...)`. TypeScript type: `ionizationPkwSaturatedLiquid(t: number): number`.
- **Inputs:** `t`: `number`; K; temperature; from 273.15 to 647.096
- **Result:** A `number`, pKw with no unit.
- **Errors:** the function throws `SteamError`: `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 where it must be. Give a finite number.; `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.; `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**
```js
console.log(steam.f64.ionizationPkwSaturatedLiquid(300));
```
```text
13.933992778033602
```
- **Method:** Calls the function `ionization_pkw_saturated_liquid` of the Rust crate. The section of this function in docs/pages/functions.md gives the method and the sources.

### `neutralPh`
- **In plain words:** Tells you the pH of neutral water, when you know pressure and temperature.
- **Call:** `steam.f64.neutralPh(p, t)`. For single precision, use `steam.f32.neutralPh(...)`. TypeScript type: `neutralPh(p: number, t: number): number`.
- **Inputs:** `p`: `number`; MPa; pressure; more than 0, at most 1000; `t`: `number`; K; temperature; from 273.15 to 1273.15
- **Result:** A `number`, pH with no unit.
- **Errors:** the function throws `SteamError`: `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 where it must be. Give a finite number.; `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.; `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**
```js
console.log(steam.f64.neutralPh(10, 400));
```
```text
5.92500480977637
```
- **Method:** Calls the function `neutral_ph` of the Rust crate. The section of this function in docs/pages/functions.md gives the method and the sources.

### `property`
- **In plain words:** Tells you one property of water, when you know two other properties. The properties are given by integer code.
- **Call:** `steam.f64.property(output, input1, value1, input2, value2)`. For single precision, use `steam.f32.property(...)`. TypeScript type: `property(output: number, input1: number, value1: number, input2: number, value2: number): number`.
- **Inputs:** `output`: `number`; code of the result; 0 temperature, 1 pressure, 2 enthalpy, 3 entropy, 4 volume, 5 density, 6 internal energy, 7 cp, 8 cv, 9 speed of sound, 10 quality, 11 viscosity, 12 thermal conductivity, 13 surface tension, 14 Prandtl number; `input1`: `number`; code of the first known property; as `output`; `value1`: `number`; unit of the property; value of the first known property; as the state function of the pair; `input2`: `number`; code of the second known property; as `output`; `value2`: `number`; unit of the property; value of the second known property; as the state function of the pair
- **Result:** A `number`: K, MPa, kJ/kg, kJ/(kg K), m³/kg, kg/m³ or m/s for the state properties; viscosity in Pa s, conductivity in W/(m K), surface tension in N/m; quality and Prandtl number have no unit.
- **Errors:** the function throws `SteamError`: `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 where it must be. Give a finite number.; `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.; `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**
```js
console.log(steam.f64.property(5, 1, 10, 0, 700));
```
```text
35.35069987497606
```
- **Method:** Calls the function `property` of the Rust crate. The section of this function in docs/pages/functions.md gives the method and the sources.

### `propertyText`
- **In plain words:** Tells you one property of water by name, when you know two other properties by name. Names are not case sensitive.
- **Call:** `steam.f64.propertyText(output, input1, value1, input2, value2)`. For single precision, use `steam.f32.propertyText(...)`. TypeScript type: `propertyText(output: string, input1: string, value1: number, input2: string, value2: number): number`.
- **Inputs:** `output`: `string`; name of the result; temperature, pressure, enthalpy, entropy, volume, density, internal_energy, cp, cv, speed_of_sound, quality, viscosity, thermal_conductivity, surface_tension, prandtl, or the letters T, P, H, S, D, U, Q, C, O, A, V, L, I; `input1`: `string`; name of the first known property; as `output`; `value1`: `number`; unit of the property; value of the first known property; as the state function of the pair; `input2`: `string`; name of the second known property; as `output`; `value2`: `number`; unit of the property; value of the second known property; as the state function of the pair
- **Result:** A `number`, as `property`.
- **Errors:** the function throws `SteamError`: `INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0 where it must be. Give a finite number.; `OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the inputs.; `NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**
```js
console.log(steam.f64.propertyText('D', 'P', 10, 'T', 700));
```
```text
35.35069987497606
```
- **Method:** Calls the function `propertyText` of the Rust crate. It reads the names of the properties as text and then calls `property`. The section of this function in docs/pages/functions.md gives the method and the sources.

### `steamState`

- **In plain words:** Gives the whole answer for a pressure and a temperature in one record: the phase, the region, the state, the saturation values, the viscosity and the thermal conductivity. You do not need to join small functions.
- **Call:** `steam.f64.steamState(p, t)` or `steam.f64.steamState({ p, t })`. For single precision, use `steam.f32.steamState(...)`. TypeScript type: `steamState(p: number, t: number): SteamState`.
- **Inputs:** `p`: `number`, MPa, more than 0 and at most 100; `t`: `number`, K, from 273.15 to 1173.15. Plain numbers only: a caller with measured inputs passes `{ value, stdDev }` to `statePt`, `saturationTemperature` and the other functions, because `steamState` refuses a measured input.
- **Result:** A frozen `SteamState` object: `phase` (`'liquid'`, `'vapor'` or `'supercritical'`), `region` (1, 2, 3 or 5), `state` (a `State` object), `saturationTemperature` (K), `saturationPressure` (MPa), `differenceToSaturation` (K; above 0 is superheat), `viscosity` (Pa s) and `thermalConductivity` (W/(m K)). A field that has no value at the point is `null`.
- **Errors:** the function throws `SteamError`. `INVALID_INPUT` (kind 1): an input is NaN or infinite. `OUT_OF_RANGE` (kind 2): an input is outside its limits, or the point is in region 3 below 647.096 K (it needs the density). `BAD_CALL`: an input is not a number. The `input` field names the argument.
- **Example:**
```js
const s = steam.f64.steamState(1, 300);
console.log(s.phase, s.region, s.state.rho, s.saturationTemperature);
```
```text
liquid 1 996.9603203422387 453.03563239146666
```
- **Method:** Calls `regionOf`, then the state function of the region, then the saturation, viscosity and conductivity functions; the module has no formula of its own.

## Errors

A failed call throws `SteamError`. It extends `Error` and has these fields:

- `status`: the number of the C status. It is the kind, plus 256 times (the position of the wrong argument + 1).
- `code`: the name of the kind, for example `invalid_input`.
- `input`: the name of the wrong argument.
- `reason`: a short text.

`STATUS` lists the kinds: `OK` 0, `INVALID_INPUT` 1, `OUT_OF_RANGE` 2, `NO_VALUE` 3, `NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6 and `BAD_CALL` 100.
`BAD_CALL` (`code` is `bad_call`) means an unknown name or a wrong count of arguments in `call`. No export runs.
A panic in the module is a `WebAssembly.RuntimeError`, not a `SteamError`.
Invalid module bytes make `load` reject with the native WebAssembly error.

## Number types

- All arguments and results are JavaScript numbers (64-bit floats).
- Units: MPa, K, kg/m³, kJ/kg and kJ/(kg K). `viscosity` gives Pa s. `surfaceTension` gives N/m.
- A state is an object with `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv` and `w`.
- `steam.f32` rounds each argument and each result to f32. The module calculates in f64.
- A module instance has one call buffer. Use one instance for each thread or caller.

Each function that takes real numbers has three more forms. The name of the function gets an ending:

- `F32`: each argument is rounded to single precision (`Math.fround`), and the result is single precision. A value above the range of `f32` is an error.
- `Ratio`: each real argument is a `bigint` or `{ num, den }` with `bigint` parts, also mixed. The library rounds the result to a number. No function here gives an exact result, so each result is the same as the plain result.
- `I64`: each real argument is a `bigint`.

A `bigint` outside the range of a 64-bit integer is an error. So is a `bigint` that a number cannot hold exactly (2^53 + 1 is one), and a denominator of 0. Only the real arguments change: the codes of `property` and `propertyText` stay as they are.

```js
const steam = await load();
steam.f64.saturationPressureF32(300);                     // 0.0035365894436836243
steam.f64.saturationPressureRatio({num: 600n, den: 2n});  // 0.003536589413013015
steam.f64.saturationPressureI64(300n);                    // 0.003536589413013015
steam.f64.saturationPressureI64(2n ** 53n + 1n);          // throws invalid_input
```

Functions with no such forms: the bulk functions (`bulk`, `statsMerge`) that take columns, and `thermalConductivity` of pressure and temperature, which the module has no plain function for (`thermalConductivityRhoT` has the forms). `steamState` has the forms with plain numbers only. The list is `docs/number-forms.tsv`.

## Accuracy

The module is the same code as the Rust crate and the C library. A test replays every row of the validation set (f64 and f32) through the module and compares the bits of each result with the native build. The largest difference is zero: the bits are equal.
The error of the formulas against high-precision reference values is in the [validation report](https://github.com/ricemath/ricemath-steam/blob/main/docs/validation-report.json). The report gives the largest error of each function.

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: b23_pressure_batch, b23_temperature_batch, saturation_pressure_batch, saturation_temperature_batch, batch_kernel, thermal_conductivity, thermal_conductivity_rho_t
Not in this language yet: `thermal_conductivity`.
Not in this language yet: `thermal_conductivity_rho_t`.

Not in this language: dielectric_constant, refractive_index

These electrical and optical functions are available through the Rust API. This binding does not expose them.

## Release notes

- **0.1.1 (2026-12-10 on npm):** first release of `@ricemath/steam`. It holds the WebAssembly module and the functions of this page.

The Rust crate had its first release (0.1.0) before the npm package, so no npm release has that number.
The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-steam/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-steam/issues).

## Technical notes

- The module `steam.wasm` is built from the crate `wasm/` over the C library. `steam.js` only moves values in and out of the module.
- The full binding description is in [docs/wasm.md](https://github.com/ricemath/ricemath-steam/blob/main/docs/wasm.md).
- The gate runs `wasm/tests/replay.mjs` (replay with equal bits), `wasm/tests/check-types.mjs` (types) and `wasm/tests/readme.mjs` (the examples of this page).

- **Method:** Calls the function `property_text` of the Rust crate. The section of this function in docs/pages/functions.md gives the method and the sources.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
