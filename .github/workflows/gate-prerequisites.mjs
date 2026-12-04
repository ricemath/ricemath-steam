// Proves the gate fails closed before a build, and that workflow actions are pinned.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const gatePath = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const gate = readFileSync(gatePath, 'utf8');
const toolMatch = gate.match(/for tool in ([^;]+); do\n  require_tool/);
const targetMatch = gate.match(/for target in ([^;]+); do\n  require_target/);
if (!toolMatch || !targetMatch) throw new Error('prerequisite loops not found in tools/gate.sh');
const tools = toolMatch[1].trim().split(/\s+/);
const targets = targetMatch[1].trim().split(/\s+/);
const prefix = gate.slice(0, gate.indexOf('step "fixtures match'));
const pinMessage = 'workflow action must use a full commit hash and tag comment';

function stubBody(tool, opts) {
  if (tool === 'cargo') {
    const deny = opts.component ? `if [[ "$1" == ${opts.component} && "$2" == --version ]]; then exit 1; fi\n` : '';
    return `${deny}if [[ "$1" == fmt || "$1" == clippy ]] && [[ "$2" == --version ]]; then exit 0; fi\necho "unexpected cargo invocation" >&2\nexit 73\n`;
  }
  if (tool === 'rustup') {
    if (opts.rustupFails) return 'exit 9\n';
    const installed = targets.filter((name) => name !== opts.missingTarget);
    return `printf '%s\\n' ${installed.join(' ')}\n`;
  }
  if (tool === 'perl' && opts.missingModule) {
    return `if [[ "$1" == "-M${opts.missingModule}" ]]; then exit 1; fi\nexit 0\n`;
  }
  if (tool === 'python3' && opts.missingPytest) return 'exit 1\n';
  return 'exit 0\n';
}

// HOME and PATH point at the temporary folder. Tool and target cases run the real gate.
function run(opts) {
  const dir = mkdtempSync(join(tmpdir(), 'steam-gate-'));
  try {
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    for (const tool of tools) {
      if (tool === opts.missingTool) continue;
      const path = join(bin, tool);
      writeFileSync(path, `#!/bin/bash\n${stubBody(tool, opts)}`);
      chmodSync(path, 0o755);
    }
    let script = gatePath;
    if (opts.prefixOnly) {
      mkdirSync(join(dir, 'tools'));
      script = join(dir, 'tools/gate.sh');
      writeFileSync(script, prefix);
      if (opts.workflow !== undefined) {
        mkdirSync(join(dir, '.github/workflows'), { recursive: true });
        writeFileSync(join(dir, '.github/workflows/ci.yml'), opts.workflow);
      }
    }
    return spawnSync('/bin/bash', [script], {
      cwd: dir,
      env: { HOME: dir, PATH: bin },
      encoding: 'utf8',
      timeout: 5000,
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function assertFailure(result, message) {
  assert.equal(result.error, undefined, String(result.error));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  const output = `${result.stdout}${result.stderr}`;
  assert.ok(output.includes(message), output);
  assert.equal(output.includes('SKIPPED'), false, output);
  assert.equal(output.includes('GATE GREEN'), false, output);
  assert.equal(output.includes('unexpected cargo invocation'), false, output);
}

test('prerequisite block lists the tools and Rust targets', () => {
  assert.deepEqual(tools, [
    'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go', 'gofumpt', 'goimports',
    'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style', 'mkoctfile', 'node', 'octave', 'perl',
    'perlcritic', 'perltidy', 'podchecker', 'prove', 'python3', 'ruff', 'rustup', 'staticcheck',
    'tsc', 'wine', 'x86_64-w64-mingw32-gcc',
  ]);
  assert.deepEqual(targets, ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu']);
});

// Given the gate's cross builds, when Rust selects this checkout, then all targets are requested.
test('toolchain declares every Rust target required by the gate', () => {
  const toolchain = readFileSync(new URL('../../rust-toolchain.toml', import.meta.url), 'utf8');
  const declared = toolchain.match(/^targets\s*=\s*\[([^\]]*)\]/m);
  assert.ok(declared, 'rust-toolchain.toml must request the gate cross targets');
  const names = Array.from(declared[1].matchAll(/"([^"]+)"/g), (match) => match[1]);
  assert.deepEqual(names.toSorted(), targets.toSorted());
});

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, () => {
    assertFailure(run({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}

for (const target of targets) {
  test(`missing Rust target ${target} fails before cargo`, () => {
    assertFailure(run({ missingTarget: target }), `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}

test('failing rustup reports that installed targets cannot be listed', () => {
  assertFailure(run({ rustupFails: true }), 'cannot list installed Rust targets');
});

for (const moduleName of ['FFI::Platypus', 'Test2::V0']) {
  test(`missing Perl module ${moduleName} fails before cargo`, () => {
    assertFailure(run({ missingModule: moduleName }), `required Perl module ${moduleName} is missing`);
  });
}

test('missing Python module pytest fails before cargo', () => {
  assertFailure(run({ missingPytest: true }), 'required Python module pytest is missing');
});

test('missing rustfmt fails before a build', () => {
  assertFailure(run({ component: 'fmt' }), 'required Rust component rustfmt is missing');
});

test('missing clippy fails before a build', () => {
  assertFailure(run({ component: 'clippy' }), 'required Rust component clippy is missing');
});

test('an unpinned uses line fails the pin step', () => {
  assertFailure(run({ prefixOnly: true, workflow: '    - uses: actions/checkout@v4\n' }), pinMessage);
});

test('a pinned uses line passes the pin step', () => {
  const result = run({ prefixOnly: true, workflow: `    - uses: actions/checkout@${'a'.repeat(40)} # v4\n` });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(`${result.stdout}${result.stderr}`.includes('SKIPPED'), false);
});

test('a pinned uses line with a subpath passes the pin step', () => {
  const result = run({ prefixOnly: true, workflow: `    uses: owner/repo/path@${'ab'.repeat(20)} # v1\n` });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('a short hash fails the pin step', () => {
  assertFailure(run({ prefixOnly: true, workflow: `    - uses: actions/checkout@${'a'.repeat(39)} # v4\n` }), pinMessage);
});

test('a hash without a tag comment fails the pin step', () => {
  assertFailure(run({ prefixOnly: true, workflow: `    - uses: actions/checkout@${'a'.repeat(40)}\n` }), pinMessage);
});

test('no workflow file passes the pin step', () => {
  const result = run({ prefixOnly: true });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('SKIPPED lines name only a repository file that is not there yet', () => {
  const lines = gate.split('\n').filter((line) => line.includes('SKIPPED'));
  const allowed = [
    'SKIPPED: no C files',
    'SKIPPED: no JavaScript files',
    'SKIPPED: excel/tools/addin.mjs is not present',
    'SKIPPED: excel/manifest.xml is not present',
  ];
  assert.equal(lines.length, 5);
  for (const line of lines) {
    assert.ok(allowed.some((item) => line.includes(item)), line);
  }
  assert.equal(gate.includes('have_go'), false);
  assert.equal(gate.includes('xll_ready'), false);
  assert.equal(gate.includes('have()'), false);
  const race = gate.slice(gate.indexOf('step "Go: tests'), gate.indexOf('step "Go: cross'));
  assert.equal(race.includes('SKIPPED'), false);
  assert.equal(race.includes('CGO_ENABLED=0'), false);
  assert.ok(race.includes('CGO_ENABLED=1'));
  const listed = gate.split('\n').filter((line) => line.includes('rustup target list'));
  assert.equal(listed.length, 1);
});

function releaseCheckSource() {
  const marker = "python3 -I - <<'PY'\n";
  const start = gate.indexOf('step "release files: CITATION.cff and .zenodo.json"');
  assert.ok(start >= 0, 'release files step is missing');
  const from = gate.indexOf(marker, start);
  assert.ok(from >= 0, 'release files step must run python3 -I');
  const bodyStart = from + marker.length;
  const end = gate.indexOf('\nPY\n', bodyStart);
  assert.ok(end >= 0, 'release files python block is not closed');
  return gate.slice(bodyStart, end + 1);
}

function withReleaseCopies(mutate) {
  const dir = mkdtempSync(join(tmpdir(), 'steam-release-'));
  writeFileSync(join(dir, 'CITATION.cff'), readFileSync(new URL('../../CITATION.cff', import.meta.url)));
  writeFileSync(join(dir, '.zenodo.json'), readFileSync(new URL('../../.zenodo.json', import.meta.url)));
  if (mutate) mutate(dir);
  const script = join(dir, 'check_release.py');
  writeFileSync(script, releaseCheckSource());
  const result = spawnSync('python3', ['-I', script], { cwd: dir, encoding: 'utf8', timeout: 5000 });
  rmSync(dir, { recursive: true, force: true });
  return result;
}

test('real release files pass the release step', () => {
  const result = withReleaseCopies();
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('a filled doi in .zenodo.json fails the release step', () => {
  const result = withReleaseCopies((dir) => {
    const zenodo = JSON.parse(readFileSync(join(dir, '.zenodo.json'), 'utf8'));
    zenodo.doi = '10.5281/zenodo.1';
    writeFileSync(join(dir, '.zenodo.json'), `${JSON.stringify(zenodo, null, 2)}\n`);
  });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(`${result.stdout}${result.stderr}`, /\.zenodo\.json doi is not empty/);
});

test('a filled doi in CITATION.cff fails the release step', () => {
  const result = withReleaseCopies((dir) => {
    const path = join(dir, 'CITATION.cff');
    writeFileSync(path, `${readFileSync(path, 'utf8').replace(/\s*$/, '')}\ndoi: "10.5281/zenodo.1"\n`);
  });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(`${result.stdout}${result.stderr}`, /CITATION\.cff doi is not empty/);
});

test('an empty doi string in CITATION.cff still passes the release step', () => {
  const result = withReleaseCopies((dir) => {
    const path = join(dir, 'CITATION.cff');
    writeFileSync(path, `${readFileSync(path, 'utf8').replace(/\s*$/, '')}\ndoi: ""\n`);
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('ci workflow runs the gate on push and pull request with pinned actions', () => {
  const ci = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(ci, /^name: gate$/m);
  assert.match(ci, /^on: \[push, pull_request\]$/m);
  assert.match(ci, /^permissions:\n  contents: read$/m);
  assert.match(ci, /^    runs-on: ubuntu-24\.04$/m);
  assert.match(ci, /toolchain: 1\.100\.1/);
  assert.match(ci, /components: clippy, rustfmt/);
  assert.match(ci, /node-version: 22/);
  assert.match(ci, /go-version: '1\.26\.11'/);
  assert.match(ci, /cache: false/);
  assert.ok(ci.includes('bash .github/workflows/gate-setup.sh'));
  assert.ok(ci.includes('node --test .github/workflows/gate-prerequisites.mjs'));
  assert.ok(ci.includes('nice -n 10 tools/gate.sh'));
  const uses = ci.split('\n').filter((line) => line.includes('uses:'));
  assert.equal(uses.length, 4);
  for (const line of uses) {
    assert.match(line, /^      - uses: [A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+@[0-9a-f]{40} # \S/);
  }
});

test('gate setup installs the prerequisite tools and fetches locked crates', () => {
  const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
  const syntax = spawnSync('bash', ['-n', new URL('./gate-setup.sh', import.meta.url).pathname], { encoding: 'utf8' });
  assert.equal(syntax.status, 0, syntax.stderr);
  assert.ok(setup.includes('sudo apt-get install -y build-essential clang-tidy cppcheck gcc-mingw-w64-x86-64 libffi-platypus-perl liboctave-dev libperl-critic-perl libtest2-suite-perl octave perltidy wine wine64'));
  assert.ok(setup.includes('rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu'));
  assert.ok(setup.includes('sudo npm install --global typescript@5.9.3'));
  assert.ok(setup.includes('ruff==0.17.6'));
  assert.ok(setup.includes('pytest==9.2.0'));
  assert.ok(setup.includes('miss_hit==0.9.44'));
  assert.ok(setup.includes('mvdan.cc/gofumpt@v0.8.0'));
  assert.ok(setup.includes('golang.org/x/tools/cmd/goimports@v0.31.0'));
  assert.ok(setup.includes('honnef.co/go/tools/cmd/staticcheck@v0.8.2'));
  assert.ok(setup.includes('github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0'));
  assert.ok(setup.includes('cargo fetch --locked'));
  assert.ok(setup.includes('--manifest-path'));
});
