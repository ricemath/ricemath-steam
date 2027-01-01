// Checks wasm/js/README.md: the first "Example (Node)" code block runs on the built module and
// prints the output of its comments; the sections are in order; every link is absolute https.
// Usage: node --test wasm/tests/readme.mjs
// The module is RICEMATH_STEAM_WASM, else target/wasm/steam.wasm, else wasm/js/steam.wasm.
import {test} from 'node:test';
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '../..');
const jsDir = path.join(root, 'wasm/js');
const SECTIONS = ['# @ricemath/steam, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];

/** Returns each js code block that a text block follows, as {code, expected}. */
function examples(text) {
  const blocks = [];
  const lines = text.split('\n');
  for (let i = 0; i < lines.length; i++) {
    if (!lines[i].startsWith('```') || lines[i] === '```') continue;
    const end = lines.findIndex((l, j) => j > i && l === '```');
    blocks.push({lang: lines[i].slice(3), body: lines.slice(i + 1, end), start: i, end});
    i = end;
  }
  const found = [];
  blocks.forEach((b, k) => {
    const next = blocks[k + 1];
    if (b.lang === 'js' && next?.lang === 'text' && next.start === b.end + 2) found.push({code: `${b.body.join('\n')}\n`, expected: next.body});
  });
  return found;
}

/** Returns one message per problem of the links, the names and the sections of the text. */
function textProblems(text) {
  const problems = [];
  const lines = text.split('\n');
  lines.forEach((line, i) => {
    if (line.includes('ricemath-steam-rust')) problems.push(`line ${i + 1} names ricemath-steam-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)|(?:^|\s)((?:[a-z]+:\/\/)\S+)/g)) {
      const url = m[1] ?? m[2];
      if (!url.startsWith('https://') && !url.startsWith('#')) problems.push(`line ${i + 1} has a link that does not start with https://: ${url}`);
    }
  });
  let at = -1;
  for (const s of SECTIONS) {
    const next = lines.findIndex((l, i) => i > at && l === s);
    if (next < 0) problems.push(`section "${s}" is missing or out of order`);
    else at = next;
  }
  return problems;
}

const text = readFileSync(path.join(jsDir, 'README.md'), 'utf8');

test('the sections are in order and every link is https', () => {
  assert.deepEqual(textProblems(text), []);
});

test('a line that names ricemath-steam-rust fails and is named', () => {
  const problems = textProblems(`${text}\nSee https://github.com/ricemath/ricemath-steam-rust/x\n`);
  assert.ok(problems.some((p) => /^line \d+ names ricemath-steam-rust/.test(p)));
});

test('a link without https fails', () => {
  assert.ok(textProblems(`${text}\n[x](docs/wasm.md)\n`).length > 0);
});

test('each example prints the text block after it', () => {
  const wasm = [process.env.RICEMATH_STEAM_WASM, path.join(root, 'target/wasm/steam.wasm'), path.join(jsDir, 'steam.wasm')]
    .find((f) => f && existsSync(f));
  assert.ok(wasm, 'a built steam.wasm exists');
  const all = examples(text);
  // Two quick-start programs and one example for each of the 30 functions.
  assert.ok(all.length >= 32, `found ${all.length} examples`);
  const tmp = mkdtempSync(path.join(tmpdir(), 'ricemath-steam-readme-'));
  try {
    copyFileSync(path.join(jsDir, 'steam.js'), path.join(tmp, 'steam.js'));
    copyFileSync(path.join(jsDir, 'forms.js'), path.join(tmp, 'forms.js'));
    copyFileSync(wasm, path.join(tmp, 'steam.wasm'));
    const prelude = 'import {load, SteamError} from \'./steam.js\';\nconst steam = await load();\nvoid SteamError;\n';
    all.forEach(({code, expected}, i) => {
      const body = code.trimStart().startsWith('import') ? code : prelude + code;
      writeFileSync(path.join(tmp, `example${i}.mjs`), body.replaceAll('\'@ricemath/steam\'', '\'./steam.js\''));
      const out = execFileSync('node', [path.join(tmp, `example${i}.mjs`)], {cwd: tmp, encoding: 'utf8'});
      assert.deepEqual(out.trimEnd().split('\n'), expected, `example ${i}`);
    });
  } finally {
    rmSync(tmp, {recursive: true, force: true});
  }
});

test('each function of the declarations has its own section', () => {
  const declared = [...readFileSync(path.join(jsDir, 'steam.d.ts'), 'utf8').match(/export interface Functions(?: extends \w+)? \{([^}]+)\}/)[1]
    .matchAll(/^ {2}(\w+)\(/gm)].map((m) => m[1]).filter((n, i, a) => n !== 'call' && a.indexOf(n) === i);
  const headers = new Set([...text.matchAll(/^### `(\w+)`$/gm)].map((m) => m[1]));
  assert.deepEqual([...headers].sort(), declared.sort());
  for (const n of declared) {
    const start = text.indexOf(`### \`${n}\``);
    const body = text.slice(start, text.indexOf('\n### ', start + 4) < 0 ? undefined : text.indexOf('\n### ', start + 4));
    for (const label of ['**In plain words:**', '**Call:**', '**Inputs:**', '**Result:**', '**Errors:**', '**Example:**', '**Method:**']) {
      assert.ok(body.includes(label), `${n} has ${label}`);
    }
  }
});
