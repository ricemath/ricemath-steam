import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/steam.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

type Cell = (...args: (number | string)[]) => number | number[][];

const wasmPath = process.env.RICEMATH_STEAM_WASM;
assert.ok(wasmPath, "RICEMATH_STEAM_WASM must name the wasm module");
setEngine(await load(await readFile(wasmPath)));

const document = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");
const fence = "\x60\x60\x60";
const pattern = new RegExp(
  `${fence}excel\\n=STEAM\\.(\\w+)\\(([^)]*)\\)\\n${fence}\\n\\nCell values:\\n\\n${fence}text\\n([^\\n]*)\\n${fence}`,
  "g",
);

function shown(value: number): string {
  return String(Number(value.toPrecision(12)));
}

function replay(id: string, args: string): string {
  const table = functions as unknown as Record<string, Cell | undefined>;
  const run = table[id.toLowerCase()];
  assert.ok(run, `docs/excel.md: no function for ${id}`);
  const numbers =
    args.trim() === ""
      ? []
      : args.split(",").map((part): number | string => {
          const text = part.trim();
          return text.startsWith('"') ? text.slice(1, -1) : Number(text);
        });
  try {
    const result = run(...numbers);
    return typeof result === "number" ? shown(result) : result.flat().map(shown).join(", ");
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    return error.message;
  }
}

await test("Given the page examples, when each formula is replayed, then the cell values match the page", (): void => {
  const examples = [...document.matchAll(pattern)];
  const ids = new Set(examples.map((match): string => match[1] ?? ""));
  // Each of the 47 functions has an example, and the quick start has two more.
  assert.ok(examples.length >= 32, `docs/excel.md: only ${String(examples.length)} examples`);
  assert.equal(ids.size, 47, "one example for each function");
  for (const match of examples) {
    const [, id = "", args = "", expected = ""] = match;
    assert.equal(replay(id, args), expected, `docs/excel.md: example ${id}(${args})`);
  }
});

await test("Given a changed cell value, when replayed, then the example differs", (): void => {
  assert.notEqual(replay("SATURATION_PRESSURE", "300"), "0");
  assert.match(replay("B23_PRESSURE", "-1"), /^#NUM!: t:/);
});
