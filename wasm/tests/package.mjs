// Packs wasm/js/ with npm pack, installs the tarball offline into a temporary folder, imports
// @ricemath/steam from there, and checks load() with no argument and load(bytes) against the
// recorded fixture results of the native build. Usage: node --test wasm/tests/package.mjs
// The fixture results are RICEMATH_STEAM_RESULTS, else target/wasm/fixture_results.tsv, else made
// with the native example wasm/examples/fixture_results.rs.
import {test} from 'node:test';
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync, mkdirSync} from 'node:fs';
import {tmpdir} from 'node:os';
import path from 'node:path';
import {pathToFileURL} from 'node:url';

const root = path.resolve(import.meta.dirname, '../..');
const jsDir = path.join(root, 'wasm/js');
const pkg = JSON.parse(readFileSync(path.join(jsDir, 'package.json'), 'utf8'));

const cargoText = readFileSync(path.join(root, 'Cargo.toml'), 'utf8');
const rootRepository = /^repository = "([^"]+)"/m.exec(cargoText)?.[1];
const rootVersion = /^version = "([^"]+)"/m.exec(cargoText)?.[1];

/** Returns one message per metadata field that does not match the root Cargo.toml. */
function metadataProblems(p, repository, version) {
  const problems = [];
  if (p.repository?.url !== `git+${repository}.git`) {
    problems.push(`field "repository.url" must be "git+${repository}.git", got "${p.repository?.url}"`);
  }
  if (p.repository?.directory !== 'wasm/js') {
    problems.push(`field "repository.directory" must be "wasm/js", got "${p.repository?.directory}"`);
  }
  if (typeof p.homepage !== 'string' || !p.homepage.startsWith(repository)) {
    problems.push(`field "homepage" must start with "${repository}"`);
  }
  if (typeof p.bugs?.url !== 'string' || !p.bugs.url.startsWith(repository)) {
    problems.push(`field "bugs.url" must start with "${repository}"`);
  }
  if (!Array.isArray(p.keywords) || p.keywords.length === 0) {
    problems.push('field "keywords" must be a non-empty list');
  }
  if (p.version !== version) {
    problems.push(`field "version" must equal the root Cargo.toml version "${version}", got "${p.version}"`);
  }
  return problems;
}

test('package.json metadata names the repository and matches Cargo.toml', () => {
  assert.equal(rootRepository, 'https://github.com/ricemath/ricemath-steam', 'root Cargo.toml field "repository"');
  assert.deepEqual(metadataProblems(pkg, rootRepository, rootVersion), []);
});

test('metadata check fails and names the field for the old repository name', () => {
  const old = structuredClone(pkg);
  old.repository.url = 'git+https://github.com/ricemath/ricemath-steam-rust.git';
  const problems = metadataProblems(old, rootRepository, rootVersion);
  assert.equal(problems.length, 1);
  assert.match(problems[0], /field "repository\.url"/);
});

const view = new DataView(new ArrayBuffer(8));
const hexOf = (x) => {
  view.setFloat64(0, x);
  return view.getBigUint64(0).toString(16).padStart(16, '0');
};
const valueOf = (hex) => {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
};
const flat = (r) => (typeof r === 'number' ? [r] : Array.isArray(r) ? [...r] : Object.values(r));

/** The first f64 fixture row with status 0 and a result. */
function recordedRow() {
  let tsv = process.env.RICEMATH_STEAM_RESULTS || path.join(root, 'target/wasm/fixture_results.tsv');
  if (!existsSync(tsv)) {
    mkdirSync(path.dirname(tsv), {recursive: true});
    const out = execFileSync('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-steam-wasm',
      '--example', 'fixture_results'], {cwd: root, maxBuffer: 1 << 28});
    writeFileSync(tsv, out);
  }
  for (const line of readFileSync(tsv, 'utf8').split('\n')) {
    const f = line.split('\t');
    if (f[0] === 'R' && f[1] === 'f64' && f[6] === '0' && f[5] !== '-' && f[4] !== '-') {
      return {number: Number(f[2]), label: f[3], args: f[4].split(',').map(valueOf), results: f[5].split(',')};
    }
  }
  throw new Error(`no f64 row with status 0 in ${tsv}`);
}

test('npm pack tarball installs offline; load() and load(bytes) give the recorded bits', async () => {
  execFileSync('bash', [path.join(root, 'wasm/build-npm.sh'), '--locked'], {cwd: root, stdio: ['ignore', 'ignore', 'inherit']});
  for (const f of ['steam.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(path.join(jsDir, f)), `build-npm.sh made wasm/js/${f}`);
  }
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.version, rootVersion, 'field "version" must equal the root Cargo.toml version');

  const tmp = mkdtempSync(path.join(tmpdir(), 'ricemath-steam-npm-'));
  try {
    const packed = JSON.parse(execFileSync('npm', ['pack', '--json', '--pack-destination', tmp],
      {cwd: jsDir, encoding: 'utf8'}));
    const files = packed[0].files.map((f) => f.path).sort();
    assert.deepEqual(files, [...pkg.files, 'package.json'].sort(), 'tarball lists exactly "files" and package.json');
    assert.ok(files.includes('steam.wasm'));
    const unpacked = path.join(tmp, 'unpacked');
    mkdirSync(unpacked);
    execFileSync('tar', ['-xzf', path.join(tmp, packed[0].filename), '-C', unpacked]);
    for (const f of files) {
      const text = readFileSync(path.join(unpacked, 'package', f), 'latin1');
      assert.ok(!text.includes('ricemath-steam-rust'), `tarball file "${f}" must not contain "ricemath-steam-rust"`);
    }
    assert.deepEqual(metadataProblems(pkg, rootRepository, rootVersion), [], 'package.json metadata in the tarball');
    const tarball = path.join(tmp, packed[0].filename);

    const app = path.join(tmp, 'app');
    mkdirSync(app);
    writeFileSync(path.join(app, 'package.json'), '{"name": "app", "private": true, "type": "module"}\n');
    execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', tarball],
      {cwd: app, stdio: ['ignore', 'ignore', 'inherit']});
    const installed = path.join(app, 'node_modules/@ricemath/steam');
    const steam = await import(pathToFileURL(path.join(installed, 'steam.js')).href);

    const row = recordedRow();
    const fromPackage = await steam.load();
    const fromBytes = await steam.load(readFileSync(path.join(installed, 'steam.wasm')));
    for (const m of [fromPackage, fromBytes]) {
      assert.equal(m.version, pkg.version);
      const name = m.functionNames[row.number];
      assert.deepEqual(flat(m.f64.call(name, row.args)).map(hexOf), row.results, `${row.label} ${name}`);
    }
  } finally {
    rmSync(tmp, {recursive: true, force: true});
  }
});
