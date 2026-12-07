//! The error classes of `pyrmsteam._native_pyo3` against those of the ctypes layer.
//! Scenario names are those of the work packet (feature `pyo3_errors`).

mod support;

use support::python;

/// Python helper of both scenarios: the error that the ctypes layer raises for a C status.
const COMMON: &str = r"
import pyrmsteam._errors as c
import pyrmsteam._native_pyo3 as n
from pyrmsteam._native import Detail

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
print("ok")
"#
    ));
}

/// Scenario 'each status maps to the same class': a core error through the pyo3 mapping gives
/// the class, fields and message that the ctypes layer gives for the C status of that error.
#[test]
fn each_status_maps_to_the_same_class() {
    python(&format!(
        r#"{COMMON}
seen = set()
for status, field, reason, b in n._samples():
    assert type(b) is n.KINDS.get(status & 255, n.UnknownError), status
    same(ctypes_error(status, field, reason), b)
    seen.add(status)
assert {{1, 2, 3}} <= {{s & 255 for s in seen}}, seen
assert any(s >= 256 for s in seen) and any(s < 256 for s in seen), seen
print("ok")
"#
    ));
}
