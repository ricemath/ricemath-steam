import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { load } from "../../wasm/js/steam.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as measured from "../src/functions_u.ts";
import { fields } from "./lib/fixtures.ts";

const wasmPath = process.env.RICEMATH_STEAM_WASM;
assert.ok(wasmPath, "RICEMATH_STEAM_WASM must name the wasm module");
setEngine(await load(await readFile(wasmPath)));

const isError = (x: unknown): boolean => x instanceof Error;
type Row = (number | Error | string)[];
type Plain = Record<string, (...a: number[]) => unknown>;
type Measured = Record<string, (...a: number[]) => Row[]>;
const uncertain = measured as unknown as Measured;
const names: Record<string, string> = {
  conductivity_background: "thermal_conductivity_background",
};
const table = fields(
  fileURLToPath(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url)),
);

await test("Given the reference table, when the _U functions run, then value and std_dev agree", (): void => {
  let checked = 0;
  for (const [name = "", inputs = "", index = "0", value = "", ...gradient] of table) {
    const fn = uncertain[`${names[name] ?? name}_u`];
    assert.ok(fn, `${name}_u exists`);
    const x = inputs.split(",").map(Number);
    const u = x.map((v): number => 1e-9 * Math.abs(v));
    const row = fn(...x, ...u)[Number(index)];
    assert.ok(row, `${name} output ${index}`);
    const expected = Math.sqrt(
      gradient.reduce((sum, g, i): number => sum + (Number(g) * (u[i] ?? 0)) ** 2, 0),
    );
    assert.ok(
      Math.abs(Number(row[0]) - Number(value)) <= 1e-9 * Math.abs(Number(value)),
      `${name} value`,
    );
    assert.ok(Math.abs(Number(row[1]) - expected) <= 1e-6 * expected + 1e-15, `${name} std_dev`);
    assert.match(String(row[2]), /^(near_limit: .*)?$/);
    checked++;
  }
  assert.ok(checked > 300);
});
await test("Given exact inputs, when called, then std_dev is 0 and an empty cell counts as 0", (): void => {
  const exact = measured.state_pt_u(10, 500, 0, 0)[0] ?? [];
  assert.equal(exact[1], 0);
  assert.equal(exact[0], 10);
  const empty = measured.saturation_pressure_u(373.15, null as unknown as number)[0] ?? [];
  assert.equal(empty[1], 0);
  assert.equal(empty[0], plain.saturation_pressure(373.15));
});
await test("Given a state, when called, then it has one row per output and plain bits", (): void => {
  const rows = measured.state_pt_u(10, 500, 0.1, 1);
  const state = plain.state_pt(10, 500)[0] ?? [];
  assert.equal(rows.length, 10);
  for (const [k, row] of rows.entries()) assert.equal(row[0], state[k]);
  assert.equal(measured.wet_properties_px_u(1, 0.5, 0.01, 0.01).length, 4);
  assert.equal(measured.thermal_coefficients_pt_u(10, 500, 0.1, 1).length, 3);
});
await test("Given a nominal point near a limit, when called, then the note names the input", (): void => {
  const row = measured.saturation_pressure_u(273.17, 0.1)[0];
  assert.match(String(row?.[2]), /^near_limit: t /);
  assert.equal(row?.[0], plain.saturation_pressure(273.17));
});
await test("Given a jump, when called, then the output is #N/A with its reason", (): void => {
  const rows = measured.state_pt_u(10, 1073.15, 0, 0.5);
  const h = rows[5] ?? [];
  assert.ok(isError(h[0]) && isError(h[1]));
  assert.match(String(h[2]), /jump/);
  assert.equal(typeof rows[0]?.[0], "number");
});
await test("Given a bad std_dev or value, when called, then the error names the input", (): void => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws((): unknown => measured.saturation_pressure_u(300, bad), /t.*std_dev/);
  }
  assert.throws((): unknown => measured.saturation_pressure_u(-1, 1), /#NUM!.*t/);
  assert.throws((): unknown => (plain as unknown as Plain).saturation_pressure(-1), /#NUM!/);
});
