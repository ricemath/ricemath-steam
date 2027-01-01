// Checks wasm/js/steam.d.ts and package.json against steam.js and the module.
// Usage: node check-types.mjs <module.wasm>
import {readFileSync} from 'node:fs';
import {pathToFileURL} from 'node:url';
import path from 'node:path';

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error('usage: node check-types.mjs <module.wasm>');
  process.exit(1);
}
const dir = path.resolve(import.meta.dirname, '../js');
const problems = [];
const same = (what, a, b) => {
  const x = [...a].sort();
  const y = [...b].sort();
  for (const k of x) if (!y.includes(k)) problems.push(`${what}: ${k} only on the left`);
  for (const k of y) if (!x.includes(k)) problems.push(`${what}: ${k} only on the right`);
};

const source = readFileSync(path.join(dir, 'steam.js'), 'utf8');
if (/^export\s*(\{|default)/m.test(source)) problems.push('steam.js uses export { or export default');
const names = (text, kinds) => [...text.matchAll(
  new RegExp(`^export (?:async )?(?:${kinds}) (\\w+)`, 'gm'))].map((x) => x[1]);
const jsValues = names(source, 'const|function|class');
const steam = await import(pathToFileURL(path.join(dir, 'steam.js')).href);
same('value exports of steam.js and the import', jsValues, Object.keys(steam));

const declared = readFileSync(path.join(dir, 'steam.d.ts'), 'utf8');
same('value exports of steam.js and steam.d.ts', jsValues, names(declared, 'const|function|class'));

const block = declared.match(/^export interface Functions(?: extends FormFunctions)? \{\n([\s\S]*?)^\}/m);
const formBlock = readFileSync(path.join(dir, 'forms.d.ts'), 'utf8').match(/^export interface FormFunctions \{\n([\s\S]*?)^\}/m);
const declaredMembers = [...(block ? block[1] : '').matchAll(/^ {2}(\w+)\(/gm)].map((x) => x[1]);
if (!formBlock) problems.push('no interface FormFunctions in forms.d.ts');
declaredMembers.push(...[...(formBlock ? formBlock[1] : '').matchAll(/^ {2}(\w+)\(/gm)].map((x) => x[1]));
if (!block) problems.push('no interface Functions in steam.d.ts');
const m = await steam.load(readFileSync(wasmPath));
same('Functions in steam.d.ts and f64 of the module', declaredMembers, Object.keys(m.f64));
same('f64 and f32 of the module', Object.keys(m.f64), Object.keys(m.f32));

const pkg = JSON.parse(readFileSync(path.join(dir, 'package.json'), 'utf8'));
if ('private' in pkg) problems.push('package.json has private');
if (pkg.publishConfig?.access !== 'public') problems.push('package.json publishConfig.access is not public');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  if (key in pkg) problems.push(`package.json has ${key}`);
}

if (problems.length > 0) {
  for (const p of problems) console.error(`types check: ${p}`);
  process.exit(1);
}
console.log(`types check: ${jsValues.length} value exports, ${declaredMembers.length} functions, package.json public with no dependency`);
