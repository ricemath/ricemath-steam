// Checks dielectricConstant and refractiveIndex of the module against the release tables that
// tests/dielectric.rs and tests/refractive.rs hold, read in place, at the tolerance of those tests.
// Also checks one invalid input per new function. Usage: node new_functions.mjs <module.wasm>
import {readFileSync} from 'node:fs';
import {pathToFileURL} from 'node:url';
import path from 'node:path';

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error('usage: node new_functions.mjs <module.wasm>');
  process.exit(1);
}
const root = path.resolve(import.meta.dirname, '../..');
const steam = await import(pathToFileURL(path.join(root, 'wasm/js/steam.js')).href);
const m = await steam.load(readFileSync(wasmPath));
const failures = [];
const num = (text) => Number(text.replaceAll('_', ''));

// Table 4 of R8-97: (T/K, rho/mol dm^-3, eps), molar mass of Table 1.
const diel = readFileSync(path.join(root, 'tests/dielectric.rs'), 'utf8');
const rows4 = [...diel.matchAll(/^ {4}\(([\d_.]+), ([\d_.]+), ([\d_.]+)\),$/gm)].map((x) => x.slice(1).map(num));
const molar = num(diel.match(/const MOLAR_MASS: f64 = ([\d_.]+);/)[1]);
if (rows4.length !== 10) failures.push(`Table 4: ${rows4.length} rows, want 10`);
for (const [t, rho, eps] of rows4) {
  const got = m.f64.dielectricConstant(t, rho * molar);
  if (Math.abs(got - eps) > 3e-5) failures.push(`dielectric t=${t} rho=${rho}: ${got} against ${eps}`);
}

// Table 3 of R9-97 with the density of state_pt; the bound is 2e-5. Region 3 points are skipped.
const refr = readFileSync(path.join(root, 'tests/refractive.rs'), 'utf8');
const start = refr.indexOf('const TABLE3');
const block = refr.slice(start, refr.indexOf('];', start));
const rows3 = [...block.matchAll(/\(\s*([\d_.]+),\s*([\d_.]+),\s*\[([^\]]*)\],?\s*\)/g)]
  .map((x) => [num(x[1]), num(x[2]), x[3].split(',').map((v) => num(v.trim()))]);
if (rows3.length !== 12) failures.push(`Table 3: ${rows3.length} rows, want 12`);
let checked = 0;
for (const [lambda, tc, row] of rows3) {
  [0.1, 1, 10, 100].forEach((p, k) => {
    if (tc > 400 && k === 3) return;
    const t = tc + 273.15;
    const n = m.f64.refractiveIndex(t, m.f64.statePt(p, t).rho, lambda);
    if (Math.abs(n - row[k]) > 2e-5) failures.push(`refractive lambda=${lambda} t=${tc} p=${p}: ${n} against ${row[k]}`);
    checked++;
  });
}
if (checked !== 45) failures.push(`Table 3: ${checked} points, want 45`);

// One invalid input for each new function gives a SteamError in both precisions.
const bad = [
  ['dielectricConstant', [300, -1], 'invalid_input', 'rho'],
  ['refractiveIndex', [300, 998, 5], 'out_of_range', 'wavelength'],
  ['region2Metastable', [-1, 370], 'invalid_input', 'p'],
  ['thermalConductivityRhoT', [-1, 650], 'invalid_input', 'rho'],
];
for (const [member, args, code, input] of bad) {
  for (const side of [m.f64, m.f32]) {
    try {
      side[member](...args);
      failures.push(`${member}(${args}): no SteamError`);
    } catch (e) {
      if (!(e instanceof steam.SteamError) || e.code !== code || e.input !== input) {
        failures.push(`${member}(${args}): got ${e.code} ${e.input}, want ${code} ${input}`);
      }
    }
  }
}
// A state result has the ten fields.
const s = m.f64.region2Metastable(0.1, 370);
if (Object.keys(s).join(',') !== 'p,t,rho,v,u,h,s,cp,cv,w') failures.push('region2Metastable is not a State');

if (failures.length > 0) {
  for (const f of failures) console.error(`new functions: ${f}`);
  process.exit(1);
}
console.log('new functions: Table 4 (10 rows), Table 3 (45 points) and 4 invalid inputs pass');
