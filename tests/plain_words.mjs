import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

const root = new URL('../', import.meta.url);
const read = (name) => readFileSync(new URL(name, root), 'utf8');
const page = read('docs/pages/plain-words/part-1.md');
const required = `call_batch call_batch_stats merge_statistics ionization_pkw
ionization_pkw_pt ionization_pkw_saturated_liquid neutral_ph region3_pt
saturated_liquid_region3 saturated_vapor_region3 saturation_pressure_slope
saturation_temperature_slope vaporization_enthalpy region5_thermal_coefficients
region5_ph region5_ps state_ph state_ps thermal_coefficients_pt quality_ph
quality_ps wet_properties_px steam_state rm_steam_call_batch_stats
rm_steam_stats_merge Statistics.merge rm_steam_summary_merge call_array`.split(/\s+/);
const sections = [...page.matchAll(/^### (\S+)\n\n\*\*In plain words:\*\* (.+)$/gm)];

test('given the function list, when the page is read, then each name has one text', () => {
  assert.ok(page.startsWith('# In plain words, part 1\n'));
  assert.ok(page.includes('[functions.md](../functions.md)'));
  for (const name of required) {
    assert.equal(sections.filter((section) => section[1] === name).length, 1, name);
  }
  assert.equal(sections.length, [...page.matchAll(/^### /gm)].length);
});

test('given each text, when checked, then it is short plain prose without formulas', () => {
  const seen = new Set();
  for (const [, name, text] of sections) {
    assert.match(text, /^(Tells|Gives|Finds|Counts|Answers|Combines) /, name);
    assert.ok(text.split(/\s+/).length <= 45, name);
    const sentences = text.match(/[^.!?]+[.!?]/g) ?? [];
    assert.ok(sentences.length >= 2 && sentences.length <= 3, name);
    assert.match(sentences[1], /Use it/, name);
    assert.doesNotMatch(text, /[\d_=+*/<>`]|\b(?:TODO|TBD|compliant)\b/i, name);
    assert.ok(!seen.has(text.toLowerCase()), name);
    seen.add(text.toLowerCase());
  }
});

test('given the checker, when run, then self-tests and repository coverage pass', () => {
  const result = spawnSync('python3', ['-I', 'tools/check_plain_words.py'], {
    cwd: root, encoding: 'utf8', timeout: 10000,
  });
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^check_plain_words: ok, \d+ function pages\n$/);
  assert.ok(read('tools/gate.sh').includes('for part in tools/gate.d/'));
  assert.match(read('tools/gate.d/96-plain-words.sh'), /^python3 -I tools\/check_plain_words.py$/m);
});
