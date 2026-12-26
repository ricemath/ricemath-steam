// Bulk call of the module: one call for a whole Float64Array (row STEAM-BULK-2-ARRAY-CALLS-IN-THE-
// OTHER-LANGUAGES-2). Usage: node bulk.mjs <module.wasm>
// Scenarios: good rows agree and the bad row is marked; one wasm call for 1000 rows; a constant
// input applies to each row; edge lengths follow the C rule.
import {readFileSync} from 'node:fs';
import {pathToFileURL} from 'node:url';
import path from 'node:path';

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error('usage: node bulk.mjs <module.wasm>');
  process.exit(1);
}
const steam = await import(pathToFileURL(path.resolve(import.meta.dirname, '../js/steam.js')).href);
const m = await steam.load(readFileSync(wasmPath));
const failures = [];
const check = (ok, text) => { if (!ok) failures.push(text); };
const bits = (x) => { const v = new DataView(new ArrayBuffer(8)); v.setFloat64(0, x); return v.getBigUint64(0); };
const calls = () => m.exports.rm_steam_wasm_calculation_calls();
/** The status code of a plain call: 0, or the kind of its error. */
const plain = (f) => {
  try { return [f(), 0]; } catch (e) { return [NaN, e.status % 256]; }
};

check(m.bulkNames.length === 45, `bulk table has ${m.bulkNames.length} functions, want 45`);

// Scenario: good rows agree and the bad row is marked (bad row first and last).
{
  const t = Float64Array.from([-1, 300, 400, 450, 500, 700]);
  const before = calls();
  const r = m.bulk('saturation_pressure', t);
  check(calls() - before === 1, 'one calculation call for the column');
  t.forEach((x, i) => {
    const [want, code] = plain(() => m.f64.saturationPressure(x));
    check(r.status[i] === code, `row ${i}: status ${r.status[i]}, plain ${code}`);
    check(code === 0 ? bits(r.outputs[0][i]) === bits(want) : Number.isNaN(r.outputs[0][i]), `row ${i}: value`);
  });
  check(r.status[0] === 1 && r.status[5] === 2, `codes ${[...r.status]}, want 1 first and 2 last`);
}

// Scenario: one wasm call for 1000 rows.
{
  const t = Float64Array.from({length: 1000}, (_, i) => 280 + 0.3 * i);
  const before = calls();
  const r = m.bulk('saturation_pressure', t);
  check(calls() - before === 1, `1000 rows made ${calls() - before} calculation calls, want 1`);
  check(r.outputs[0].length === 1000 && r.status.length === 1000, 'length of the result');
  const i = 777;
  check(bits(r.outputs[0][i]) === bits(m.f64.saturationPressure(t[i])), 'row 777 bits');
}

// Scenario: a constant input applies to each row.
{
  const rho = Float64Array.from([900, 950, 1000]);
  const r = m.bulk('viscosity', rho, Float64Array.of(400));
  rho.forEach((x, i) => check(bits(r.outputs[0][i]) === bits(m.f64.viscosity(x, 400)), `constant row ${i}`));
  const s = m.bulk('viscosity', Float64Array.of(1000), Float64Array.from([400, 500]));
  check(bits(s.outputs[0][1]) === bits(m.f64.viscosity(1000, 500)), 'constant first input');
}

// Scenario: edge lengths follow the C rule.
{
  const e = m.bulk('saturation_pressure', new Float64Array(0));
  check(e.status.length === 0 && e.outputs[0].length === 0, 'empty column');
  const one = m.bulk('saturation_pressure', Float64Array.of(300));
  check(one.status.length === 1 && bits(one.outputs[0][0]) === bits(m.f64.saturationPressure(300)), 'one row');
  const states = m.bulk('saturated_liquid', Float64Array.from([300, 400]));
  check(states.outputs.length === 10 && bits(states.outputs[1][1]) === bits(m.f64.saturatedLiquid(400).t), 'state columns');
  let error = null;
  const calc = calls();
  try { m.bulk('viscosity', Float64Array.from([900, 950, 1000]), Float64Array.from([400, 500])); } catch (x) { error = x; }
  check(error instanceof steam.SteamError && error.status === steam.STATUS.BAD_CALL, 'lengths 3 and 2 are refused');
  check(calls() - calc === 1, 'the refused call is one call into the module');
  let empty = null;
  try { m.bulk('viscosity', new Float64Array(0), Float64Array.from([400, 500])); } catch (x) { empty = x; }
  check(empty instanceof steam.SteamError, 'lengths 0 and 2 are refused');
  let unknown = null;
  try { m.bulk('no_such_function', Float64Array.of(1)); } catch (x) { unknown = x; }
  check(unknown instanceof steam.SteamError, 'unknown function name is refused');
}

if (failures.length) {
  console.error(failures.join('\n'));
  process.exit(1);
}
console.log('wasm bulk ok');
