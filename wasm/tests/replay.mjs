// Replays the R lines of the native example fixture_results through the module, with the bits of
// the native build. Usage: node replay.mjs <module.wasm> <fixture_results.tsv>
import {readFileSync} from 'node:fs';
import {pathToFileURL} from 'node:url';
import path from 'node:path';

const [wasmPath, tsvPath] = process.argv.slice(2);
if (!wasmPath || !tsvPath) {
  console.error('usage: node replay.mjs <module.wasm> <fixture_results.tsv>');
  process.exit(1);
}
const steam = await import(pathToFileURL(path.resolve(import.meta.dirname, '../js/steam.js')).href);
const bytes = readFileSync(wasmPath);
const compiled = await WebAssembly.compile(bytes);
const imports = WebAssembly.Module.imports(compiled);
if (imports.length !== 0) {
  console.error(`wasm replay: the module has imports: ${JSON.stringify(imports)}`);
  process.exit(1);
}
const m = await steam.load(compiled);

const view = new DataView(new ArrayBuffer(8));
const hexOf = (x) => {
  view.setFloat64(0, x);
  return view.getBigUint64(0).toString(16).padStart(16, '0');
};
const valueOf = (hex) => {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
};
const listOf = (text) => (text === '-' ? [] : text.split(','));
const flat = (r) => (typeof r === 'number' ? [r] : Array.isArray(r) ? [...r] : Object.values(r));

const failures = [];
const note = (text) => { failures.push(text); };
const seen = new Set();
let rows = 0;
let end = -1;
for (const line of readFileSync(tsvPath, 'utf8').split('\n')) {
  if (line === '') continue;
  if (line.startsWith('END ')) { end = Number(line.slice(4)); continue; }
  const f = line.split('\t');
  if (f[0] !== 'R' || f.length !== 8) { note(`bad line: ${line}`); continue; }
  const [, type, number, label, args, results, status, field] = f;
  rows++;
  const n = Number(number);
  seen.add(n);
  const name = m.functionNames[n];
  const side = type === 'f32' ? m.f32 : m.f64;
  let gotStatus = 0;
  let gotField = '-';
  let gotValues = [];
  try {
    gotValues = flat(side.call(name, listOf(args).map(valueOf))).map(hexOf);
  } catch (e) {
    if (!(e instanceof steam.SteamError)) { note(`${label}: ${e}`); continue; }
    gotStatus = e.status;
    gotField = e.input === '' ? '-' : e.input;
  }
  const want = listOf(results);
  if (gotStatus !== Number(status)) note(`${label} ${name}: status ${gotStatus}, native ${status}`);
  else if (gotField !== field) note(`${label} ${name}: field ${gotField}, native ${field}`);
  else if (gotValues.join(',') !== want.join(',')) {
    note(`${label} ${name}: bits ${gotValues.join(',')}, native ${want.join(',')}`);
  }
}
if (end !== rows) note(`count ${rows} differs from END ${end}`);
for (let i = 0; i < m.functionNames.length; i++) {
  if (!seen.has(i)) note(`function ${i} (${m.functionNames[i]}) has no line`);
}

// Three named members give the same bits as call.
const members = [
  ['region1', 'region1', [3, 300]],
  ['saturationPressure', 'saturation_pressure', [300]],
  ['qualityPh', 'quality_ph', [1, 1500]],
];
for (const [member, name, args] of members) {
  for (const side of [m.f64, m.f32]) {
    const a = flat(side[member](...args)).map(hexOf).join(',');
    const b = flat(side.call(name, args)).map(hexOf).join(',');
    if (a !== b) note(`member ${member}: ${a}, call ${b}`);
  }
}

if (failures.length > 0) {
  for (const text of failures.slice(0, 20)) console.error(text);
  console.error(`wasm replay: ${failures.length} differences`);
  process.exit(1);
}
console.log(`wasm replay: ${rows} fixture rows with equal bits`);
