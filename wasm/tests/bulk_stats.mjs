// Bulk statistics of the wasm call (row STEAM-BULK-5-STATISTICS-IN-A-CALL-OTHER-LANGUAGES-2).
// Usage: node bulk_stats.mjs <module.wasm>
// Scenarios: each statistic equals a second pass over the stored results; no options is the plain
// call; named fields; merge equals the joined input; an unknown key throws; values: false; one call.
import {readFileSync} from 'node:fs';
import {pathToFileURL} from 'node:url';
import path from 'node:path';

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error('usage: node bulk_stats.mjs <module.wasm>');
  process.exit(1);
}
const steam = await import(pathToFileURL(path.resolve(import.meta.dirname, '../js/steam.js')).href);
const m = await steam.load(readFileSync(wasmPath));
const failures = [];
const check = (ok, text) => { if (!ok) failures.push(text); };
const close = (a, b) => Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(a), Math.abs(b));
const calls = () => m.exports.rm_steam_wasm_calculation_calls();
const bits = (x) => { const v = new DataView(new ArrayBuffer(8)); v.setFloat64(0, x); return v.getBigUint64(0); };

// Reference rows: temperatures with a bad row first and last.
const t = Float64Array.from({length: 400}, (_, i) => 270 + 0.9 * i);
const name = 'saturation_pressure';
const limits = [1e5, 1e6, 1e7];
const histogram = [0, 2e7, 8];
const groups = Array.from({length: t.length}, (_, i) => i % 3);

// Second pass over the stored results (test code only).
const second = (vals, status) => {
  const good = [];
  vals.forEach((v, i) => { if (status[i] === 0) good.push([i, v]); });
  const n = good.length;
  const mean = good.reduce((a, [, v]) => a + v, 0) / n;
  const variance = good.reduce((a, [, v]) => a + (v - mean) ** 2, 0) / (n - 1);
  let lo = good[0]; let hi = good[0];
  for (const g of good) { if (g[1] < lo[1]) lo = g; if (g[1] > hi[1]) hi = g; }
  return {n, failed: vals.length - n, mean, variance, lo, hi};
};

// Scenario: every statistic equals the second pass.
{
  const before = calls();
  const r = m.bulk(name, t, {summary: true, limits, histogram, groups});
  check(calls() - before === 1, 'one calculation call for the statistics');
  const st = r.statistics;
  const ref = second(r.outputs[0], r.status);
  check(st.summary.count === ref.n && st.summary.failed === ref.failed, 'count and failed');
  check(close(st.summary.mean, ref.mean), 'mean');
  check(close(st.summary.variance, ref.variance), 'variance');
  check(close(st.summary.stdDev, Math.sqrt(ref.variance)), 'stdDev');
  check(st.summary.min.row === ref.lo[0] && st.summary.min.value === ref.lo[1], 'min and its row');
  check(st.summary.max.row === ref.hi[0] && st.summary.max.value === ref.hi[1], 'max and its row');
  limits.forEach((x, k) => {
    let below = 0; let above = 0;
    r.outputs[0].forEach((v, i) => { if (r.status[i] === 0) { if (v < x) below += 1; else above += 1; } });
    check(st.limits[k].limit === x && st.limits[k].below === below && st.limits[k].atOrAbove === above, `limit ${x}`);
  });
  const counts = new Array(8).fill(0); let hb = 0; let ha = 0;
  r.outputs[0].forEach((v, i) => {
    if (r.status[i] !== 0) return;
    if (v < 0) hb += 1; else if (v >= 2e7) ha += 1; else counts[Math.floor((v / 2e7) * 8)] += 1;
  });
  check(JSON.stringify(st.histogram.counts) === JSON.stringify(counts), 'histogram counts');
  check(st.histogram.below === hb && st.histogram.above === ha && st.histogram.low === 0 && st.histogram.high === 2e7, 'histogram edges');
  check(st.groups.length === 3, 'three groups');
  for (let g = 0; g < 3; g += 1) {
    const idx = [...t.keys()].filter((i) => groups[i] === g && r.status[i] === 0);
    check(st.groups[g].count === idx.length, `group ${g} count`);
    const mean = idx.reduce((a, i) => a + r.outputs[0][i], 0) / idx.length;
    check(close(st.groups[g].mean, mean), `group ${g} mean`);
  }
  check(r.status.some((s) => s !== 0), 'the reference rows hold a failed row');
}

// Scenario: no options and an empty options object return the plain result.
{
  const plain = m.bulk(name, t);
  for (const o of [{}, {summary: false}]) {
    const r = m.bulk(name, t, o);
    check(r.statistics === undefined, 'no statistics without a request');
    check(r.outputs[0].every((v, i) => bits(v) === bits(plain.outputs[0][i])), 'same bits as the plain call');
    check(r.status.every((s, i) => s === plain.status[i]), 'same status');
  }
  const withStats = m.bulk(name, t, {summary: true});
  check(withStats.outputs[0].every((v, i) => bits(v) === bits(plain.outputs[0][i])), 'values unchanged by statistics');
}

// Scenario: named fields.
{
  const s = m.bulk(name, t, {summary: true}).statistics;
  check(['count', 'failed', 'mean', 'variance', 'stdDev', 'min', 'max'].every((k) => k in s.summary), 'summary field names');
  check(['summary', 'limits', 'histogram', 'groups', 'merge'].every((k) => k in s), 'statistics field names');
  check(s.histogram === null && s.limits.length === 0 && s.groups.length === 0, 'unrequested parts are empty');
}

// Scenario: merge equals the statistics of the joined input.
{
  const opts = {summary: true, limits, histogram, groups: groups.slice(0, 200)};
  const a = m.bulk(name, t.slice(0, 200), opts).statistics;
  const b = m.bulk(name, t.slice(200), {...opts, groups, firstRow: 200}).statistics;
  const joined = m.bulk(name, t, {summary: true, limits, histogram, groups}).statistics;
  for (const j of [a.merge(b), m.statsMerge(a, b)]) {
    check(j.summary.count === joined.summary.count && j.summary.failed === joined.summary.failed, 'merge count');
    check(close(j.summary.mean, joined.summary.mean) && close(j.summary.variance, joined.summary.variance), 'merge mean and variance');
    check(j.summary.min.row === joined.summary.min.row && j.summary.max.row === joined.summary.max.row, 'merge min and max');
    check(JSON.stringify(j.limits) === JSON.stringify(joined.limits), 'merge limits');
    check(JSON.stringify(j.histogram) === JSON.stringify(joined.histogram), 'merge histogram');
    check(j.groups.every((g, k) => g.count === joined.groups[k].count), 'merge groups');
  }
  const other = m.bulk(name, t, {summary: true, limits: [1]}).statistics;
  let thrown = null;
  try { a.merge(other); } catch (e) { thrown = e; }
  check(thrown?.kind === 'bad_call' || thrown instanceof steam.SteamError, 'merge of different shapes throws');
}

// Scenario: an unknown key throws a bad_call error, as the other languages refuse an unknown option.
{
  let thrown = null;
  try { m.bulk(name, t, {summary: true, bogus: 1}); } catch (e) { thrown = e; }
  check(thrown instanceof steam.SteamError && /unknown option: bogus/.test(thrown.message), 'unknown key throws bad_call');
}

// Scenario: values: false keeps no result column; all rows failed gives no value statistics.
{
  const r = m.bulk(name, t, {summary: true, values: false});
  check(r.outputs.length === 0 && r.statistics.summary.count > 0, 'values false');
  const bad = m.bulk(name, Float64Array.of(-1, -2), {summary: true}).statistics.summary;
  check(bad.count === 0 && bad.failed === 2 && bad.mean === null && bad.min === null, 'all-failed rows');
}

if (failures.length) {
  console.error(failures.join('\n'));
  process.exit(1);
}
console.log('wasm bulk statistics ok');
