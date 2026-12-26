# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-steam-wasm`, not published) builds a WebAssembly
module with a plain C ABI: no wasm-bindgen and no import. It uses the code and the detail struct
of the C library `capi/`. The host writes an argument list of f64 into the module memory, calls
one numbered export, and reads a result list of f64. The f32 form rounds each argument to f32.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Module `wasm/` with the calls of 30 functions, and this document | done |
| 2 | JavaScript wrapper | done |
| 3 | Gate step with the types check and the fixture replay | done |
| 4 | Document and example | done |

## Install from npm

```sh
npm install @ricemath/steam
```

The package needs Node 22 or later.
The npm page is https://www.npmjs.com/package/@ricemath/steam

## Build

The target is an owner step: `rustup target add wasm32-unknown-unknown`. Then, from the repository root:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-steam-wasm
```

The module is `target/wasm32-unknown-unknown/release/ricemath_steam_wasm.wasm`.

## Use from Node

Read the `.wasm` file, pass the bytes to `load` from `wasm/js/steam.js`, and call the members of
`m.f64` or `m.f32`. See the code under `## JavaScript wrapper` and the `## Example` below.

## Rules

- One instance per thread (or per caller): an instance has one mutable call buffer.
- The module has no import; `load` needs none.
- `m.f32` rounds each argument to f32 and the result to f32; `m.f64` does not.
- An argument list of more than 16777216 values is refused with status 100 (`bad_call`).
- A panic in the module is a `WebAssembly.RuntimeError`, not a `SteamError`.
- The npm package `@ricemath/steam` (`npm install @ricemath/steam`) holds `steam.wasm`; `load()` with no
  argument reads it. `wasm/build-npm.sh` builds the module and copies it and the licence files into
  `wasm/js/` (git-ignored). `.github/workflows/npm.yml` publishes on a tag `npm-v*` with npm trusted
  publishing (OIDC, no token secret). `node --test wasm/tests/package.mjs` packs, installs and checks it.

## Example

`wasm/js/example.mjs` loads the module and prints typical members and one error. Run it with
`node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_steam_wasm.wasm`. The gate runs it and
compares the output with the block below.

<!-- expected output of wasm/js/example.mjs -->
```text
version 0.1.2
region1(3, 300).h = 115.33127302143839
region2(1, 450).cp = 2.8087576491233626
saturationPressure(300) = 0.003536589413013015
b23Pressure(623.15) = 16.529164252621626
surfaceTension(300) f32 = 0.07168596237897873
error 257 invalid_input p must be finite and greater than 0
```

## Module ABI

Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-steam-wasm`.
An address is a `u32` offset in the module memory.

Exports:

| Export | Meaning |
| --- | --- |
| `rm_steam_wasm_args(count) -> u32` | Sets the argument list to `count` zero values and returns its address; 0 if `count` is above 16777216. The address is valid until the next call of this export. |
| `rm_steam_wasm_call(function) -> i32` | Runs a function in f64 and returns the status. |
| `rm_steam_wasm_call_f32(function) -> i32` | The same, with each argument rounded to f32. |
| `rm_steam_wasm_result_ptr() -> u32` | Address of the result list (f64 values). |
| `rm_steam_wasm_result_len() -> u32` | Number of values of the result list. |
| `rm_steam_wasm_error_ptr() -> u32` | Address of the detail struct of the last call. |
| `rm_steam_wasm_function_count() -> u32` | Number of functions (30). |
| `rm_steam_wasm_function_name(function) -> u32` | Address of the zero-ended name; 0 for an unknown number. |
| `rm_steam_wasm_status_name(status) -> u32` | Address of the zero-ended name of the kind of a status. |
| `rm_steam_wasm_version() -> u32` | Address of the zero-ended library version. |

Call order: `args(count)`, write the `count` values at the returned address, `call` or `call_f32`,
then read `result_len` values at `result_ptr`. A call that fails leaves the result list empty. Call
`result_ptr` after the call: the address can change. The module has one state per thread.

Record layout: the detail struct is `RmSteamErrorDetail` of `capi/` (see `docs/c-api.md`): `code`
(i32), `set` (u32), `expected`, `found`, `index` (u64), `expected_value`, `found_value` (f64),
`field` (32 bytes) and `reason` (128 bytes). A state result has 10 values in the order
`p, t, rho, v, u, h, s, cp, cv, w`.

Status codes: 0 is success. A core error has the C code of `capi/`: `kind + 256 * (k + 1)`, with `k`
the 0-based position of the named argument, or `kind` alone. 100 (`bad_call`,
`RM_STEAM_WASM_BAD_CALL`) is a wrong argument count, an unknown function number or an argument list
above 16777216 values.

Function numbers (the index of `FUNCTION_NAMES`). The module has 30 functions; the numbers follow
the list of the task row, because the C library has fewer exports. Arguments are in the order shown.

| No | Function | Arguments | Result |
| --- | --- | --- | --- |
| 0 | `b23_pressure` | t | 1 value |
| 1 | `b23_temperature` | p | 1 value |
| 2 | `thermal_conductivity_background` | rho, t | 1 value |
| 3 | `region1` | p, t | state (10) |
| 4 | `region2` | p, t | state (10) |
| 5 | `saturation_pressure` | t | 1 value |
| 6 | `saturation_pressure_slope` | t | 1 value |
| 7 | `saturation_temperature_slope` | p | 1 value |
| 8 | `vaporization_enthalpy` | t | 1 value |
| 9 | `saturation_temperature` | p | 1 value |
| 10 | `region3` | rho, t | state (10) |
| 11 | `region3_pt` | p, t | state (10) |
| 12 | `saturated_liquid_region3` | t | state (10) |
| 13 | `saturated_vapor_region3` | t | state (10) |
| 14 | `region5` | p, t | state (10) |
| 15 | `region5_thermal_coefficients` | p, t | 3 values |
| 16 | `region5_ph` | p, h | state (10) |
| 17 | `region5_ps` | p, s | state (10) |
| 18 | `region_of` | p, t | region code (1 value) |
| 19 | `state_pt` | p, t | state (10) |
| 20 | `saturated_liquid` | t | state (10) |
| 21 | `saturated_vapor` | t | state (10) |
| 22 | `state_ph` | p, h | state (10) |
| 23 | `state_ps` | p, s | state (10) |
| 24 | `thermal_coefficients_pt` | p, t | 3 values |
| 25 | `quality_ph` | p, h | 1 value |
| 26 | `quality_ps` | p, s | 1 value |
| 27 | `wet_properties_px` | p, x | 4 values |
| 28 | `surface_tension` | t | 1 value |
| 29 | `viscosity` | rho, t | 1 value |

## Units

The module uses the units of IF97 (MPa and kJ, not Pa and J), the same as the Rust crate and the C library.

Arguments:

| Argument | Unit |
| --- | --- |
| `p` | pressure in MPa |
| `t` | temperature in K |
| `rho` | density in kg/m^3 |
| `h` | specific enthalpy in kJ/kg |
| `s` | specific entropy in kJ/(kg K) |
| `x` | vapor quality, unitless mass fraction from 0 to 1 |

Results:

| Result | Unit |
| --- | --- |
| state (10) | `p` MPa, `t` K, `rho` kg/m^3, `v` m^3/kg, `u` kJ/kg, `h` kJ/kg, `s` kJ/(kg K), `cp` kJ/(kg K), `cv` kJ/(kg K), `w` m/s |
| `b23_pressure`, `saturation_pressure` | MPa |
| `b23_temperature`, `saturation_temperature` | K |
| `saturation_pressure_slope` | MPa/K |
| `saturation_temperature_slope` | K/MPa |
| `vaporization_enthalpy` | kJ/kg |
| `region5_thermal_coefficients`, `thermal_coefficients_pt` (3 values) | isobaric expansion 1/K, isothermal compressibility 1/MPa, Joule-Thomson coefficient K/MPa |
| `quality_ph`, `quality_ps` | unitless vapor mass fraction from 0 to 1 |
| `wet_properties_px` (4 values) | `v` m^3/kg, `u` kJ/kg, `h` kJ/kg, `s` kJ/(kg K) |
| `region_of` | region code, unitless |
| `surface_tension` | N/m |
| `viscosity` | Pa s |
| `thermal_conductivity_background` | W/(m K) |

## JavaScript wrapper

`wasm/js/steam.js` is an ES module for Node 22 and browsers. It exports frozen `STATUS`
(the C status kinds and `BAD_CALL: 100`), `SteamError`, and async `load(source)`.
There are no static imports and no dependencies; only `load()` with no argument reads the packaged
`steam.wasm` (Node: `node:fs/promises`, browser: `fetch`). The npm package is
`@ricemath/steam`; `steam.d.ts` supplies hand-written declarations and type-only exports
`State`, `ThermalCoefficients`, `WetProperties`, `Result`, `Functions`, `SteamExports`, `Steam`.

`source` is an `ArrayBuffer`, a typed-array view (its offset and length are respected),
a `DataView`, or a compiled `WebAssembly.Module`; with no `source`, `load` reads the packaged
`steam.wasm` next to `steam.js`.
The returned object has exactly `version`, `exports` (raw module exports), `functionNames`,
`f64` and `f32`. Each precision has `call(name, args)` using the module's snake_case name,
and the members below. Function numbers are looked up in `functionNames`, read from the module.
All numeric results come from the module. f32 results are JavaScript numbers rounded by the core.

| Member | Module function | Arguments |
| --- | --- | --- |
| `b23Pressure` | `b23_pressure` | t |
| `b23Temperature` | `b23_temperature` | p |
| `thermalConductivityBackground` | `thermal_conductivity_background` | rho, t |
| `region1` | `region1` | p, t |
| `region2` | `region2` | p, t |
| `saturationPressure` | `saturation_pressure` | t |
| `saturationPressureSlope` | `saturation_pressure_slope` | t |
| `saturationTemperatureSlope` | `saturation_temperature_slope` | p |
| `vaporizationEnthalpy` | `vaporization_enthalpy` | t |
| `saturationTemperature` | `saturation_temperature` | p |
| `region3` | `region3` | rho, t |
| `region3Pt` | `region3_pt` | p, t |
| `saturatedLiquidRegion3` | `saturated_liquid_region3` | t |
| `saturatedVaporRegion3` | `saturated_vapor_region3` | t |
| `region5` | `region5` | p, t |
| `region5ThermalCoefficients` | `region5_thermal_coefficients` | p, t |
| `region5Ph` | `region5_ph` | p, h |
| `region5Ps` | `region5_ps` | p, s |
| `regionOf` | `region_of` | p, t |
| `statePt` | `state_pt` | p, t |
| `saturatedLiquid` | `saturated_liquid` | t |
| `saturatedVapor` | `saturated_vapor` | t |
| `statePh` | `state_ph` | p, h |
| `statePs` | `state_ps` | p, s |
| `thermalCoefficientsPt` | `thermal_coefficients_pt` | p, t |
| `qualityPh` | `quality_ph` | p, h |
| `qualityPs` | `quality_ps` | p, s |
| `wetPropertiesPx` | `wet_properties_px` | p, x |
| `surfaceTension` | `surface_tension` | t |
| `viscosity` | `viscosity` | rho, t |

State results are frozen objects with Rust fields `p, t, rho, v, u, h, s, cp, cv, w`.
Thermal coefficients are frozen arrays `[alpha, kappa, mu]`; wet properties are frozen
arrays `[v, u, h, s]`, matching the Rust arrays. Scalars and region codes are numbers.
Each call creates memory views after the export calls, so memory growth does not invalidate them.
Results are copied and survive subsequent calls. A module instance has one mutable call buffer;
use separate instances for independent callers and avoid interleaving raw ABI calls with wrapper calls.

`SteamError` extends `Error`. Its `status` is the full numeric C status (including argument
position), `code` is the module's status name, `input` is the detail's field, and `reason`
is the detail's reason. Unknown names throw `status: 100`, `code: "bad_call"`, without calling
an export. Wrong counts also throw status 100. Invalid module bytes reject `load` with the
native WebAssembly error.

```js
// The application supplies bytes, for example from a local file or a bundled asset.
import {load, SteamError} from './wasm/js/steam.js';
const m = await load(bytes);
console.log(m.f64.region1(3, 300).h);
console.log(m.f32.saturationPressure(300));
try { m.f64.region1(-1, 300); }
catch (error) {
  if (error instanceof SteamError) console.log(error.status, error.code, error.input);
  else throw error;
}
```

From the repository root, build with the command above, then run this Node check (under one minute).
It proves named results, error details, and exact declaration/member parity without fixture literals:

```sh
node --input-type=module <<'JS'
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import {load, SteamError, STATUS} from './wasm/js/steam.js';
const bytes = readFileSync('target/wasm32-unknown-unknown/release/ricemath_steam_wasm.wasm');
const m = await load(bytes);
console.log(m.f64.region1(3, 300).h, m.f32.saturationPressure(300));
for (const p of [m.f64, m.f32]) {
  assert.throws(() => p.region1(-1, 300), e => e instanceof SteamError &&
    e.status === 257 && e.code === 'invalid_input' && e.input === 'p' && !!e.reason);
  assert.throws(() => p.call('unknown', []), e => e instanceof SteamError &&
    e.status === STATUS.BAD_CALL && e.code === 'bad_call');
}
const d = readFileSync('wasm/js/steam.d.ts', 'utf8');
const body = d.match(/export interface Functions \{([^}]+)\}/)[1];
const names = [...body.matchAll(/^  (\w+)\(/gm)].map(x => x[1]);
assert.deepEqual(names.sort(), Object.keys(m.f64).sort());
console.log('errors and declaration parity: PASS');
JS
```

### Bulk call for a whole column

`steam.bulk(name, ...columns)` runs one of the 45 functions of the bulk table on a whole `Float64Array`
with one call into the module (`rm_steam_wasm_bulk_call`, which makes one call of the C library bulk
call). An input of one element is used for every row. It returns `{outputs, status}`: one `Float64Array`
for each result and an `Int32Array` with one code for each row (0, 1 invalid_input, 2 out_of_range,
3 no_value). A bad row has NaN results. `steam.bulkNames` lists the names. A call error throws a
`SteamError` with status 100. The module counts calculation calls: `rm_steam_wasm_calculation_calls()`.
Statistics: an options object after the columns, `steam.bulk(name, t, {summary: true, limits: [1e5],
histogram: [0, 2e7, 8], groups: ids, values: false})`, asks the module for the statistics of one result
column (`column`, 0 is the first; `firstRow` is the file row of row 0). The module makes them in the same
call (`rm_steam_wasm_bulk_call_stats`, which calls `rm_steam_call_batch_stats`); `result.statistics` has
the named fields `summary` (`count`, `failed`, `mean`, `variance`, `stdDev`, `min`, `max`; `null` when not
defined), `limits`, `histogram`, `groups` and the method `merge`. `steam.statsMerge(a, b)` or
`a.merge(b)` joins two results of equal shape. An unknown key in the options object throws a `bad_call`
error. A call with no options object does not change.

See [docs/guide/bulk-data.md](guide/bulk-data.md).

## Tests and proof of equal bits

The gate step `WebAssembly: module builds; types check and fixture replay under Node, same bits as the
native build` runs after the C library steps. It is SKIPPED, with a line that starts with `SKIPPED:`,
when `node` or the target `wasm32-unknown-unknown` is missing. Otherwise it:

1. builds the module and copies it to `target/wasm/steam.wasm`;
2. runs `wasm/tests/check-types.mjs`: the value exports of `steam.js` equal the names that the module
   exports at run time (no `export {` and no `export default`), each has a declaration in `steam.d.ts`
   and back, `Functions` equals `Object.keys(m.f64)`, and `package.json` has no `private` key, `publishConfig.access` `public`, and no dependency.
   It prints a line that starts with `types check:`;
3. writes `target/wasm/fixture_results.tsv` with the native example `wasm/examples/fixture_results.rs`.
   The example calls `call` for every row of the fixture files of `tests/fixtures/` and `tests/data/`
   (f64 and f32), and prints one `R` line per row (type, function number, case, arguments and results
   as 16 hex digits of `to_bits`, status, detail field) and the last line `END <count>`;
4. runs `wasm/tests/replay.mjs`: it checks that the module has no import, calls each `R` line through
   `call`, and compares the status, the bits (NaN by bits) and the detail field. It exits 1 for a
   difference (at most 20 are printed), for a count that differs from `END` and for a function number
   without a line. It prints `wasm replay: <n> fixture rows with equal bits`.

A result that differs only in WebAssembly is a defect of `wasm/src/lib.rs` or `wasm/js/steam.js`; no
fixture changes for it.
