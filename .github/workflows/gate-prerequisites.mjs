// Proves the gate fails closed before a build, and that workflow actions are pinned.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const gatePath = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const gate = readFileSync(gatePath, 'utf8');
const toolMatch = gate.match(/^require_tools (.+)$/m);
const targetMatch = gate.match(/for target in ([^;]+); do/);
if (!toolMatch || !targetMatch) throw new Error('prerequisite lists not found in tools/gate.sh');
const tools = toolMatch[1].trim().split(/\s+/);
const targets = targetMatch[1].trim().split(/\s+/);
const prefix = gate.slice(0, gate.indexOf('step "crates.io package: unpack'));
const pinMessage = 'workflow action must use a full commit hash and tag comment';

function stubBody(tool, opts) {
  if (tool === 'cargo') {
    const deny = opts.component ? `if [[ "$1" == ${opts.component} && "$2" == --version ]]; then exit 1; fi\n` : '';
    return `${deny}if [[ "$1" == fmt || "$1" == clippy ]] && [[ "$2" == --version ]]; then exit 0; fi\necho "unexpected cargo invocation" >&2\nexit 73\n`;
  }
  if (tool === 'rustup') {
    if (opts.rustupFails) return 'exit 9\n';
    if (opts.missingToolchain) return `if [[ "$1" == toolchain ]]; then exit 0; fi\nprintf '%s\\n' ${targets.join(' ')}\n`;
    const installed = targets.filter((name) => name !== opts.missingTarget);
    return `if [[ "$1" == toolchain ]]; then printf '%s\\n' 1.85.0-test stable-test; else printf '%s\\n' ${installed.join(' ')}; fi\n`;
  }
  if (tool === 'perl' && opts.missingModule) {
    return `if [[ "$1" == "-M${opts.missingModule}" ]]; then exit 1; fi\nexit 0\n`;
  }
  if (tool === 'python3' && opts.missingPythonModule) return `if [[ "$2" == "import ${opts.missingPythonModule}" ]]; then exit 1; fi\nexit 0\n`;
  if (tool === 'Rscript' && opts.missingRPackage) return `if [[ "$2" == "library(${opts.missingRPackage})" ]]; then exit 1; fi\nexit 0\n`;
  return 'exit 0\n';
}

// HOME and PATH point at the temporary folder. Tool and target cases run the real gate.
function run(opts) {
  const dir = mkdtempSync(join(tmpdir(), 'steam-gate-'));
  try {
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    for (const tool of tools) {
      if (tool === opts.missingTool || opts.missingTools?.includes(tool)) continue;
      const folder = tool === 'gnatcheck' && opts.gnatcheckInOwnFolder ? join(dir, '.local/opt/gnatcheck/gate-bin') : bin;
      mkdirSync(folder, { recursive: true });
      const path = join(folder, tool);
      writeFileSync(path, `#!/bin/bash\n${stubBody(tool, opts)}`);
      chmodSync(path, 0o755);
    }
    for (const name of ['@types/node', 'typescript-eslint'].filter((name) => name !== opts.missingNodeModule)) mkdirSync(join(dir, '.local/share/ricemath-js-tools/node_modules', name), { recursive: true });
    mkdirSync(join(dir, 'gpr'));
    writeFileSync(join(dir, 'gpr/aunit.gpr'), '');
    let script = gatePath;
    if (opts.prefixOnly) {
      // The retired-runner step calls grep; PATH holds only the stubs, so link the real grep in.
      const realGrep = '/usr/bin/grep';
      if (realGrep) { unlinkSync(join(bin, 'grep')); symlinkSync(realGrep, join(bin, 'grep')); }
      mkdirSync(join(dir, 'tools'));
      script = join(dir, 'tools/gate.sh');
      writeFileSync(script, prefix);
      writeFileSync(join(dir, 'Cargo.toml'), 'rust-version = "1.85"\n');
      if (opts.workflow !== undefined) {
        mkdirSync(join(dir, '.github/workflows'), { recursive: true });
        writeFileSync(join(dir, '.github/workflows/ci.yml'), opts.workflow);
      }
    }
    return spawnSync('/bin/bash', [script], {
      cwd: dir,
      env: { HOME: dir, PATH: bin, GPR_PROJECT_PATH: join(dir, 'gpr') },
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

test('prerequisite block includes the build and lint tools actually started', () => {
  assert.deepEqual(tools, [
    'aarch64-linux-gnu-gcc', 'qemu-aarch64', 'ar', 'as', 'awk', 'basename', 'bash', 'c++',
    'cargo', 'cat', 'cc', 'clang-tidy', 'cmp', 'cobc', 'cp', 'cppcheck',
    'cut', 'diff', 'dirname', 'dotnet', 'env', 'eslint', 'find', 'g++',
    'gcc', 'gfortran', 'git', 'gnatcheck', 'go', 'gofmt', 'gofumpt', 'goimports',
    'golangci-lint', 'gprbuild', 'grep', 'gzip', 'head', 'jar', 'java', 'javac',
    'javadoc', 'kotlinc', 'ld', 'ln', 'make', 'maturin', 'mh_lint', 'mh_metric',
    'mh_style', 'mkdir', 'mkoctfile', 'mktemp', 'mv', 'nice', 'nm', 'node',
    'npm', 'octave', 'perl', 'perlcritic', 'perltidy', 'php', 'pkg-config', 'podchecker',
    'prettier', 'prove', 'python3', 'R', 'Rscript', 'readlink', 'rm', 'rmdir',
    'ruff', 'rustc', 'rustup', 'sed', 'sh', 'sleep', 'sort', 'staticcheck',
    'swift', 'swiftc', 'tail', 'tar', 'tee', 'touch', 'tr', 'tsc',
    'uname', 'wc', 'wine', 'x86_64-w64-mingw32-gcc', 'xargs',
  ]);
  assert.equal(new Set(tools).size, tools.length);
  assert.deepEqual(targets, ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu']);
});

// Given several absent executables, when the preflight runs, then it names all before building.
test('all missing tools are reported together', () => {
  const result = run({ missingTools: ['npm', 'maturin', 'gnatcheck'] });
  for (const name of ['npm', 'maturin', 'gnatcheck']) assertFailure(result, `MISSING TOOL: ${name}`);
});

test('gnatcheck is found in its tool folder before preflight', () => {
  const result = run({ prefixOnly: true, gnatcheckInOwnFolder: true });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('missing tools, targets and modules are collected in one failure', () => {
  const result = run({ missingTools: ['npm', 'maturin'], missingTarget: targets[0], missingModule: 'Test2::V0', missingPythonModule: 'pytest', missingRPackage: 'testthat', component: 'clippy' });
  for (const name of ['npm', 'maturin', `Rust target ${targets[0]}`, 'Perl module Test2::V0', 'Python module pytest', 'R package testthat', 'Rust component clippy']) assertFailure(result, `MISSING TOOL: ${name}`);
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
    assertFailure(run({ missingTool: tool }), `MISSING TOOL: ${tool}`);
  });
}

for (const target of targets) {
  test(`missing Rust target ${target} fails before cargo`, () => {
    assertFailure(run({ missingTarget: target }), `MISSING TOOL: Rust target ${target}`);
  });
}

test('failing rustup reports that installed targets cannot be listed', () => {
  assertFailure(run({ rustupFails: true }), 'cannot list installed Rust targets');
});

for (const moduleName of ['FFI::Platypus', 'Test2::V0']) {
  test(`missing Perl module ${moduleName} fails before cargo`, () => {
    assertFailure(run({ missingModule: moduleName }), `MISSING TOOL: Perl module ${moduleName}`);
  });
}

for (const module of ['pytest', 'pip', 'venv']) {
  test(`missing Python module ${module} fails before cargo`, () => {
    assertFailure(run({ missingPythonModule: module }), `MISSING TOOL: Python module ${module}`);
  });
}
for (const name of ['testthat', 'codetools']) {
  test(`missing R package ${name} fails before cargo`, () => {
    assertFailure(run({ missingRPackage: name }), `MISSING TOOL: R package ${name}`);
  });
}
for (const name of ['@types/node', 'typescript-eslint']) {
  test(`missing Node module ${name} fails before cargo`, () => {
    assertFailure(run({ missingNodeModule: name }), `MISSING TOOL: Node module ${name}`);
  });
}
test('missing Rust toolchains fail before cargo', () => {
  const result = run({ missingToolchain: true });
  for (const name of ['1.85', 'stable']) assertFailure(result, `MISSING TOOL: Rust toolchain ${name}`);
});


test('missing rustfmt fails before a build', () => {
  assertFailure(run({ component: 'fmt' }), 'MISSING TOOL: Rust component rustfmt');
});

test('missing clippy fails before a build', () => {
  assertFailure(run({ component: 'clippy' }), 'MISSING TOOL: Rust component clippy');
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

const retiredMessage = 'workflow names a retired macOS runner';

test('a workflow that names macos-13 fails the retired runner step', () => {
  assertFailure(run({ prefixOnly: true, workflow: '    runs-on: macos-13\n' }), retiredMessage);
});

test('a workflow that names macos-14 fails the retired runner step', () => {
  assertFailure(run({ prefixOnly: true, workflow: '    runs-on: macos-14\n' }), retiredMessage);
});

test('workflows that name macos-15-intel and macos-15 pass the retired runner step', () => {
  const result = run({ prefixOnly: true, workflow: '    - os: macos-15-intel\n    - os: macos-15\n' });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

// Given the gate scripts, when inspected, then missing dependencies never produce SKIPPED.
test('gate and called shell scripts contain no SKIPPED dependency paths', () => {
  const paths = ['tools/lint.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh', 'csharp/pack.sh'];
  for (const path of ['tools/gate.sh', ...paths]) {
    const text = readFileSync(new URL('../../' + path, import.meta.url), 'utf8');
    assert.equal(text.includes('SKIPPED'), false, path);
  }
  for (const legacy of ['have_go', 'xll_ready', 'have()']) assert.equal(gate.includes(legacy), false);
  assert.equal(gate.includes('minimum Rust version check was NOT run'), false);
  assert.equal(gate.includes('import maturin'), false);
  const race = gate.slice(gate.indexOf('step "Go: tests'), gate.indexOf('step "Go: cross'));
  assert.equal(race.includes('CGO_ENABLED=0'), false);
  assert.ok(race.includes('CGO_ENABLED=1'));
  assert.equal(gate.split('\n').filter((line) => line.includes('rustup target list')).length, 1);
});

// Given a standalone language gate and no compiler, when it starts, then it fails before building.
for (const [folder, name] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet'], ['csharp', 'dotnet']]) {
  test(`${folder} script rejects its missing tool`, () => {
    const dir = mkdtempSync(join(tmpdir(), 'steam-language-gate-'));
    try {
      mkdirSync(join(dir, folder));
      mkdirSync(join(dir, 'bin'));
      symlinkSync('/usr/bin/dirname', join(dir, 'bin/dirname'));
      const filename = folder === 'csharp' ? 'pack.sh' : 'gate.sh';
      const script = join(dir, folder, filename);
      writeFileSync(script, readFileSync(new URL(`../../${folder}/${filename}`, import.meta.url)));
      const result = spawnSync('/bin/bash', [script], {
        cwd: dir, env: { HOME: dir, PATH: join(dir, 'bin') }, encoding: 'utf8', timeout: 5000,
      });
      assertFailure(result, `MISSING TOOL: ${name}`);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
}

test('maturin Python module and build module are not prerequisites', () => {
  const result = run({ prefixOnly: true, missingPythonModule: 'maturin' });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(gate.includes('import build'), false);
  const sdist = readFileSync(new URL('../../tools/python/sdist_install_check.sh', import.meta.url), 'utf8');
  assert.ok(sdist.includes("-c 'import maturin'"));
  assert.ok(sdist.includes('maturin build --release --offline'));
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

const gateImage = 'ghcr.io/ricemath/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9';

test('ci workflow runs the gate on push and pull request with pinned actions', () => {
  const ci = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(ci, /^name: gate$/m);
  assert.match(ci, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\n/m);
  assert.match(ci, /^permissions:\n  contents: read$/m);
  assert.match(ci, /^    runs-on: ubuntu-24\.04$/m);
  assert.ok(ci.includes('bash .github/workflows/gate-setup.sh'));
  assert.ok(ci.includes('node --test .github/workflows/gate-prerequisites.mjs'));
  assert.ok(ci.includes('nice -n 10 tools/gate.sh'));
  const uses = ci.split('\n').filter((line) => line.includes('uses:'));
  assert.equal(uses.length, 1);
  for (const line of uses) {
    assert.match(line, /^      - uses: [A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+@[0-9a-f]{40} # \S/);
  }
});

test('the gate job uses the shared image by its sha256 digest', () => {
  const ci = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.ok(ci.includes(`image: ${gateImage}`));
  assert.equal(ci.includes('ghcr.io/ricemath/ricemath-gate:'), false);
});

test('the gate checkout has fetch-depth 0', () => {
  const ci = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(ci, /fetch-depth: 0/);
});

test('the gate job marks the workspace as a safe directory', () => {
  const ci = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.ok(ci.includes('git config --global --add safe.directory "$GITHUB_WORKSPACE"'));
});

test('gate setup installs no tool and fetches each tracked lockfile', () => {
  const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
  const syntax = spawnSync('bash', ['-n', new URL('./gate-setup.sh', import.meta.url).pathname], { encoding: 'utf8' });
  assert.equal(syntax.status, 0, syntax.stderr);
  for (const word of ['apt-get', 'apt install', 'rustup', 'npm install', 'pip install', 'go install', 'cargo install', 'curl ', 'wget ', 'sudo']) {
    assert.equal(setup.includes(word), false, `setup installs a tool: ${word}`);
  }
  assert.ok(setup.includes("git ls-files '*Cargo.lock'"));
  assert.ok(setup.includes('cargo fetch --locked --manifest-path'));
});

test('every workflow job that runs the gate uses the shared image', () => {
  const dir = fileURLToPath(new URL('./', import.meta.url));
  const runners = readdirSync(dir).filter((name) => name.endsWith('.yml') && readFileSync(join(dir, name), 'utf8').includes('tools/gate.sh'));
  assert.ok(runners.includes('ci.yml'));
  for (const name of runners) {
    const text = readFileSync(join(dir, name), 'utf8');
    assert.ok(text.includes(`image: ${gateImage}`), name);
    assert.match(text, /fetch-depth: 0/, name);
    assert.ok(text.includes('git config --global --add safe.directory "$GITHUB_WORKSPACE"'), name);
    assert.equal(text.includes('dtolnay/rust-toolchain'), false, name);
    assert.equal(text.includes('actions/setup-node'), false, name);
    assert.equal(text.includes('actions/setup-go'), false, name);
  }
});

function runVersionCheck(pythonVersion) {
  const marker = "python3 -I - <<'VERSIONPY'\n";
  const from = gate.indexOf(marker);
  const end = gate.indexOf('\nVERSIONPY\n', from);
  assert.ok(from >= 0 && end >= 0, 'version step is missing');
  const dir = mkdtempSync(join(tmpdir(), 'steam-version-'));
  try {
    const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
    let pyproject = readFileSync(new URL('../../python/pyproject.toml', import.meta.url), 'utf8');
    if (pythonVersion) pyproject = pyproject.replace(/^version = ".*"$/m, `version = "${pythonVersion}"`);
    mkdirSync(join(dir, 'python'));
    writeFileSync(join(dir, 'Cargo.toml'), cargo);
    writeFileSync(join(dir, 'python/pyproject.toml'), pyproject);
    const script = join(dir, 'check_version.py');
    writeFileSync(script, gate.slice(from + marker.length, end + 1));
    return spawnSync('python3', ['-I', script], { cwd: dir, encoding: 'utf8', timeout: 5000 });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test('equal crate and Python versions pass the version step', () => {
  const result = runVersionCheck();
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('a Python version that differs from the crate version fails the version step', () => {
  const result = runVersionCheck('9.9.9');
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /python\/pyproject\.toml version 9\.9\.9 differs from Cargo\.toml version/);
});

function packageCheckSource() {
  const marker = "python3 -I - <<'PY'\n";
  const start = gate.indexOf('step "crates.io package: file list and size"');
  assert.ok(start >= 0, 'crates.io package step is missing');
  const from = gate.indexOf(marker, start);
  assert.ok(from >= 0, 'crates.io package step must run python3 -I');
  const bodyStart = from + marker.length;
  const end = gate.indexOf('\nPY\n', bodyStart);
  assert.ok(end >= 0, 'crates.io package python block is not closed');
  return gate.slice(bodyStart, end + 1);
}

const repoRoot = fileURLToPath(new URL('../..', import.meta.url));

// cargo waits on the shared package cache lock when another cargo runs in the gate, so the
// listing is read once, with a timeout long enough to wait for that lock.
let cachedRepositoryList;
function repositoryList() {
  if (cachedRepositoryList === undefined) {
    const listed = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: repoRoot,
      encoding: 'utf8',
      timeout: 120000,
    });
    assert.equal(listed.status, 0, listed.stderr);
    cachedRepositoryList = listed.stdout.split('\n').filter((line) => line.trim() !== '');
  }
  return [...cachedRepositoryList];
}

// The step runs in a temporary folder; a stub cargo prints `list` or exits with `exitCode`.
function withPackageStub(list, exitCode = 0) {
  const dir = mkdtempSync(join(tmpdir(), 'steam-package-'));
  try {
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    writeFileSync(join(dir, 'list.txt'), `${list.join('\n')}\n`);
    const stub = exitCode === 0 ? `cat "${join(dir, 'list.txt')}"\n` : `echo "stub failure" >&2\nexit ${exitCode}\n`;
    writeFileSync(join(bin, 'cargo'), `#!/bin/bash\n${stub}`);
    chmodSync(join(bin, 'cargo'), 0o755);
    const script = join(dir, 'check_package.py');
    writeFileSync(script, packageCheckSource());
    return spawnSync('python3', ['-I', script], {
      cwd: dir,
      encoding: 'utf8',
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
      timeout: 10000,
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test('the package list of this repository passes the crates.io step', () => {
  const result = withPackageStub(repositoryList());
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes\n$/);
});

test('an extra path fails the crates.io step and is named', () => {
  const result = withPackageStub([...repositoryList(), 'tools/gate.sh']);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /path not allowed in the package: tools\/gate\.sh/);
});

test('a list without LICENSE-MIT fails the crates.io step', () => {
  const result = withPackageStub(repositoryList().filter((path) => path !== 'LICENSE-MIT'));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required path missing from the package: LICENSE-MIT/);
});

test('a failing cargo fails the crates.io step', () => {
  const result = withPackageStub([], 1);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /cargo package --list failed \(exit 1\)/);
});

// Returns the list of problems of a release workflow text under the trusted publishing contract.
function releaseProblems(release) {
  const problems = [];
  const split = release.indexOf('\n  publish-crate:\n');
  const check = split >= 0 ? release.slice(0, split) : release;
  const publish = split >= 0 ? release.slice(split) : '';
  const secrets = release.split('secrets.').length - 1;
  if (secrets !== 0) problems.push('secrets. must not occur, found ' + secrets);
  const idToken = release.split('id-token: write').length - 1;
  if (idToken !== 1 || !publish.includes('      id-token: write\n')) problems.push('id-token: write must be only in publish-crate');
  if (!publish.includes('    environment: crates-io\n') || check.includes('environment:')) problems.push('environment crates-io must be only in publish-crate');
  const tokenLines = release.split('\n').filter((line) => line.includes('CARGO_REGISTRY_TOKEN'));
  if (tokenLines.length !== 1 || !tokenLines[0].includes('steps.auth.outputs.token')) problems.push('CARGO_REGISTRY_TOKEN must come only from steps.auth.outputs.token');
  const step = publish.match(/ {6}- run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
  if (!step) problems.push('the token is not only in the env of the cargo publish step');
  const semverIndex = publish.indexOf('obi1kenobi/cargo-semver-checks-action@');
  const semverStepStart = publish.lastIndexOf('      - ', semverIndex);
  const nextStep = publish.indexOf('\n      - ', semverIndex);
  const semverStep = publish.slice(semverStepStart, nextStep < 0 ? undefined : nextStep);
  const publishIndex = publish.indexOf('cargo publish');
  if (semverIndex < 0
      || !/uses: obi1kenobi\/cargo-semver-checks-action@[0-9a-f]{40} # \S+/.test(semverStep)
      || !semverStep.includes('package: ricemath-steam')
      || semverIndex > publishIndex) {
    problems.push('publish-crate must check cargo semver compatibility before publishing');
  }
  if (check.includes('tools/gate.sh')) problems.push('check job runs tools/gate.sh');
  for (const line of release.split('\n').filter((text) => text.includes('uses:'))) {
    if (!/^ +(- )?uses: [A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+@[0-9a-f]{40} # \S/.test(line)) problems.push('action is not pinned: ' + line);
  }
  return problems;
}

test('release workflow publishes on a version tag through trusted publishing', () => {
  const release = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
  assert.match(release, /^name: release$/m);
  assert.match(release, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n\npermissions:\n {2}contents: read\n/m);
  assert.deepEqual(releaseProblems(release), []);
  const split = release.indexOf('\n  publish-crate:\n');
  const check = release.slice(release.indexOf('\n  check:\n'), split);
  const publish = release.slice(split);
  assert.ok(publish.includes('    needs: check\n'));
  assert.ok(publish.includes("    if: startsWith(github.ref, 'refs/tags/v')\n"));
  assert.ok(publish.includes('id: exists'));
  assert.ok(publish.includes('curl -sf "https://index.crates.io/${LIB_CRATE_INDEX_PATH}"'));
  assert.equal(publish.match(/if: steps\.exists\.outputs\.found == 'false'/g).length, 3);
  const semverCheck = publish.indexOf('obi1kenobi/cargo-semver-checks-action@ca1782ea2c032f531b2c3fc696c447fa4962536d');
  assert.ok(semverCheck >= 0 && semverCheck < publish.indexOf('cargo publish'));
  assert.ok(publish.includes('rust-lang/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9'));
  assert.ok(check.includes('cargo test --workspace --locked --release'));
  assert.ok(check.includes('cargo package --locked'));
  assert.equal(release.split('\n').filter((line) => line.includes('uses:')).length, 8);
});

test('a release workflow with a stored token, a token in check, id-token in check, no environment or the gate fails the check', () => {
  const release = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
  const stored = release.replace('CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}', 'CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}');
  assert.notEqual(releaseProblems(stored).length, 0);
  const secretInCheck = release.replace('      - run: cargo fetch --locked\n', '      - run: cargo fetch --locked\n      - run: echo ${{ secrets.CARGO_REGISTRY_TOKEN }}\n');
  assert.notEqual(releaseProblems(secretInCheck).length, 0);
  const idInCheck = release.replace('  check:\n    runs-on: ubuntu-24.04\n', '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n');
  assert.notEqual(releaseProblems(idInCheck).length, 0);
  const noEnvironment = release.replace('    environment: crates-io\n', '');
  assert.notEqual(releaseProblems(noEnvironment).length, 0);
  const gateInCheck = release.replace('      - run: cargo package --locked\n', '      - run: cargo package --locked\n      - run: tools/gate.sh\n');
  assert.notEqual(releaseProblems(gateInCheck).length, 0);
  const noSemverCheck = release.replace(/      - name: Compatible with the version on crates\.io\n        if: steps\.exists\.outputs\.found == 'false'\n        uses: obi1kenobi\/cargo-semver-checks-action@[^\n]+\n        with:\n          package: ricemath-steam\n/, '');
  assert.ok(releaseProblems(noSemverCheck).some((problem) => problem.includes('publish-crate')));
});
