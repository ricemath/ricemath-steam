// Checks the uncertain calls of wasm/js/steam.js on the built module.
// Usage: node --test wasm/tests/uncertain.mjs <module.wasm> (default target/wasm/steam.wasm)
import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import path from 'node:path';
import {pathToFileURL} from 'node:url';

const root = path.resolve(import.meta.dirname, '../..');
const wasmPath = process.env.RICEMATH_STEAM_WASM ?? path.join(root, 'target/wasm/steam.wasm');
const steam = await import(pathToFileURL(path.join(root, 'wasm/js/steam.js')).href);
const m = await steam.load(readFileSync(wasmPath));
const stateFields = ['p', 't', 'rho', 'v', 'u', 'h', 's', 'cp', 'cv', 'w'];
const camel = (n) => n.replace(/^conductivity_background$/, 'thermal_conductivity_background').replace(/_(\w)/g, (_, c) => c.toUpperCase());

const warned = (f) => {
  const old = console.warn;
  let calls = 0;
  console.warn = () => { calls++; };
  try { const r = f(); return {r, calls}; } finally { console.warn = old; }
};

test('plain call unchanged', () => {
  const plain = m.f64.statePt(10, 500);
  assert.deepEqual(plain, m.f64.call('state_pt', [10, 500]));
  assert.equal(typeof m.f64.saturationPressure(300), 'number');
  assert.equal(Object.keys(plain).join(), stateFields.join());
  assert.throws(() => m.f64.statePt(10, 5000), (e) => e instanceof steam.SteamError && e.code === 'out_of_range');
  assert.throws(() => m.f64.statePt(10), /expected arguments: p, t/);
});

test('record input: value bits, variance formula', () => {
  const plain = m.f64.statePt(10, 500);
  const u = m.f64.statePt({value: 10, stdDev: 0.1}, {value: 500, stdDev: 2});
  for (const f of stateFields) {
    assert.ok(Object.is(u[f].value, plain[f]), `${f} value bits`);
    const [gp, gt] = u[f].gradient;
    const variance = gp * gp * 0.01 + gt * gt * 4;
    assert.ok(Math.abs(u[f].stdDev ** 2 - variance) <= 1e-12 * variance + 1e-300, `${f} variance`);
  }
  const mixed = m.f64.statePt({value: 10, stdDev: 0.1}, 500);
  assert.equal(mixed.t.stdDev, 0);
  assert.deepEqual(m.f32.saturationPressure({value: 300, stdDev: 1}).gradient.length, 1);
});

test('reference agreement', () => {
  const lines = readFileSync(path.join(root, 'tests/data/uncertain_reference.tsv'), 'utf8')
    .split('\n').filter((l) => l && !l.startsWith('#'));
  let checked = 0;
  for (const line of lines) {
    const [fn, inputs, index, value, ...grad] = line.split('\t');
    const x = inputs.split(',').map(Number);
    const records = x.map((v) => ({value: v, stdDev: 1e-9 * Math.abs(v)}));
    const {r: out} = warned(() => m.f64[camel(fn)](...records));
    const k = Number(index);
    const o = out.value !== undefined ? out : Array.isArray(out) ? out[k] : out[stateFields[k]];
    assert.ok(o, `${fn} output ${k}`);
    const scale = Math.max(...grad.map((g) => Math.abs(Number(g))), 0);
    const near = (a, b, floor = 0) => Math.abs(a - b) <= 1e-9 * Math.abs(b) + floor;
    assert.ok(near(o.value, Number(value)), `${fn} ${inputs} ${k} value`);
    grad.forEach((g, i) => assert.ok(near(o.gradient[i], Number(g), 1e-9 * scale), `${fn} ${inputs} ${k} gradient ${i}`));
    checked++;
  }
  assert.ok(checked > 100);
  const exact = m.f64.statePt({value: 10, stdDev: 0}, {value: 500, stdDev: 0});
  for (const f of stateFields) assert.equal(exact[f].stdDev, 0);
  assert.equal(m.f64.statePt(10, 500).p, 10);
});

test('errors', () => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => m.f64.statePt({value: 10, stdDev: bad}, 500), /std_dev/);
  }
  class Uncertain { constructor() { this.nominal = 10; } }
  assert.throws(() => m.f64.statePt(new Uncertain(), 500), /Uncertain.*correlations/);
  assert.throws(() => m.f64.statePt({value: 10, stdDev: 0.1}, {value: 5000, stdDev: 1}),
    (e) => e.code === 'out_of_range');
});

test('near limit and seams', () => {
  const near = warned(() => m.f64.saturationPressure({value: 273.17, stdDev: 0.1}));
  assert.equal(near.calls, 1);
  assert.equal(near.r.warnings[0].input, 't');
  assert.ok(Number.isFinite(near.r.value));
  const corner = warned(() => m.f64.statePt(10, {value: 1073.15, stdDev: 100}));
  assert.ok(corner.calls >= 1);
  assert.deepEqual(corner.r.unavailable, {});
  assert.equal(corner.r.warnings[0].input, 't');
  const jump = warned(() => m.f64.statePt(10, {value: 1073.15, stdDev: 0.5}));
  assert.equal(jump.r.h, null);
  assert.match(jump.r.unavailable.h, /jump/);
  assert.notEqual(jump.r.p, null);
});
