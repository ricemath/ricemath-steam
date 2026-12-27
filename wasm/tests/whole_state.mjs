// Checks steamState of the module: its fields have the same bits as the single functions that it
// joins, absent fields are null, and a bad input gives the error with the argument name.
// Usage: node whole_state.mjs <module.wasm>
import {readFileSync} from 'node:fs';
import {pathToFileURL} from 'node:url';
import path from 'node:path';

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error('usage: node whole_state.mjs <module.wasm>');
  process.exit(1);
}
const root = path.resolve(import.meta.dirname, '../..');
const steam = await import(pathToFileURL(path.join(root, 'wasm/js/steam.js')).href);
const m = await steam.load(readFileSync(wasmPath));
const failures = [];
const bits = (x) => {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, x);
  return view.getBigUint64(0);
};
const same = (label, a, b) => {
  if (a === null || b === null) {
    if (a !== b) failures.push(`${label}: ${a} against ${b}`);
  } else if (bits(a) !== bits(b)) failures.push(`${label}: ${a} against ${b}`);
};

for (const [p, t, phase] of [[1, 300, 'liquid'], [1, 573.15, 'vapor'], [25, 650, 'supercritical'], [0.101325, 373.15, 'vapor']]) {
  for (const narrow of [false, true]) {
    const f = narrow ? m.f32 : m.f64;
    const s = f.steamState(p, t);
    const o = f.steamState({p, t});
    if (s.phase !== phase) failures.push(`phase at ${p}, ${t}: ${s.phase}`);
    if (s.region !== f.regionOf(p, t)) failures.push(`region at ${p}, ${t}: ${s.region}`);
    const st = s.region === 3 ? f.region3Pt(p, t) : f.statePt(p, t);
    for (const k of Object.keys(st)) same(`state.${k} at ${p}, ${t}`, s.state[k], st[k]);
    for (const k of Object.keys(st)) same(`object form ${k}`, o.state[k], st[k]);
    const tsat = p > 22.064 ? null : f.saturationTemperature(p);
    same('saturationTemperature', s.saturationTemperature, tsat);
    const psat = t >= 647.096 ? null : f.saturationPressure(t);
    same('saturationPressure', s.saturationPressure, psat);
    if (narrow) {
      // The f32 record rounds the difference once from f64; the single functions round before.
      if (tsat !== null && Math.abs(s.differenceToSaturation - (t - tsat)) > 1e-3) failures.push('f32 difference');
    } else same('differenceToSaturation', s.differenceToSaturation, tsat === null ? null : t - tsat);
    if (!Object.isFrozen(s)) failures.push('the record is not frozen');
  }
}
const sc = m.f64.steamState(25, 650);
if (sc.saturationTemperature !== null || sc.differenceToSaturation !== null) failures.push('supercritical: fields must be null');

for (const [args, input] of [[[Number.NaN, 300], 'p'], [[1, Number.POSITIVE_INFINITY], 't'], [[-1, 300], 'p'], [[1, 100], 't']]) {
  try {
    m.f64.steamState(...args);
    failures.push(`no error for ${args}`);
  } catch (e) {
    if (!(e instanceof steam.SteamError) || e.input !== input) failures.push(`error for ${args}: ${e.message}`);
  }
}
try {
  m.f64.steamState({value: 1, stdDev: 0.1}, 300);
  failures.push('a measured input must be refused');
} catch (e) {
  if (!(e instanceof steam.SteamError) || e.input !== 'p') failures.push(`measured: ${e.message}`);
}

if (failures.length) {
  console.error(failures.join('\n'));
  process.exit(1);
}
console.log('whole_state ok');
