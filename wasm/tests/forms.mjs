// Checks the number forms of the JavaScript package against docs/number-forms.tsv: each form of
// each function is called once with the example of the list and compared with the plain function.
// Also: 2^53 + 1, a zero denominator, a value above the range of f32, and the coverage of the list.
// Usage: node forms.mjs <module.wasm>
import {readFileSync} from 'node:fs';
import {pathToFileURL} from 'node:url';
import assert from 'node:assert/strict';
import path from 'node:path';

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error('usage: node forms.mjs <module.wasm>');
  process.exit(1);
}
const root = path.resolve(import.meta.dirname, '../..');
const steam = await import(pathToFileURL(path.join(root, 'wasm/js/steam.js')).href);
const {forms} = await import(pathToFileURL(path.join(root, 'wasm/js/forms.js')).href);
const m = await steam.load(readFileSync(wasmPath));

const lines = readFileSync(path.join(root, 'docs/number-forms.tsv'), 'utf8').trimEnd().split('\n');
const head = lines[0].split('\t');
const rows = new Map(lines.slice(1).map((l) => {
  const cells = l.split('\t');
  return [cells[1], Object.fromEntries(head.map((h, i) => [h, cells[i] ?? '']))];
}));
const camel = (name) => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const propertyCode = {Temperature: 0, Pressure: 1, Enthalpy: 2, Entropy: 3, Volume: 4, Density: 5};

/** Split an example of the list into arguments: numbers as text, codes as numbers or strings. */
function exampleArgs(name, example) {
  return example.split(',').map((x) => x.trim()).map((x) => {
    if (x.startsWith('"')) return x.slice(1, -1);
    if (x.startsWith('Property::')) return propertyCode[x.slice(10)];
    // A product in the example is taken as the number that it gives (its shortest text).
    return String(x.replace('_f64', '').replaceAll('_', '').split('*').reduce((a, y) => a * Number(y), 1));
  });
}
/** A decimal text as an exact fraction. */
function exact(text) {
  const [whole, frac = ''] = text.split('.');
  const num = BigInt(whole + frac);
  if (num < 2n ** 53n && num > -(2n ** 53n)) return {num, den: 10n ** BigInt(frac.length)};
  // Too many digits for a number: use the whole number over a power of 2 that gives the same number.
  let shift = 0;
  let value = Number(text);
  while (!Number.isInteger(value)) { value *= 2; shift++; }
  return {num: BigInt(value), den: 2n ** BigInt(shift)};
}
const isReal = (mask, i) => mask[i] === '1';

/** The result of a call, or its error code. */
function outcome(call) {
  try {
    return {value: call()};
  } catch (error) {
    return {code: error.code, input: error.input};
  }
}

let checked = 0;
let good = 0;
for (const [member, name, count, mask, kinds] of forms) {
  const row = rows.get(name);
  const args = exampleArgs(name, row.example);
  assert.equal(args.length, count, `${name}: the example has ${args.length} arguments`);
  const plain = args.map((a, i) => (isReal(mask, i) ? Number(a) : a));
  // The example of the Rust function can have another argument order or a value that the
  // function refuses: then the form must give the same error as the plain function.
  const same = (label, form, plainCall) => {
    const got = outcome(form);
    assert.deepEqual(got, outcome(plainCall), label);
    if ('value' in got) good++;
  };
  for (const kind of kinds.split(',')) {
    if (kind === 'f32') {
      const narrowed = plain.map((a, i) => (isReal(mask, i) ? Math.fround(a) : a));
      same(`${member}F32`, () => m.f64[`${member}F32`](...plain), () => m.f32[member](...narrowed));
      const got = outcome(() => m.f64[`${member}F32`](...plain));
      if (typeof got.value === 'number') assert.equal(Math.fround(got.value), got.value, `${member}F32 is single precision`);
    } else if (kind === 'ratio') {
      same(`${member}Ratio`, () => m.f64[`${member}Ratio`](...args.map((a, i) => (isReal(mask, i) ? exact(a) : a))),
        () => m.f64[member](...plain));
      same(`${member}Ratio mixed`, () => m.f64[`${member}Ratio`](...args.map((a, i) => {
        if (!isReal(mask, i)) return a;
        const e = exact(a);
        return e.den === 1n ? e.num : e;
      })), () => m.f64[member](...plain));
    } else {
      const whole = args.map((a, i) => (isReal(mask, i) ? BigInt(Math.trunc(Number(a))) : a));
      same(`${member}I64`, () => m.f64[`${member}I64`](...whole),
        () => m.f64[member](...whole.map((a, i) => (isReal(mask, i) ? Number(a) : a))));
    }
    checked++;
  }
}

assert.ok(good >= checked, `only ${good} of ${checked} form calls gave a value`);

// The coverage: each form of the list is there, and no other form is.
for (const [name, row] of rows) {
  const member = camel(name);
  for (const [column, ending] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
    const there = typeof m.f64[`${member}${ending}`] === 'function';
    const inList = typeof m.f64[member] === 'function' && row[column] !== '-' && row[column] !== '';
    assert.equal(there, inList, `${name}: form ${column} is ${there ? 'there' : 'absent'}, the list says ${row[column]}`);
  }
}

// 2^53 + 1 is an error; 2^53 is exact.
const big = 2n ** 53n + 1n;
assert.throws(() => m.f64.b23PressureRatio(big), {code: 'invalid_input'});
assert.throws(() => m.f64.b23PressureRatio({num: big, den: 1n}), {code: 'invalid_input'});
assert.throws(() => m.f64.b23PressureI64(big), {code: 'invalid_input'});
assert.deepEqual(outcome(() => m.f64.b23PressureRatio(2n ** 53n)), outcome(() => m.f64.b23Pressure(2 ** 53)));
// A bigint outside the 64-bit range is an error.
assert.throws(() => m.f64.b23PressureRatio(2n ** 63n), {code: 'invalid_input'});
assert.throws(() => m.f64.b23PressureRatio(-(2n ** 63n) - 1n), {code: 'invalid_input'});
// A denominator of 0 is an error.
assert.throws(() => m.f64.b23PressureRatio({num: 1n, den: 0n}), {code: 'invalid_input'});
// A number is not a ratio input, a bigint is not an f32 input.
assert.throws(() => m.f64.b23PressureRatio(700), {code: 'bad_call'});
assert.throws(() => m.f64.b23PressureF32(700n), {code: 'bad_call'});
// A value above the range of f32 is an error, not a value.
assert.throws(() => m.f64.b23PressureF32(1e39), steam.SteamError);
assert.throws(() => m.f64.b23PressureF32(700, 1), {code: 'bad_call'});
console.log(`forms: ${checked} forms checked`);
