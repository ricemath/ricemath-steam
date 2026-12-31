import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/steam.js";
import { setEngine } from "../src/engine.ts";
import {
  function_count,
  function_id,
  function_shape,
  property,
  thermal_conductivity_rho_t,
} from "../src/functions.ts";
import { fields } from "./lib/fixtures.ts";

await test("Given the Excel record and dispatcher gaps, when coverage is checked, then each has an explicit mapping or technical reason", (): void => {
  const names = [
    "call_batch",
    "call_batch_stats",
    "stats_merge",
    "steam_state",
    "summary_merge",
    "thermal_conductivity",
    "thermal_conductivity_propagate",
    "thermal_conductivity_u",
  ];
  const coverage = readFileSync(
    new URL("../../docs/language-coverage.md", import.meta.url),
    "utf8",
  );
  for (const name of names) {
    const rows = coverage.split("\n").filter((row) => row.startsWith(`| excel | ${name} |`));
    assert.equal(rows.length, 1, name);
    assert.ok(!/later|not yet|to do/i.test(rows[0] ?? ""), name);
  }
});

await test("Given conductivity fixtures, when wasm coverage is checked, then density replay passes and pressure conductivity has no equivalent dispatcher", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_STEAM_WASM;
  assert.ok(wasm, "RICEMATH_STEAM_WASM must name the wasm module");
  const steam = await load(readFileSync(wasm));
  setEngine(steam);
  assert.ok(!steam.functionNames.includes("thermal_conductivity"));
  assert.ok(!steam.bulkNames.includes("thermal_conductivity"));
  let checked = 0;
  for (const [name, p = "", t = "", error = "", expected = "", tolerance = ""] of fields(
    new URL("../../tests/data/conductivity_critical.tsv", import.meta.url),
  )) {
    if (name === "thermal_conductivity" && error === "-" && Number(t) < 623.15) {
      assert.throws(
        () => property("thermal_conductivity", "p", Number(p), "t", Number(t)),
        /#VALUE!: t:/,
      );
    }
    if (name !== "thermal_conductivity_rho_t") continue;
    const invoke = (): number => thermal_conductivity_rho_t(Number(p), Number(t));
    if (error === "-") {
      assert.ok(
        Math.abs(invoke() - Number(expected)) <= Number(tolerance) * Math.abs(Number(expected)),
      );
    } else {
      const [kind, input = ""] = error.split(":");
      const code = kind === "InvalidInput" ? "#NUM!" : "#VALUE!";
      assert.throws(invoke, new RegExp(`${code}: ${input}:`));
    }
    checked++;
  }
  assert.ok(checked > 0);
});

await test("Given the bulk catalog, when worksheet helpers run, then ids and shapes match and invalid ids are refused", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_STEAM_WASM;
  assert.ok(wasm);
  const steam = await load(readFileSync(wasm));
  setEngine(steam);
  assert.equal(function_count(), steam.bulkNames.length);
  for (const [id, name] of steam.bulkNames.entries()) {
    assert.equal(function_id(name), id);
    const shape = steam.exports.rm_steam_wasm_bulk_shape(id);
    assert.deepEqual(function_shape(id), [[shape >> 8, shape & 255]]);
  }
  assert.equal(function_id("unknown function"), -4);
  for (const id of [-1, function_count(), 0.5, NaN, Infinity, 2 ** 32]) {
    assert.throws(() => function_shape(id), /#VALUE!/);
  }
  // Replay the catalog shapes for the scalar fixture calls, whose inputs are p/t or rho/t.
  for (const [name = ""] of fields(
    new URL("../../tests/data/conductivity_critical.tsv", import.meta.url),
  )) {
    if (name === "thermal_conductivity_rho_t") {
      assert.deepEqual(function_shape(function_id(name)), [[2, 1]]);
    }
  }
});
