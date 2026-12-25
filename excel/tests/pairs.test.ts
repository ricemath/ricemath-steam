import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/steam.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

// Replay of tests/data/state_pairs.tsv and tests/data/ionization_reference.tsv through the worksheet
// functions, with the tolerances of tests/state_pairs.rs and tests/ionization.rs, and one invalid input
// for each new function.
const wasmPath = process.env.RICEMATH_STEAM_WASM;
assert.ok(wasmPath, "RICEMATH_STEAM_WASM must name the wasm module");
setEngine(await load(await readFile(wasmPath)));
setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));

const table = async (name: string): Promise<string[][]> =>
  (await readFile(new URL(`../../tests/data/${name}`, import.meta.url), "utf8"))
    .split("\n")
    .filter((line) => line !== "" && !line.startsWith("#"))
    .map((line) => line.split("\t"));
const rel = (got: number, want: number, scale: number): number =>
  Math.abs(got - want) / Math.max(Math.abs(want), scale);
const row = (cells: number[][]): number[] => cells[0] ?? [];

await test("Given the state reference rows, when rebuilt by worksheet functions, then they agree", async (): Promise<void> => {
  const rows = (await table("state_pairs.tsv")).slice(1);
  assert.ok(rows.length >= 400);
  const counted: Record<string, number> = {};
  for (const r of rows) {
    const [p, t, v, u, h, s] = r.slice(2).map(Number) as [
      number,
      number,
      number,
      number,
      number,
      number,
    ];
    const region = r[1] ?? "";
    const wet = r[0] === "wet";
    const cold = !wet && region === "1" && t < 285;
    const check = (name: string, fn: () => number[][], soft: boolean): void => {
      let st: number[];
      try {
        st = row(fn());
      } catch (e) {
        if (
          (soft && String(e).includes("ambiguous")) ||
          (name === "hs" && String(e).includes("no state"))
        )
          return;
        throw new Error(`${name} ${region} p=${String(p)} t=${String(t)}: ${String(e)}`, {
          cause: e,
        });
      }
      const [sp, st_, , sv, su, sh, ss] = st as [
        number,
        number,
        number,
        number,
        number,
        number,
        number,
      ];
      const pt = Math.max(rel(sp, p, 0), rel(st_, t, 0));
      if (soft && pt > 1e-8) return;
      const rt = 0.461526 * t;
      const props = Math.max(rel(sv, v, 0), rel(su, u, rt), rel(sh, h, rt), rel(ss, s, 0.461526));
      assert.ok(
        pt <= 1e-8 && props <= 1e-7,
        `${name} ${region} p=${String(p)} t=${String(t)}: ${String(pt)} ${String(props)}`,
      );
      counted[name] = (counted[name] ?? 0) + 1;
    };
    if (wet) {
      check("tx", () => functions.state_tx(t, Number(region)), false);
      check("px", () => functions.state_px(p, Number(region)), false);
    }
    check("ts", () => functions.state_ts(t, s), cold);
    check("tv", () => functions.state_tv(t, v), false);
    check("trho", () => functions.state_trho(t, 1 / v), false);
    check("pv", () => functions.state_pv(p, v), cold);
    check("hs", () => functions.state_hs(h, s), false);
  }
  for (const n of ["tx", "px", "ts", "tv", "trho", "pv", "hs"]) {
    assert.ok((counted[n] ?? 0) > 20, `pair ${n}: ${String(counted[n] ?? 0)} states`);
  }
});

await test("Given the ionization reference, when pKw is computed in a cell, then it agrees", async (): Promise<void> => {
  let checks = 0;
  let grid = 0;
  for (const r of await table("ionization_reference.tsv")) {
    const got = functions.ionization_pkw(Number(r[1]), Number(r[2]) * 1000);
    const want = Number(r[3]);
    if (r[0] === "check") {
      checks++;
      const digits = (r[3]?.split(".")[1] ?? "").length;
      assert.ok(
        Math.abs(got - want) <= 0.5 * 10 ** -digits,
        `pKw check ${r.join(" ")}: ${String(got)}`,
      );
    } else {
      grid++;
      assert.ok(
        Math.abs(got - want) <= 1e-12 * Math.abs(want),
        `pKw grid ${r.join(" ")}: ${String(got)}`,
      );
    }
  }
  assert.deepEqual([checks, grid], [6, 200]);
  assert.ok(
    Math.abs(functions.neutral_ph(10, 400) - functions.ionization_pkw_pt(10, 400) / 2) < 1e-15,
  );
});

await test("Given one invalid input for each new function, when called, then it throws", (): void => {
  const bad: [string, () => unknown, RegExp][] = [
    ["state_px", (): unknown => functions.state_px(1, 1.5), /x/],
    ["state_tx", (): unknown => functions.state_tx(NaN, 0.5), /t/],
    ["state_ts", (): unknown => functions.state_ts(200, 1), /t/],
    ["state_tv", (): unknown => functions.state_tv(300, -1), /v/],
    ["state_trho", (): unknown => functions.state_trho(300, 0), /rho/],
    ["state_pv", (): unknown => functions.state_pv(10, 0), /v/],
    ["state_hs", (): unknown => functions.state_hs(NaN, 1), /h/],
    ["pressures_ts", (): unknown => functions.pressures_ts(200, 1), /t/],
    ["ionization_pkw", (): unknown => functions.ionization_pkw(273, 1000), /t/],
    ["ionization_pkw_pt", (): unknown => functions.ionization_pkw_pt(0, 300), /p/],
    [
      "ionization_pkw_saturated_liquid",
      (): unknown => functions.ionization_pkw_saturated_liquid(700),
      /t/,
    ],
    ["neutral_ph", (): unknown => functions.neutral_ph(0, 300), /p/],
    ["property", (): unknown => functions.property("Z", "P", 10, "T", 700), /output/],
  ];
  for (const [name, fn, input] of bad) assert.throws(fn, input, name);
});
