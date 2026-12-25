import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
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

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const excelSteps = gate.slice(gate.indexOf("EXCEL_T0=$SECONDS"), gate.indexOf("XLL_T0=$SECONDS"));
assert.ok(excelSteps.startsWith("EXCEL_T0=$SECONDS"));
const scratchRoot = new URL("../../target/excel/", import.meta.url);
await mkdir(scratchRoot, { recursive: true });
const scratch = await mkdtemp(fileURLToPath(new URL("gate-test-", scratchRoot)));
await mkdir(join(scratch, "excel"));
const jsTools = join(scratch, "js-tools");
for (const module of ["@types/node", "typescript-eslint"]) {
  await mkdir(join(jsTools, "node_modules", module), { recursive: true });
}
const runGate = (): ReturnType<typeof spawnSync> =>
  spawnSync(
    "bash",
    [
      "-c",
      `
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
tsc() { :; }
eslint() { :; }
prettier() { :; }
node() { :; }
JS_TOOLS="$RICEMATH_JS_TOOLS"
${excelSteps}`,
    ],
    {
      cwd: scratch,
      encoding: "utf8",
      env: { ...process.env, RICEMATH_JS_TOOLS: jsTools },
      timeout: 10_000,
    },
  );
await test("Given Excel prerequisites, when Excel gate runs, then every check completes", (): void => {
  const result = runGate();
  assert.equal(result.status, 0, String(result.stderr));
  const output = String(result.stdout);
  for (const check of [
    "tsc --strict",
    "eslint",
    "manifest check",
    "custom functions",
    "add-in build",
    "Excel steps:",
  ]) {
    assert.ok(output.includes(check), output);
  }
  assert.equal(output.includes("XLL:"), false);
  assert.equal(output.includes("GATE GREEN"), false);
});
await test("Given malformed lint exceptions, when gated, then file and line are named", async (): Promise<void> => {
  const file = join(scratch, "excel", "bad.ts");
  for (const comment of [
    "// eslint-" + "disable",
    "// eslint-" + "disable-next-line no-console",
    "// eslint-" + "disable-next-line -- missing rule",
  ]) {
    await writeFile(file, `${comment}\n`);
    const result = runGate();
    assert.equal(result.status, 1);
    assert.ok(String(result.stdout).includes("excel/bad.ts:1:"));
  }
  const valid = "// eslint-disable-next-line no-console -- intentional test\n";
  await writeFile(file, valid);
  assert.equal(runGate().status, 0);
  assert.equal(await readFile(file, "utf8"), valid);
});
