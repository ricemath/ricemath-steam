//! The error classes of `pyrmsteam._native_pyo3` against those of the ctypes layer.
//! Scenario names are those of the work packet (feature `pyo3_errors`).

mod support;

use support::python;

/// Python helpers of both scenarios: a ctypes detail and the fields of an exception.
const COMMON: &str = r#"
import pyrmsteam._errors as c
import pyrmsteam._native_pyo3 as n
from pyrmsteam._native import Detail

def detail(code, field, reason, values=(0, 0, 0, 0, 0.0, 0.0)):
    s, e, f, i, ev, fv = values
    return Detail(code=code, set=s, expected=e, found=f, index=i, expected_value=ev,
                  found_value=fv, field=field.encode(), reason=reason.encode())

def ctypes_error(code, field, reason, values=(0, 0, 0, 0, 0.0, 0.0)):
    try:
        c.check(code, detail(code, field, reason, values))
    except c.SteamError as e:
        return e
    raise AssertionError(code)

def fields(e):
    return dict(vars(e))
"#;

/// Scenario 'error classes match the ctypes layer'.
#[test]
fn error_classes_match_the_ctypes_layer() {
    let code = format!(
        r#"{COMMON}
names = sorted(k for k, v in vars(c).items() if isinstance(v, type) and issubclass(v, c.SteamError))
assert len(names) == 7, names
for name in names:
    a, b = getattr(c, name), getattr(n, name)
    assert [x.__name__ for x in a.__bases__] == [x.__name__ for x in b.__bases__], name
    assert [x.__name__ for x in a.__mro__] == [x.__name__ for x in b.__mro__], name
assert {{k: v.__name__ for k, v in c.KINDS.items()}} == {{k: v.__name__ for k, v in n.KINDS.items()}}
values = (31, 3, 4, 5, 1.5, -2.5)
for status in (1, 2, 3, 4, 5, 6, 7, 0x102, 0x301, 0x7f05):
    a = ctypes_error(status, "p", "why", values)
    b = n.error_class(status)(status, "p", "why", values)
    assert type(a).__name__ == type(b).__name__, status
    assert fields(a) == fields(b), (fields(a), fields(b))
    assert str(a) == str(b), status
    a = ctypes_error(status, "", "r")
    b = n.error_class(status)(status, "", "r")
    assert fields(a) == fields(b), (fields(a), fields(b))
print("ok")
"#
    );
    assert_eq!(python(&code).trim(), "ok");
}

/// Scenario 'each status maps to the same class': a core error through the pyo3 mapping gives
/// the class, fields and message that the ctypes layer gives for the C status of that error.
#[test]
fn each_status_maps_to_the_same_class() {
    let code = format!(
        r#"{COMMON}
seen = set()
for i in range(n._sample_count()):
    status, field, reason = n._sample_detail(i)
    a = ctypes_error(status, field, reason)
    b = n._sample_error(i)
    assert type(b) is n.error_class(status), i
    assert type(a).__name__ == type(b).__name__, i
    assert str(a) == str(b), (str(a), str(b))
    assert fields(a) == fields(b), (fields(a), fields(b))
    seen.add(status)
assert {{1, 2, 3}} <= {{s & 255 for s in seen}}, seen
assert any(s >= 256 for s in seen) and any(s < 256 for s in seen), seen
print("ok")
"#
    );
    assert_eq!(python(&code).trim(), "ok");
}
