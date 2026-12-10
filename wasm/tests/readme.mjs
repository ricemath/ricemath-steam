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
const SECTIONS = ['# @ricemath/steam', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

/** Returns the first js code block under "## Example (Node)" as {code, expected}. */
function nodeExample(text) {
  const lines = text.split('\n');
  const start = lines.findIndex((l) => l === '## Example (Node)');
  assert.ok(start >= 0, 'section "## Example (Node)" exists');
  const rest = lines.slice(start + 1);
  const open = rest.findIndex((l) => l === '```js');
  assert.ok(open >= 0, 'a js block follows "## Example (Node)"');
  const close = rest.findIndex((l, i) => i > open && l === '```');
  assert.ok(close > open, 'the js block is closed');
  const body = rest.slice(open + 1, close);
  const mark = body.findIndex((l) => l === '// Output:');
  assert.ok(mark >= 0, 'the block has a line "// Output:"');
  const expected = body.slice(mark + 1).map((l) => l.replace(/^\/\/ ?/, ''));
  return {code: `${body.slice(0, mark).join('\n')}\n`, expected};
}

/** Returns one message per problem of the links, the names and the sections of the text. */
function textProblems(text) {
  const problems = [];
  const lines = text.split('\n');
  lines.forEach((line, i) => {
    if (line.includes('ricemath-steam-rust')) problems.push(`line ${i + 1} names ricemath-steam-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)|(?:^|\s)((?:[a-z]+:\/\/)\S+)/g)) {
      const url = m[1] ?? m[2];
      if (!url.startsWith('https://')) problems.push(`line ${i + 1} has a link that does not start with https://: ${url}`);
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

test('the first Node example prints the output of its comments', () => {
  const wasm = [process.env.RICEMATH_STEAM_WASM, path.join(root, 'target/wasm/steam.wasm'), path.join(jsDir, 'steam.wasm')]
    .find((f) => f && existsSync(f));
  assert.ok(wasm, 'a built steam.wasm exists');
  const {code, expected} = nodeExample(text);
  assert.ok(expected.length > 0);
  const tmp = mkdtempSync(path.join(tmpdir(), 'ricemath-steam-readme-'));
  try {
    copyFileSync(path.join(jsDir, 'steam.js'), path.join(tmp, 'steam.js'));
    copyFileSync(wasm, path.join(tmp, 'steam.wasm'));
    writeFileSync(path.join(tmp, 'example.mjs'), code.replaceAll('\'@ricemath/steam\'', '\'./steam.js\''));
    const out = execFileSync('node', [path.join(tmp, 'example.mjs')], {cwd: tmp, encoding: 'utf8'});
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    rmSync(tmp, {recursive: true, force: true});
  }
});
