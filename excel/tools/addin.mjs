import {
  readFileSync,
  writeFileSync,
  mkdirSync,
  copyFileSync,
  existsSync,
  readdirSync,
} from "node:fs";
import { dirname, resolve, join } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(join(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => {
  if (!/^(number|string|boolean)(\[\]\[\])?$/.test(type)) fail(`Unsupported type: ${type}`);
  return {
    type: type.replace("[][]", ""),
    dimensionality: type.endsWith("[][]") ? "matrix" : "scalar",
  };
};
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const text = read(`excel/src/${file}`);
    for (const match of text.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*([^\s{]+)/g,
    )) {
      const doc = match[1].replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim().replace(/\s+/g, " ");
      if (!description) fail(`${id}: missing description`);
      const parameters = match[3]
        .split(",")
        .filter((p) => p.trim())
        .map((param) => {
          const [name, type] = param.trim().split(/\s*:\s*/);
          const description = new RegExp(`@param\\s+${name}([^@]*)`).exec(doc)?.[1]?.trim();
          if (!description) fail(`${id}: missing @param text for ${name}`);
          return { name, description: description.replace(/\s+/g, " "), ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(match[4]) });
    }
  }
  if (!functions.length) fail("No custom functions found");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const text = `${JSON.stringify(data, null, 2)}\n`;
  const path = "excel/generated/functions.json";
  if (check) {
    const old = read(path).split("\n"),
      lines = text.split("\n");
    let id = data.functions[0].id;
    for (let i = 0; i < Math.max(old.length, lines.length); i++) {
      id = /"id": "([^"]+)"/.exec(lines[i] ?? "")?.[1] ?? id;
      if (old[i] !== lines[i]) fail(`${id}: ${path} differs at line ${i + 1}`);
    }
  } else {
    mkdirSync(join(root, "excel/generated"), { recursive: true });
    writeFileSync(join(root, path), text);
  }
}
// Validate the deliberately small XML vocabulary without a network or XML dependency.
function xmlCheck(xml) {
  const stack = [];
  let roots = 0;
  const body = xml.replace(/<\?xml[^?]*\?>/, "").replace(/<!--[\s\S]*?-->/g, "");
  const tokens = body.match(/<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== body) fail("Malformed XML token");
  for (const token of tokens) {
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(token)
      )
        fail("Malformed XML text");
      continue;
    }
    const closing = /^<\/([\w:.-]+)\s*>$/.exec(token);
    if (closing) {
      if (stack.pop() !== closing[1]) fail("Malformed XML closing tag");
      continue;
    }
    const opening = /^<([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<>]*"|'[^'<>]*'))*)\s*\/?\s*>$/.exec(
      token,
    );
    if (!opening) fail("Malformed XML tag");
    const attributes = [...opening[2].matchAll(/([\w:.-]+)\s*=/g)].map((m) => m[1]);
    if (new Set(attributes).size !== attributes.length) fail("Duplicate XML attribute");
    if (!stack.length) roots++;
    if (!token.endsWith("/>")) stack.push(opening[1]);
  }
  if (stack.length || roots !== 1) fail("Malformed XML document");
}
function checkManifest() {
  const xml = read("excel/manifest.xml");
  xmlCheck(xml);
  const resources = new Set([...xml.matchAll(/\bid="([^"]+)"/g)].map((m) => m[1]));
  for (const [, id] of xml.matchAll(/\bresid="([^"]+)"/g)) {
    if (!resources.has(id)) fail(`Missing manifest resource id: ${id}`);
  }
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml)) fail("Invalid manifest Id");
  if (
    !/<bt:String id="Namespace" DefaultValue="STEAM"\s*\/>/.test(xml) ||
    !/<Namespace resid="Namespace"\s*\/>/.test(xml)
  )
    fail("Expected namespace STEAM");
  const version = JSON.parse(read("excel/package.json")).version;
  if (!xml.includes(`<Version>${version}.0</Version>`))
    fail("Manifest Version differs from package.json");
  const files = new Map([
    ["excel/src/functions.html", "excel/src/functions.html"],
    ["excel/src/register.js", "excel/src/register.ts"],
    ["excel/generated/functions.json", "excel/generated/functions.json"],
  ]);
  for (const match of xml.matchAll(
    /<(?:bt:Url|SourceLocation)\b[^>]*\bDefaultValue="([^"]+)"[^>]*>|<SourceLocation[^>]*>([^<]+)<\/SourceLocation>/g,
  )) {
    const url = new URL(match[1] ?? match[2]);
    const file = files.get(url.pathname.slice(1));
    if (
      url.origin !== "https://localhost:3000" ||
      url.search ||
      url.hash ||
      !file ||
      !existsSync(join(root, file))
    )
      fail(`Missing manifest resource: ${url}`);
  }
}
function build(out) {
  if (!out) fail("build requires an output directory");
  checkManifest();
  const dest = resolve(out);
  execFileSync(
    "tsc",
    ["-p", join(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", dest],
    { stdio: "inherit" },
  );
  const files = [
    "wasm/js/steam.js",
    "wasm/js/forms.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ];
  if (existsSync(join(root, "target/wasm/steam.wasm"))) files.push("target/wasm/steam.wasm");
  else console.log("SKIPPED: steam.wasm is not built");
  for (const file of files) {
    const target = join(dest, file === "target/wasm/steam.wasm" ? "excel/src/steam.wasm" : file);
    mkdirSync(dirname(target), { recursive: true });
    copyFileSync(join(root, file), target);
  }
}
try {
  const [command, arg, ...extra] = process.argv.slice(2);
  if (extra.length) fail("Unexpected arguments");
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build") build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
