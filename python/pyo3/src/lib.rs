//! The pyo3 extension module `pyrmsteam._native_pyo3`: the error classes and the public functions.
//!
//! Each public function of the ctypes layer exists here with the same name and parameters, as an
//! `f64` form and an `f32` form (suffix `_f32`). The core call runs without the GIL. The results
//! use the `State` and `Region` classes of `pyrmsteam._types`, as the ctypes layer does.
//!
//! The error classes are those of `python/pyrmsteam/_errors.py`; their source is `classes.py`,
//! which the module runs when it is imported. A core [`Error`] maps to the class that the ctypes
//! layer raises for the same C status, from [`fault_of`], the function of the C library.
#![forbid(unsafe_code)]

use std::ffi::CString;

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyFloat, PyModule, PyTuple};
use ricemath_steam::select::Region;
use ricemath_steam::{Error, State};
use ricemath_steam_capi::{RM_STEAM_UNKNOWN_ERROR, RmSteamErrorDetail, fault_of, region_code};

/// The name of the module.
const MODULE: &str = "pyrmsteam._native_pyo3";

/// Reads a C text field up to its first 0 byte, as UTF-8 with replacement (as ctypes does).
fn text_of(field: &[core::ffi::c_char]) -> String {
    let bytes: Vec<u8> = field
        .iter()
        .map(|c| c.to_ne_bytes()[0])
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Makes the Python exception of a C status and its detail: the class that the ctypes layer
/// raises for the status (`KINDS`, else `UnknownError`), with the same fields and message.
fn status_error(py: Python<'_>, d: &RmSteamErrorDetail) -> PyResult<PyErr> {
    let module = PyModule::import(py, MODULE)?;
    let class = module
        .getattr("KINDS")?
        .call_method1("get", (d.code & 255, module.getattr("UnknownError")?))?;
    let (set, ev, fv) = (d.set, d.expected_value, d.found_value);
    let values = (set, d.expected, d.found, d.index, ev, fv);
    let args = (d.code, text_of(&d.field), text_of(&d.reason), values);
    Ok(PyErr::from_value(class.call1(args)?))
}

/// Maps a core error to the Python exception of the same C status: `inputs` are the argument
/// names of the C function in their order (they give the position in the status). This is the
/// one mapping of the pyo3 layer; the functions of part b call it.
#[must_use]
pub fn core_error(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    status_error(py, &fault_of(e, inputs).detail()).unwrap_or_else(|err| err)
}

/// Returns `(status, field, reason, exception)` of sample core errors, one of each kind, with the
/// inputs `("p", "t")`: the status and detail of the C library and the exception of [`core_error`].
#[pyfunction(name = "_samples")]
fn samples(py: Python<'_>) -> Vec<(i32, String, String, Py<PyAny>)> {
    let samples = [
        Error::InvalidInput {
            name: "p",
            reason: "must be finite and greater than 0",
        },
        Error::OutOfRange {
            name: "t",
            reason: "273.15 K <= t <= 623.15 K",
        },
        Error::NoValue {
            reason: "no finite value",
        },
    ];
    let inputs = ["p", "t"];
    samples
        .iter()
        .map(|e| {
            let d = fault_of(e, &inputs).detail();
            let error = core_error(py, e, &inputs).into_value(py).into_any();
            (d.code, text_of(&d.field), text_of(&d.reason), error)
        })
        .collect()
}

/// The module `pyrmsteam._native_pyo3`.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let globals = m.dict();
    globals.set_item("__name__", MODULE)?;
    let source = CString::new(include_str!("classes.py"))?;
    m.py().run(&source, Some(&globals), None)?;
    m.add("__version__", ricemath_steam::VERSION)?;
    add_functions(m)?;
    m.add_function(wrap_pyfunction!(samples, m)?)
}
