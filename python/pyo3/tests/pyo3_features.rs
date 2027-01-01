//! The pyo3 package and its error classes, by the scenarios of the work packet.
//! Features `pyo3_package` and `pyo3_errors`.
//! The build puts `pyrmathsteam/` (the ctypes package and the compiled `_native_pyo3`) in
//! `target/pyo3-dev/site/`, and builds the release C library that the ctypes layer loads.

use std::env::consts::{DLL_PREFIX as PRE, DLL_SUFFIX as SUF};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// Runs a command in the repository root; the test fails unless it succeeds.
fn run(cmd: &mut Command) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = cmd.current_dir(root).output().expect("command starts");
    let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{text}");
}

/// Builds the module in development mode once, and returns the `site` folder for `PYTHONPATH`.
fn site() -> &'static Path {
    static SITE: OnceLock<PathBuf> = OnceLock::new();
    SITE.get_or_init(|| {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let pyo3 = "--manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3-dev";
        for extra in [pyo3, "--release -p ricemath-steam-capi"] {
            let mut cmd = Command::new(&cargo);
            cmd.args("build --offline --locked -j 2".split(' '))
                .args(extra.split(' '));
            run(cmd.env_remove("CARGO_TARGET_DIR"));
        }
        let dev = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/pyo3-dev");
        let package = dev.join("site/pyrmathsteam");
        fs::create_dir_all(&package).expect("site folder");
        for entry in fs::read_dir(dev.join("../../python/pyrmathsteam")).expect("package folder") {
            let path = entry.expect("entry").path();
            if path.is_file() {
                fs::copy(&path, package.join(path.file_name().expect("name"))).expect("copy");
            }
        }
        let ext = if cfg!(windows) { "pyd" } else { "abi3.so" };
        let built = dev.join(format!("debug/{PRE}_native_pyo3{SUF}"));
        fs::copy(built, package.join(format!("_native_pyo3.{ext}"))).expect("copy");
        dev.join("site")
    })
}

/// Runs `python3 -c code` in the repository root with the development build on `PYTHONPATH`
/// and the release C library in `RICEMATH_STEAM_LIB`.
fn python(code: &str) {
    let lib = site().join(format!("../../release/{PRE}ricemath_steam_capi{SUF}"));
    let mut cmd = Command::new("python3");
    cmd.args(["-c", code])
        .env("PYTHONPATH", site())
        .env("RICEMATH_STEAM_LIB", lib);
    run(cmd.env("PYTHONDONTWRITEBYTECODE", "1"));
}

/// Scenario 'pyo3 package is excluded from the root workspace'.
#[test]
fn pyo3_package_is_excluded_from_the_root_workspace() {
    python(
        r#"
import os, re, subprocess
cmd = [os.environ.get("CARGO", "cargo"), "metadata", "--no-deps", "--offline", "--format-version", "1"]
meta = subprocess.run(cmd, check=True, capture_output=True, text=True).stdout
assert "ricemath-steam-capi" in meta and "pyrmathsteam-native-pyo3" not in meta
table = open("Cargo.toml").read().split("\n[workspace]\n")[1].split("\n[")[0]
assert 'exclude = ["python/pyo3"]' in table.splitlines(), table
"#,
    );
}

/// Scenario 'pyo3 manifest is pinned and linted'.
#[test]
fn pyo3_manifest_is_pinned_and_linted() {
    python(
        r#"
import tomllib
top, pkg = (tomllib.load(open(p, "rb")) for p in ("Cargo.toml", "python/pyo3/Cargo.toml"))
assert pkg["lib"]["crate-type"] == ["cdylib"], pkg["lib"]
dep = pkg["dependencies"]["pyo3"]
assert dep["version"].startswith("=") and dep["version"].count(".") == 2, dep
assert sorted(dep["features"]) == ["extension-module"], dep
assert pkg["features"] == {"default": ["abi3"], "abi3": ["pyo3/abi3-py311"], "free-threaded": []}, pkg["features"]
assert pkg["lints"] == {"workspace": True} and pkg["workspace"]["lints"] == top["workspace"]["lints"]
assert not any("numpy" in n for n in [*pkg["dependencies"], *pkg.get("dev-dependencies", {})])
"#,
    );
}

/// Scenario 'compiled module imports'.
#[test]
fn compiled_module_imports() {
    python(
        r#"
import importlib.machinery as m
import pyrmathsteam._native_pyo3 as n
assert isinstance(n.__loader__, m.ExtensionFileLoader), n.__loader__
assert n.__file__.endswith(tuple(m.EXTENSION_SUFFIXES)) and n.__name__ == "pyrmathsteam._native_pyo3"
"#,
    );
}

/// Scenario 'file set is kept': the base is the parent of the commit that added the package.
/// Only the non-merge commits that touch the pyo3 package count, so that the work of other
/// tasks, merged in from the base branch, is not taken for a change of the pyo3 work.
#[test]
fn file_set_is_kept() {
    python(
        r#"
import pathlib, re, subprocess
git = lambda *a: subprocess.run(["git", *a], check=True, capture_output=True, text=True).stdout
added = git("log", "--diff-filter=A", "--format=%H", "--", "python/pyo3/Cargo.toml").split()
span = [added[-1] + "^..HEAD"] if added else []
own = git("log", "--no-merges", "--format=%H", *span, "--", "python/pyo3").split() if span else []
changed = [p for c in own for p in git("show", "--name-only", "--format=", c).split()]
kept = ("src/", "capi/", "wasm/", "tests/fixtures/", "tools/oracle/")
manifests = {"capi/Cargo.toml", "wasm/Cargo.toml", "wasm/js/package.json"}
# The bulk C call and its header are the work of the bulk task, not of the pyo3 module.
manifests |= {"capi/src/bulk.rs", "capi/include/ricemath_steam_bulk.h"}
# The shared measured-value task changes these two files in the same commit as the pyo3 lock.
manifests |= {"src/float.rs", "src/uncertain.rs"}
# The number-forms task adds the C forms of the numbers in capi/.
manifests |= {"capi/README.md", "capi/include/ricemath_steam.h", "capi/src/generated_numbers.rs", "capi/src/lib.rs", "capi/src/numbers.rs"}
manifests |= {p for p in changed if p.startswith(("capi/tests/", "capi/include/", "capi/src/"))}
assert not [p for p in changed if p.startswith(kept) and p not in manifests], changed
sources = [*pathlib.Path("python/pyo3/src").glob("*.rs"), *pathlib.Path("python/pyo3/src").glob("*.py")]
assert sources and not [p for p in sources if re.search(r"\bunsafe\b(?!_)", p.read_text())]
"#,
    );
}

/// Python helper of both scenarios: the error that the ctypes layer raises for a C status.
const COMMON: &str = r"
import pyrmathsteam._errors as c
import pyrmathsteam._native_pyo3 as n
from pyrmathsteam._native import Detail

def ctypes_error(code, field, reason, values=(0, 0, 0, 0, 0.0, 0.0)):
    s, e, f, i, ev, fv = values
    d = Detail(code=code, set=s, expected=e, found=f, index=i, expected_value=ev,
               found_value=fv, field=field.encode(), reason=reason.encode())
    try:
        c.check(code, d)
    except c.SteamError as err:
        return err
    raise AssertionError(code)

def same(a, b):
    assert type(a).__name__ == type(b).__name__ and str(a) == str(b), (a, b)
    assert vars(a) == vars(b), (vars(a), vars(b))
";

/// Scenario 'error classes match the ctypes layer'.
#[test]
fn error_classes_match_the_ctypes_layer() {
    python(&format!(
        r#"{COMMON}
names = sorted(k for k, v in vars(c).items() if isinstance(v, type) and issubclass(v, c.SteamError))
assert len(names) == 7, names
for name in names:
    a, b = getattr(c, name), getattr(n, name)
    assert [x.__name__ for x in a.__mro__] == [x.__name__ for x in b.__mro__], name
assert {{k: v.__name__ for k, v in c.KINDS.items()}} == {{k: v.__name__ for k, v in n.KINDS.items()}}
for status in (1, 2, 3, 4, 5, 6, 7, 0x102, 0x301, 0x7f05):
    cls = n.KINDS.get(status & 255, n.UnknownError)
    same(ctypes_error(status, "p", "why", (31, 3, 4, 5, 1.5, -2.5)), cls(status, "p", "why", (31, 3, 4, 5, 1.5, -2.5)))
    same(ctypes_error(status, "", "r"), cls(status, "", "r"))
"#
    ));
}

/// Scenario 'each status maps to the same class': a core error through the pyo3 mapping gives
/// the class, fields and message that the ctypes layer gives for the C status of that error.
#[test]
fn each_status_maps_to_the_same_class() {
    python(&format!(
        r"{COMMON}
seen = set()
for status, field, reason, b in n._samples():
    assert type(b) is n.KINDS.get(status & 255, n.UnknownError), status
    same(ctypes_error(status, field, reason), b)
    seen.add(status)
assert {{1, 2, 3}} <= {{s & 255 for s in seen}}, seen
assert any(s >= 256 for s in seen) and any(s < 256 for s in seen), seen
"
    ));
}

/// Python helper of the parity scenarios (features `pyo3_parity` and `pyo3_import`): both layers,
/// the outcome of a call as bits, and a set of inputs that gives results and errors of each kind.
const PARITY: &str = r#"
import dataclasses, inspect, itertools, math, struct
import pyrmathsteam._functions as f
import pyrmathsteam._native_pyo3 as n
import pyrmathsteam._types as ty

def bits(r):
    if isinstance(r, ty.State):
        r = dataclasses.astuple(r)
    if isinstance(r, tuple):
        return tuple(bits(x) for x in r)
    if isinstance(r, ty.Region):
        return ("region", int(r))
    assert type(r) is float, type(r)
    return struct.pack("<d", r)

def outcome(fn, *args, **kwargs):
    try:
        return ("ok", bits(fn(*args, **kwargs)))
    except Exception as e:
        return ("error", type(e).__name__, getattr(e, "status", None), str(e), type(e).__mro__[1].__name__)

VALUES = (math.nan, math.inf, -1.0, 0.0, 0.5, 3.0, 22.064, 300.0, 500.0, 650.0, 1500.0, 2500.0, 1e6,
          0.1, 300.1, 1e-310, 1e300, 3)
"#;

/// Scenario 'every public name has the same signature'.
#[test]
fn every_public_name_has_the_same_signature() {
    python(&format!(
        r"{PARITY}
assert sorted(f.FUNCTIONS) == sorted(ty.NAMES) and len(ty.NAMES) == 68
key = lambda s: [(p.name, p.kind, p.default) for p in s.parameters.values()]
for name, a in f.FUNCTIONS.items():
    assert key(inspect.signature(a)) == key(inspect.signature(getattr(n, name))), name
"
    ));
}

/// Scenario 'same input raises the same error class': every function on a grid of inputs, by
/// position and by keyword; the results are bit-equal and the errors have the same class,
/// status and message.
#[test]
fn same_input_raises_the_same_error_class() {
    python(&format!(
        r#"{PARITY}
kinds, oks = set(), 0
for name, a in f.FUNCTIONS.items():
    b = getattr(n, name)
    params = list(inspect.signature(a).parameters)
    for args in itertools.product(VALUES, repeat=len(params)):
        x, y = outcome(a, *args), outcome(b, *args)
        assert x == y, (name, args, x, y)
        if x[0] == "error":
            kinds.add(x[2] & 255)
        else:
            oks += 1
    kw = dict(zip(params, (3.0, 300.0, 0.5)))
    assert outcome(a, **kw) == outcome(b, **kw), name
    assert outcome(a)[:2] == outcome(b)[:2] == ("error", "TypeError"), name
assert {{1, 2}} <= kinds and oks > 100, (kinds, oks)
"#
    ));
}

/// Scenarios 'buffer protocol inputs give equal bits' and 'bad buffer is rejected the same way':
/// the ctypes layer has no slice function (every parameter is one float), so no function takes
/// a buffer; an `array.array`, `memoryview` or `bytes` input gives the same error in both layers.
#[test]
fn buffer_inputs_are_handled_the_same_way() {
    python(&format!(
        r#"{PARITY}
import array
slices = [name for name, a in f.FUNCTIONS.items()
          if any(p.annotation is not float for p in inspect.signature(a).parameters.values())]
assert slices == [], slices
buffers = []
for code in ("d", "f"):
    buf = array.array(code, [3.0])
    buffers += [buf, memoryview(buf), memoryview(buf).toreadonly(), bytes(buf), bytearray(buf)]
for name, a in f.FUNCTIONS.items():
    b = getattr(n, name)
    count = len(inspect.signature(a).parameters)
    for buf in buffers:
        args = (buf, *(300.0,) * (count - 1))
        x, y = outcome(a, *args), outcome(b, *args)
        assert x == y and x[0] == "error" and x[1] in ("TypeError", "ValueError"), (name, buf, x, y)
    text = ("3.0", *(300.0,) * (count - 1))
    assert outcome(a, *text) == outcome(b, *text), name
"#
    ));
}

/// Scenario 'GIL is released around pure math': with a long switch interval, a second thread
/// gets the GIL only when the call releases it; it must make progress during the calls.
#[test]
fn gil_is_released_around_pure_math() {
    python(&format!(
        r"{PARITY}
import sys, threading, time
count, stop = [0], threading.Event()
def spin():
    while not stop.is_set():
        count[0] += 1
        time.sleep(0)
worker = threading.Thread(target=spin)
worker.start()
while count[0] == 0:
    time.sleep(0.001)
sys.setswitchinterval(1000.0)
start = count[0]
deadline = time.monotonic() + 5.0
while count[0] == start and time.monotonic() < deadline:
    n.state_ph(3.0, 1000.0)
progress = count[0] - start
sys.setswitchinterval(0.005)
stop.set()
worker.join()
assert progress > 0, progress
"
    ));
}

/// Python helper of the import scenarios: the stub and the public names of the package.
const STUBS: &str = r#"
import ast, inspect
import pyrmathsteam
stub = ast.parse(open("python/pyrmathsteam/__init__.pyi").read())
stub_all = next(ast.literal_eval(s.value) for s in stub.body if isinstance(s, ast.Assign))
assert sorted(pyrmathsteam.__all__) == sorted(stub_all), set(pyrmathsteam.__all__) ^ set(stub_all)
"#;

/// Scenario 'fallback to ctypes'.
#[test]
fn fallback_to_ctypes() {
    python(&format!(
        r#"
import sys
sys.modules["pyrmathsteam._native_pyo3"] = None
{STUBS}
import pyrmathsteam._errors as c, pyrmathsteam._functions as f
assert pyrmathsteam._BACKEND == "ctypes"
assert all(getattr(pyrmathsteam, k).__wrapped__ is v for k, v in f.FUNCTIONS.items())
import dataclasses, struct
assert struct.pack("10d", *dataclasses.astuple(pyrmathsteam.region1(3.0, 300.0))) == struct.pack("10d", *dataclasses.astuple(f.FUNCTIONS["region1"](3.0, 300.0)))
assert pyrmathsteam.SteamError is c.SteamError and pyrmathsteam.region1(3.0, 300.0).p == 3.0
assert sys.modules["pyrmathsteam._native_pyo3"] is None
"#
    ));
}

/// Scenario 'pyo3 module is preferred'.
#[test]
fn pyo3_module_is_preferred() {
    python(&format!(
        r#"{STUBS}
import sys
import pyrmathsteam._native_pyo3 as n
from pyrmathsteam._types import NAMES
assert pyrmathsteam._BACKEND == "pyo3"
assert all(getattr(pyrmathsteam, k).__wrapped__ is getattr(n, k) for k in NAMES)
import dataclasses, struct
assert struct.pack("10d", *dataclasses.astuple(pyrmathsteam.region1(3.0, 300.0))) == struct.pack("10d", *dataclasses.astuple(n.region1(3.0, 300.0)))
assert pyrmathsteam.SteamError is n.SteamError and pyrmathsteam.__version__ == n.__version__
assert "pyrmathsteam._functions" not in sys.modules  # the pair functions use only the C library
assert isinstance(pyrmathsteam.region1(3.0, 300.0), pyrmathsteam.State)
assert pyrmathsteam.region_of(3.0, 300.0) is pyrmathsteam.Region.LIQUID
try:
    pyrmathsteam.region1(float("nan"), 300.0)
except pyrmathsteam.InvalidInputError as e:
    assert e.status & 255 == 1, e.status
else:
    raise AssertionError("no error")
"#
    ));
}

/// Scenario 'stubs match the module'.
#[test]
fn stubs_match_the_module() {
    python(&format!(
        r"{STUBS}
import pyrmathsteam._native_pyo3 as n
from pyrmathsteam._types import NAMES
defs = {{d.name: d for d in stub.body if isinstance(d, ast.FunctionDef)}}
# The two bulk calls take whole columns; the module has bulk_call_batch for them.
for bulk in ('call_batch', 'call_array'):
    del defs[bulk]
pairs = set(pyrmathsteam.PAIR_FUNCTIONS)
assert sorted(set(defs) - pairs) == sorted(NAMES), set(defs) ^ set(NAMES)
assert pairs <= set(defs) | {{'property_code', 'property_code_f32'}}
for name, d in ((k, v) for k, v in defs.items() if k not in pairs):
    params = inspect.signature(getattr(n, name)).parameters.values()
    assert [a.arg for a in d.args.args] == [p.name for p in params], name
    assert not d.args.defaults and all(p.default is p.empty for p in params), name
    assert all(p.kind is p.POSITIONAL_OR_KEYWORD for p in params), name
"
    ));
}
