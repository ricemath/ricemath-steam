# @ricemath/steam

This package calculates the properties of water and steam with the IAPWS-IF97 formulation.
Every number comes from the packaged `steam.wasm` file.
The file `steam.js` only moves values in and out of the module and has no dependency.

## Install

```sh
npm install @ricemath/steam
```

The package needs Node 22 or later.
The package is an ES module only.

## Example (Node)

```js
import {load} from '@ricemath/steam';

const steam = await load();
console.log(steam.f64.region1(3, 300).h);
console.log(steam.f64.saturationPressure(300));
console.log(steam.f64.b23Pressure(623.15));
// Output:
// 115.33127302143839
// 0.003536589413013015
// 16.529164252621626
```

## Example (browser)

Call `load()` with no argument.
It finds `steam.wasm` next to `steam.js`.
Node reads the file. A browser fetches it.
A bundler can move the file.
Then read the bytes yourself and pass them to `load`.
You can also pass a compiled `WebAssembly.Module`.

```js
import {load} from '@ricemath/steam';

const bytes = await (await fetch('/assets/steam.wasm')).arrayBuffer();
const steam = await load(bytes);
// Or: const steam = await load(await WebAssembly.compileStreaming(fetch('/assets/steam.wasm')));
```

`load` accepts an `ArrayBuffer`, a typed-array view or a `WebAssembly.Module`.

## Functions

The object `steam.f64` gives each function in f64.
The object `steam.f32` gives the same functions with f32 rounding.

| Function | Meaning |
| --- | --- |
| `region1(p, t)`, `region2(p, t)`, `region5(p, t)` | State in region 1, 2 or 5. |
| `region3(rho, t)`, `region3Pt(p, t)` | State in region 3. |
| `saturatedLiquidRegion3(t)`, `saturatedVaporRegion3(t)` | Saturated state in region 3. |
| `statePt(p, t)`, `statePh(p, h)`, `statePs(p, s)` | State in any region. |
| `saturatedLiquid(t)`, `saturatedVapor(t)` | Saturated liquid or vapor state. |
| `region5Ph(p, h)`, `region5Ps(p, s)` | State in region 5 from (p, h) or (p, s). |
| `regionOf(p, t)` | Region code of a point. |
| `b23Pressure(t)`, `b23Temperature(p)` | Boundary line between region 2 and region 3. |
| `saturationPressure(t)`, `saturationTemperature(p)` | Saturation line. |
| `saturationPressureSlope(t)`, `saturationTemperatureSlope(p)` | Slope of the saturation line. |
| `vaporizationEnthalpy(t)` | Enthalpy of vaporization. |
| `region5ThermalCoefficients(p, t)`, `thermalCoefficientsPt(p, t)` | Three thermal coefficients. |
| `qualityPh(p, h)`, `qualityPs(p, s)` | Vapor quality. |
| `wetPropertiesPx(p, x)` | `v`, `u`, `h` and `s` of wet steam. |
| `surfaceTension(t)` | Surface tension. |
| `viscosity(rho, t)` | Dynamic viscosity. |
| `thermalConductivityBackground(rho, t)` | Background part of the thermal conductivity. |
| `call(name, args)` | Call a function by name with a list of numbers. |

A state is an object with `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv` and `w`.
The object `steam` also has `version`, `functionNames` and `exports`.

## Errors

A failed call throws `SteamError`.
It has the fields `status`, `code`, `input` and `reason`.
The object `STATUS` lists the status numbers: `OK` 0, `INVALID_INPUT` 1, `OUT_OF_RANGE` 2, `NO_VALUE` 3,
`NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6 and `BAD_CALL` 100.
A panic in the module is a `WebAssembly.RuntimeError`, not a `SteamError`.

```js
import {load, SteamError} from '@ricemath/steam';

const steam = await load();
try {
  steam.f64.region1(-1, 300);
} catch (e) {
  if (e instanceof SteamError) console.log(e.code, e.input, e.reason);
}
```

## Numbers and accuracy

All arguments and results are JavaScript numbers.
The units are those of IF97: MPa, K, kg/m^3, kJ/kg and kJ/(kg K).
`viscosity` gives Pa s. `surfaceTension` gives N/m.
The module is the same code as the Rust crate and the C library.
`steam.f32` rounds each argument and each result to f32.
Use one instance for each thread.

## Documentation

The full document is at https://github.com/ricemath/ricemath-steam/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
