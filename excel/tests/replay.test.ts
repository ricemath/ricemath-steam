import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/steam.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fields, list, numberOf, results } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_STEAM_RESULTS;
assert.ok(path, "RICEMATH_STEAM_RESULTS must name the native results file");
const wasm = process.env.RICEMATH_STEAM_WASM;
assert.ok(wasm, "RICEMATH_STEAM_WASM must name the wasm module");
const steam = await load(readFileSync(wasm));
setEngine(steam);
setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
const bound: Record<string, ((...args: number[]) => number | number[][]) | undefined> = functions;
const snake = (member: string): string => member.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);
const rows = results(path);

await test("Given wrapper members, when bindings are checked, then each member has a custom function", (): void => {
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const member of Object.keys(steam.f64).filter((name) => name !== "call")) {
    const name = snake(member);
    assert.equal(typeof bound[name], "function", `missing custom function for ${member}`);
    assert.equal(source.split(`@customfunction ${name.toUpperCase()}\n`).length, 2, member);
    assert.ok(
      rows.some((row) => steam.functionNames[Number(row[2])] === name),
      `no replay for ${member}`,
    );
  }
});

await test("Given native results, when Excel functions replay every f64 R line, then bits and mapped errors match", (): void => {
  let replayed = 0;
  const missing = new Map<string, number>();
  for (const row of rows) {
    const [, , id, label = "", args = "-", expected = "-", status = "0", field = "-"] = row;
    const name = steam.functionNames[Number(id)];
    assert.ok(name, `unknown function ${String(id)}`);
    const fn = bound[name];
    if (!fn) {
      missing.set(name, (missing.get(name) ?? 0) + 1);
      continue;
    }
    const invoke = (): number | number[][] => fn(...list(args).map(numberOf));
    if (Number(status) === 0) {
      const value = invoke();
      const flat = typeof value === "number" ? [value] : value[0];
      assert.ok(flat);
      if (typeof value !== "number") assert.equal(value.length, 1, label);
      assert.deepEqual(flat.map(bits), list(expected), `${label} ${name}`);
    } else {
      const code = [1, 3].includes(Number(status) % 256) ? "#NUM!" : "#VALUE!";
      assert.throws(
        invoke,
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(`${code}: `) &&
          (field === "-" || error.message.includes(`${field}:`)),
        `${label} ${name}`,
      );
    }
    replayed++;
  }
  console.log(
    `Excel replay: ${String(replayed)} f64 R lines; unbound: ${JSON.stringify([...missing])}`,
  );
  assert.equal(replayed, rows.length);
});

await test("Given fixture files, when replay labels are checked, then every source row is represented", (): void => {
  const files = [
    "values",
    "region3_pt",
    "region5_coefficients",
    "region5_inverse",
    "saturation_region3",
    "saturation_slope",
    "state_ph",
    "thermal_coefficients",
    "wet_steam",
  ];
  for (const file of files) {
    const folder = file === "values" ? "fixtures" : "data";
    const fixture = fields(new URL(`../../tests/${folder}/${file}.tsv`, import.meta.url));
    const labels = new Set(
      rows
        .filter((row) => row[3]?.startsWith(`${file}:`))
        .map((row) => Number(row[3]?.split(":")[1]?.split(".")[0])),
    );
    const text = readFileSync(
      new URL(`../../tests/${folder}/${file}.tsv`, import.meta.url),
      "utf8",
    ).split("\n");
    assert.equal(labels.size, fixture.filter((row) => row[0] !== "function").length, file);
    for (const line of labels) assert.ok(text[line - 1] && !text[line - 1]?.startsWith("#"), file);
  }
  assert.deepEqual(list("-"), []);
  assert.equal(bits(numberOf("8000000000000000")), "8000000000000000");
});
