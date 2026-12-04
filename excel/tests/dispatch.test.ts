import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, STATUS, SteamError } from "../../wasm/js/steam.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("Given no engine, when engine is read, then it throws", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});
const wasmPath = process.env.RICEMATH_STEAM_WASM;
assert.ok(wasmPath, "RICEMATH_STEAM_WASM must name the wasm module");
const steam = await load(await readFile(wasmPath));
setEngine(steam);

await test("Given wasm, when scalar functions run, then f64 bits match", (): void => {
  for (const t of [623.15, 700, 863.15]) {
    assert.equal(functions.b23_pressure(t), steam.f64.b23Pressure(t));
  }
  for (const p of [16.5291643, 30, 100]) {
    assert.equal(functions.b23_temperature(p), steam.f64.b23Temperature(p));
  }
  for (const rho of [0, 322, 1000]) {
    assert.equal(
      functions.thermal_conductivity_background(rho, 650),
      steam.f64.thermalConductivityBackground(rho, 650),
    );
  }
});
await test("Given region1, when called, then fields spill in documented order", (): void => {
  for (const [p, t] of [
    [3, 300],
    [100, 623.15],
  ] as const) {
    const s = steam.f64.region1(p, t);
    assert.deepEqual(functions.region1(p, t), [
      [s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w],
    ]);
  }
});
await test("Given invalid input, when called, then NUM names the input", (): void => {
  for (const t of [NaN, Infinity, -1]) {
    assert.throws((): number => functions.b23_pressure(t), /#NUM!.*t/);
  }
  assert.throws((): number => functions.b23_pressure(600), /#VALUE!.*t/);
});
await test("Given errors, when call maps them, then kinds and identity survive", (): void => {
  const plain = new Error("unchanged");
  assert.throws(
    (): never =>
      call((): never => {
        throw plain;
      }),
    (error: unknown): boolean => error === plain,
  );
  for (const [kind, expected] of [
    [STATUS.INVALID_INPUT, "#NUM!"],
    [STATUS.NO_VALUE, "#NUM!"],
    [STATUS.OUT_OF_RANGE, "#VALUE!"],
    [STATUS.PANIC, "#VALUE!"],
  ] as const) {
    assert.throws(
      (): never =>
        call((): never => {
          throw new SteamError(kind + 256, "test", "rho", "reason");
        }),
      (error: unknown): boolean =>
        error instanceof Error && error.message.includes(expected) && error.message.includes("rho"),
    );
  }
  const custom = { code: "", message: "" };
  setErrorFactory((code, message): object => Object.assign(custom, { code, message }));
  assert.throws(
    (): number => functions.b23_pressure(NaN),
    (error: unknown): boolean => error === custom && custom.code === "#NUM!",
  );
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
});
