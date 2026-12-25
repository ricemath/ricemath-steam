// Replays tests/data/state_pairs.tsv and tests/data/ionization_reference.tsv (read in place) on the
// module, with the tolerances of tests/state_pairs.rs and tests/ionization.rs, and checks the by-name
// call and one invalid input per function. Usage: node pairs.mjs <module.wasm>
import {readFileSync} from 'node:fs';
import {pathToFileURL} from 'node:url';
import path from 'node:path';

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error('usage: node pairs.mjs <module.wasm>');
  process.exit(1);
}
const root = path.resolve(import.meta.dirname, '../..');
const steam = await import(pathToFileURL(path.join(root, 'wasm/js/steam.js')).href);
const m = await steam.load(readFileSync(wasmPath));
const failures = [];
const table = (name) => readFileSync(path.join(root, 'tests/data', name), 'utf8').split('\n')
  .filter((l) => l !== '' && !l.startsWith('#')).map((l) => l.split('\t'));
const rel = (got, want, scale) => Math.abs(got - want) / Math.max(Math.abs(want), scale);
const ambiguous = (e) => e instanceof steam.SteamError && /ambiguous/.test(e.reason);
const noState = (e) => e instanceof steam.SteamError && /no state/.test(e.reason);

// Given the reference states, when each is rebuilt from a pair, then p, t (1e-8) and the properties (1e-7) agree.
const counted = {};
const rows = table('state_pairs.tsv').slice(1);
for (const r of rows) {
  const [kind, region, p, t, v, u, h, s] = [r[0], r[1], ...r.slice(2).map(Number)];
  const wet = kind === 'wet';
  const cold = !wet && region === '1' && t < 285;
  const check = (name, fn, allowAmbiguous) => {
    let st;
    try {
      st = fn();
    } catch (e) {
      if ((allowAmbiguous && ambiguous(e)) || (name === 'hs' && noState(e))) return;
      failures.push(`${name} ${region} p=${p} t=${t}: ${e.message}`);
      return;
    }
    const pt = Math.max(rel(st.p, p, 0), rel(st.t, t, 0));
    if (allowAmbiguous && pt > 1e-8) return;
    const rt = 0.461526 * t;
    const props = Math.max(rel(st.v, v, 0), rel(st.u, u, rt), rel(st.h, h, rt), rel(st.s, s, 0.461526));
    if (!(pt <= 1e-8 && props <= 1e-7)) failures.push(`${name} ${region} p=${p} t=${t}: ${pt} ${props}`);
    counted[name] = (counted[name] ?? 0) + 1;
  };
  for (const side of [m.f64]) {
    if (wet) {
      check('tx', () => side.stateTx(t, Number(region)), false);
      check('px', () => side.statePx(p, Number(region)), false);
    }
    check('ts', () => side.stateTs(t, s), cold);
    check('tv', () => side.stateTv(t, v), false);
    check('trho', () => side.stateTrho(t, 1 / v), false);
    check('pv', () => side.statePv(p, v), cold);
    check('hs', () => side.stateHs(h, s), false);
  }
}
if (rows.length < 400) failures.push(`${rows.length} reference rows, want 400 or more`);
for (const n of ['tx', 'px', 'ts', 'tv', 'trho', 'pv', 'hs']) {
  if (!((counted[n] ?? 0) > 20)) failures.push(`pair ${n}: only ${counted[n] ?? 0} states checked`);
}

// Given the ionization reference, when pKw is computed, then Table 2 agrees to the printed digits and the grid to 1e-12.
let checks = 0;
let grid = 0;
// The file has no header line: the first data row is a row.
for (const r of table('ionization_reference.tsv')) {
  const got = m.f64.ionizationPkw(Number(r[1]), Number(r[2]) * 1000);
  const want = Number(r[3]);
  if (r[0] === 'check') {
    checks++;
    const digits = (r[3].split('.')[1] ?? '').length;
    if (!(Math.abs(got - want) <= 0.5 * 10 ** -digits)) failures.push(`pKw check ${r}: ${got}`);
  } else {
    grid++;
    if (!(Math.abs(got - want) <= 1e-12 * Math.abs(want))) failures.push(`pKw grid ${r}: ${got}`);
  }
}
if (checks !== 6 || grid !== 200) failures.push(`ionization rows ${checks} and ${grid}, want 6 and 200`);

// The by-name call equals the direct function; pressuresTs gives both pressures.
const direct = m.f64.statePt(10, 700);
if (m.f64.propertyText('D', 'T', 700, 'P', 10) !== direct.rho) failures.push('propertyText density');
if (m.f64.property(4, 1, 10, 0, 700) !== direct.v) failures.push('property volume');
if (m.f64.propertyText('Volume', 'temperature', 700, 'pressure', 10) !== direct.v) failures.push('names');
const cold = m.f64.region1(2, 275);
const [p1, p2] = m.f64.pressuresTs(275, cold.s);
if (!(Math.abs(p1 - 2) < 1e-8 && p2 > 10)) failures.push(`pressuresTs ${p1} ${p2}`);
if (!Number.isNaN(m.f64.pressuresTs(700, direct.s)[1])) failures.push('pressuresTs one state: second is not NaN');
if (Math.abs(m.f64.neutralPh(10, 400) - m.f64.ionizationPkwPt(10, 400) / 2) > 1e-15) failures.push('neutralPh');
if (!Number.isFinite(m.f64.ionizationPkwSaturatedLiquid(300))) failures.push('ionizationPkwSaturatedLiquid');

// One invalid input for each function gives a SteamError in both precisions.
const bad = [
  ['statePx', [1, 1.5], 'out_of_range', 'x'],
  ['stateTx', [Number.NaN, 0.5], 'invalid_input', 't'],
  ['stateTs', [200, 1], 'out_of_range', 't'],
  ['stateTv', [300, -1], 'invalid_input', 'v'],
  ['stateTrho', [300, 0], 'invalid_input', 'rho'],
  ['statePv', [10, 0], 'invalid_input', 'v'],
  ['stateHs', [Number.NaN, 1], 'invalid_input', 'h'],
  ['pressuresTs', [200, 1], 'out_of_range', 't'],
  ['ionizationPkw', [273, 1000], 'out_of_range', 't'],
  ['ionizationPkwPt', [0, 300], 'out_of_range', 'p'],
  ['ionizationPkwSaturatedLiquid', [700, 0].slice(0, 1), 'out_of_range', 't'],
  ['neutralPh', [0, 300], 'out_of_range', 'p'],
  ['property', [99, 1, 10, 0, 700], 'invalid_input', 'output'],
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
try {
  m.f64.propertyText('bogus', 'P', 1, 'T', 400);
  failures.push('propertyText bogus: no SteamError');
} catch (e) {
  if (!(e instanceof steam.SteamError) || e.input !== 'output') failures.push(`propertyText bogus: ${e.message}`);
}

if (failures.length > 0) {
  for (const f of failures.slice(0, 40)) console.error(`pairs: ${f}`);
  process.exit(1);
}
console.log(`pairs: ${rows.length} states, ${checks + grid} pKw values and ${bad.length + 1} invalid inputs pass`);
