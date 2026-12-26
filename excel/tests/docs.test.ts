import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (path: string): Promise<string> =>
  readFile(new URL(path, new URL("../../", import.meta.url)), "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string, after = ""): { text: string; line: number } {
  const start = document.indexOf(after);
  assert.ok(start >= 0, `docs/excel.md: missing ${after}`);
  const fence = `\n\x60\x60\x60${language}\n`;
  const opening = document.indexOf(fence, start);
  assert.ok(opening >= 0, `docs/excel.md: missing ${language} block`);
  const content = opening + fence.length;
  const end = document.indexOf("\n\x60\x60\x60", content);
  assert.ok(end >= 0, "docs/excel.md: unclosed block");
  return {
    text: document.slice(content, end) + "\n",
    line: document.slice(0, content).split("\n").length,
  };
}

function equalOutput(document: string, output: string): void {
  const expected = block(document, "text", marker);
  const lines = expected.text.split("\n");
  const actual = output.split("\n");
  for (let i = 0; i < Math.max(lines.length, actual.length); i++) {
    assert.equal(
      actual[i],
      lines[i],
      `docs/excel.md line ${String(expected.line + i)}: example output differs`,
    );
  }
}

await test("Given the document, when the example runs, then its output and source match", async (): Promise<void> => {
  const document = await read("docs/excel.md");
  const wasm = process.env.RICEMATH_STEAM_WASM;
  assert.ok(wasm, "RICEMATH_STEAM_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", wasm],
    {
      cwd: root,
      encoding: "utf8",
      timeout: 10_000,
    },
  );
  assert.equal(result.status, 0, result.stderr);
  equalOutput(document, result.stdout);
  assert.equal(block(document, "ts").text, await read("excel/examples/example.ts"));
  const expected = block(document, "text", marker);
  const lines = expected.text.trimEnd().split("\n");
  for (const [index, line] of lines.entries()) {
    const changed = document.replace(expected.text, expected.text.replace(line, `${line} changed`));
    assert.notEqual(changed, document);
    assert.throws(
      (): void => {
        equalOutput(changed, result.stdout);
      },
      new RegExp(`docs/excel.md line ${String(expected.line + index)}:`),
    );
  }
  const shortened = document.replace(expected.text, expected.text.split("\n").slice(1).join("\n"));
  assert.throws((): void => {
    equalOutput(shortened, result.stdout);
  }, /example output differs/);
});

await test("Given metadata, when the document is read, then every id and required section exists", async (): Promise<void> => {
  const document = await read("docs/excel.md");
  const metadata = JSON.parse(await read("excel/generated/functions.json")) as {
    functions: { id: string; parameters: { name: string; description: string }[] }[];
  };
  const rows = document.split("\n").filter((line): boolean => line.startsWith("| `STEAM."));
  const plainFunctions = metadata.functions.filter((f): boolean => !f.id.endsWith("_U"));
  assert.equal(rows.length, plainFunctions.length, "one table row per function");
  for (const { id } of metadata.functions.filter((f): boolean => f.id.endsWith("_U"))) {
    assert.ok(document.includes(`\x60STEAM.${id}\x60`), `docs/excel.md: missing ${id}`);
  }
  for (const { id, parameters } of plainFunctions) {
    const row = rows.find((line): boolean => line.startsWith(`| \x60STEAM.${id}\x60 |`));
    assert.ok(row, `docs/excel.md: missing table row for ${id}`);
    assert.ok(row.endsWith(`| \x60${id.toLowerCase()}\x60 |`), `${id}: Rust function`);
    for (const { name, description } of parameters) {
      assert.ok(
        row.includes(`\x60${name}\x60: ${description.replace(/\.$/, "")}`),
        `${id}: argument ${name}`,
      );
    }
  }
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), `docs/excel.md: missing ${section}`);
  }
  assert.match(document, /Do these steps by hand/);
  assert.match(document, /Insert > Add-ins > Upload My Add-in/);
  assert.ok(!document.includes("TODO"));
  const readme = await read("README.md");
  const link = "[Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md)";
  assert.equal(readme.split(link).length, 2);
});

await test("Given a missing document block, when compared, then the marker is named", (): void => {
  assert.throws((): void => {
    equalOutput("", "");
  }, /docs\/excel\.md: missing <!-- expected output of excel\/examples\/example\.ts -->/);
});
