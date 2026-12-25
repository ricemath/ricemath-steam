import assert from "node:assert/strict";
import { cp, mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (path: string): Promise<string> => readFile(join(root, path), "utf8");
const scratchRoot = join(root, "target/excel");
await mkdir(scratchRoot, { recursive: true });
const scratch = await mkdtemp(join(scratchRoot, "addin-test-"));
await cp(join(root, "excel"), join(scratch, "excel"), { recursive: true });
const run = (...args: string[]): ReturnType<typeof spawnSync> =>
  spawnSync(process.execPath, ["excel/tools/addin.mjs", ...args], {
    cwd: scratch,
    encoding: "utf8",
    timeout: 20_000,
  });
const source = await read("excel/src/functions.ts");
const manifestPath = join(scratch, "excel/manifest.xml");
await test("Given JSDoc, when generated and checked, then 67 typed functions match", async (): Promise<void> => {
  assert.equal(run("functions-json").status, 0);
  assert.equal(run("functions-json", "--check").status, 0);
  const text = await readFile(join(scratch, "excel/generated/functions.json"), "utf8");
  const metadata = JSON.parse(text) as {
    functions: { id: string; result: { type: string; dimensionality: string } }[];
  };
  assert.equal(metadata.functions.length, 67);
  assert.deepEqual(metadata.functions.find((f): boolean => f.id === "REGION1")?.result, {
    type: "number",
    dimensionality: "matrix",
  });
  assert.ok(text.endsWith("\n"));
});
await test("Given changed param text, when checked, then failure names function and line", async (): Promise<void> => {
  const file = join(scratch, "excel/src/functions.ts");
  await writeFile(file, source.replace("Temperature in K, 623.15", "Changed temperature, 623.15"));
  const result = run("functions-json", "--check");
  assert.equal(result.status, 1);
  assert.match(String(result.stderr), /B23_PRESSURE.*line/);
  await writeFile(file, source);
});
await test("Given missing documentation, when generated, then function is named", async (): Promise<void> => {
  const file = join(scratch, "excel/src/functions.ts");
  for (const missing of [
    "Pressure on the boundary between regions 2 and 3.",
    "Temperature in K, 623.15 <= t <= 863.15.",
  ]) {
    await writeFile(file, source.replace(missing, ""));
    const result = run("functions-json");
    assert.equal(result.status, 1);
    assert.match(String(result.stderr), /B23_PRESSURE/);
  }
  await writeFile(file, source);
});
await test("Given manifest, when checked, then bad namespace, resource, version and XML fail", async (): Promise<void> => {
  const xml = await read("excel/manifest.xml");
  assert.equal(run("check-manifest").status, 0);
  for (const changed of [
    xml.replace('DefaultValue="STEAM"', 'DefaultValue="OTHER"'),
    xml.replace("generated/functions.json", "missing.json"),
    xml.replace("0.1.2.0", "0.2.0.0"),
    xml.replace("</Hosts>", "</Broken>"),
    xml.replace("f0d8c173-288d-45b7-9693-c8b9f3e12006", "invalid"),
  ]) {
    await writeFile(manifestPath, changed);
    assert.equal(run("check-manifest").status, 1);
  }
  await writeFile(manifestPath, xml);
});
await test("Given registration map, when compared, then ids and exports match metadata exactly", async (): Promise<void> => {
  const register = await read("excel/src/register.ts");
  const entries = [...register.matchAll(/^  ([A-Z0-9_]+): functions(?:_u)?\.([a-z0-9_]+),$/gm)];
  const metadata = JSON.parse(await read("excel/generated/functions.json")) as {
    functions: { id: string }[];
  };
  const ids = metadata.functions.map((f): string => f.id);
  assert.deepEqual(entries.map((m): string => m[1] ?? "").sort(), ids.sort());
  for (const entry of entries) assert.equal(entry[1]?.toLowerCase(), entry[2]);
});
await test(
  "Given build inputs, when built, then layout and wasm skip are correct",
  { skip: spawnSync("tsc", ["--version"]).status !== 0 },
  async (): Promise<void> => {
    await cp(join(root, "wasm/js"), join(scratch, "wasm/js"), { recursive: true });
    const result = run("build", join(scratch, "dist"));
    assert.equal(result.status, 0, String(result.stderr));
    assert.match(String(result.stdout), /SKIPPED: steam.wasm/);
    for (const file of [
      "excel/src/register.js",
      "excel/src/engine.js",
      "excel/src/functions.js",
      "wasm/js/steam.js",
      "excel/src/functions.html",
      "excel/generated/functions.json",
      "excel/manifest.xml",
    ]) {
      assert.ok((await readFile(join(scratch, "dist", file))).length);
    }
    await writeFile(
      manifestPath,
      (await read("excel/manifest.xml")).replace("functions.html", "absent.html"),
    );
    assert.equal(run("build", join(scratch, "bad-dist")).status, 1);
  },
);
