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
const bound: Record<string, ((...args: number[]) => number | number[][]) | undefined> =
  functions as unknown as Record<string, ((...args: number[]) => number | number[][]) | undefined>;
const snake = (member: string): string => member.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);
const rows = results(path);
// The 13 names from state_px on are replayed by pairs.test.ts, from tests/data/state_pairs.tsv and ionization_reference.tsv.
const tableChecked = new Set([
  "dielectric_constant",
  "refractive_index",
  "state_px",
  "state_tx",
  "state_ts",
  "state_tv",
  "state_trho",
  "state_pv",
  "state_hs",
  "pressures_ts",
  "ionization_pkw",
  "ionization_pkw_pt",
  "ionization_pkw_saturated_liquid",
  "neutral_ph",
  "property",
]);
const num = (text: string): number => Number(text.replaceAll("_", ""));
const rust = (name: string): string =>
  readFileSync(new URL(`../../tests/${name}`, import.meta.url), "utf8");

await test("Given wrapper members, when bindings are checked, then each member has a custom function", (): void => {
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const member of Object.keys(steam.f64).filter((name) => name !== "call")) {
    // STEAM.PROPERTY takes the names as text, so propertyText has no function of its own.
    if (member === "propertyText") continue;
    // steamState gives a record of several results; the single functions that it joins are in Excel.
    if (member === "steamState") continue;
    // The number forms (F32, Ratio, I64) of a member take single precision, exact or whole numbers;
    // a cell holds a double, so Excel has the plain function only. The form must belong to a member
    // that Excel binds, so the check below still covers its plain function.
    const form = /^(\w+?)(F32|Ratio|I64)$/.exec(member);
    if (form) {
      assert.ok(form[1], `${member} has no base function name`);
      assert.ok(
        Object.hasOwn(steam.f64, form[1]),
        `${member} is a form of a function that is not there`,
      );
      continue;
    }
    const name = snake(member);
    assert.equal(typeof bound[name], "function", `missing custom function for ${member}`);
    assert.equal(source.split(`@customfunction ${name.toUpperCase()}\n`).length, 2, member);
    // dielectric_constant and refractive_index have no native fixture rows; the test below reads
    // their release tables from tests/dielectric.rs and tests/refractive.rs.
    if (tableChecked.has(name)) continue;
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

await test("Given the release tables, when Excel replays them, then dielectric and refractive values match the Rust tolerance", (): void => {
  const diel = rust("dielectric.rs");
  const rows4 = [...diel.matchAll(/^ {4}\(([\d_.]+), ([\d_.]+), ([\d_.]+)\),$/gm)].map((x) =>
    x.slice(1).map((v) => num(v)),
  );
  const molar = num(/const MOLAR_MASS: f64 = ([\d_.]+);/.exec(diel)?.[1] ?? "");
  assert.equal(rows4.length, 10);
  for (const [t = 0, rho = 0, eps = 0] of rows4) {
    assert.ok(
      Math.abs(functions.dielectric_constant(t, rho * molar) - eps) <= 3e-5,
      `eps ${String(t)}`,
    );
  }
  const refr = rust("refractive.rs");
  const start = refr.indexOf("const TABLE3");
  const block = refr.slice(start, refr.indexOf("];", start));
  const rows3 = [...block.matchAll(/\(\s*([\d_.]+),\s*([\d_.]+),\s*\[([^\]]*)\],?\s*\)/g)];
  assert.equal(rows3.length, 12);
  let checked = 0;
  for (const x of rows3) {
    const lambda = num(x[1] ?? "");
    const tc = num(x[2] ?? "");
    const row = (x[3] ?? "").split(",").map((v) => num(v.trim()));
    [0.1, 1, 10, 100].forEach((p, k): void => {
      if (tc > 400 && k === 3) return;
      const t = tc + 273.15;
      const rho = steam.f64.statePt(p, t).rho;
      assert.ok(Math.abs(functions.refractive_index(t, rho, lambda) - (row[k] ?? NaN)) <= 2e-5);
      checked++;
    });
  }
  assert.equal(checked, 45);
  assert.throws(() => functions.dielectric_constant(300, -1), /^Error: #NUM!: rho:/);
  assert.throws(() => functions.refractive_index(300, 998, 5), /^Error: #VALUE!: wavelength:/);
});
