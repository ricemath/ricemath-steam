//! The pyo3 extension module `pyrmsteam._native_pyo3` (part a: the package and the error classes).
//!
//! The error classes are the classes of `python/pyrmsteam/_errors.py` (same names, bases, fields and
//! status kinds); their source is `classes.py`, which the module runs when it is imported. A core
//! [`Error`] maps to the class that the ctypes layer raises for the same C status: the status
//! comes from [`ricemath_steam_capi::fault_of`], the function that the C library uses.
#![forbid(unsafe_code)]

use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyModule};
use ricemath_steam::Error;
use ricemath_steam_capi::{RmSteamErrorDetail, fault_of};

/// Python source of the error classes.
const CLASSES: &core::ffi::CStr = c_str_classes();

const fn c_str_classes() -> &'static core::ffi::CStr {
    match core::ffi::CStr::from_bytes_with_nul(concat!(include_str!("classes.py"), "\0").as_bytes())
    {
        Ok(text) => text,
        Err(_) => c"raise ImportError('classes.py has a 0 byte')",
    }
}

/// The name of the module.
const MODULE: &str = "pyrmsteam._native_pyo3";

/// Reads the text of a C detail field: the bytes before the first 0 byte, as UTF-8 with
/// replacement (as the ctypes layer decodes it).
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
///
/// # Errors
/// A Python error if the module has no error classes.
pub fn status_error(py: Python<'_>, detail: &RmSteamErrorDetail) -> PyResult<PyErr> {
    let module = PyModule::import(py, MODULE)?;
    let class = module.getattr("error_class")?.call1((detail.code,))?;
    let values = (
        detail.set,
        detail.expected,
        detail.found,
        detail.index,
        detail.expected_value,
        detail.found_value,
    );
    let args = (
        detail.code,
        text_of(&detail.field),
        text_of(&detail.reason),
        values,
    );
    Ok(PyErr::from_value(class.call1(args)?))
}

/// Maps a core error to the Python exception of the same C status: `inputs` are the argument
/// names of the C function in their order (they give the position in the status).
///
/// This is the one mapping of the pyo3 layer; the functions of part b call it.
#[must_use]
pub fn core_error(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    status_error(py, &fault_of(e, inputs).detail()).unwrap_or_else(|err| err)
}

/// Sample core errors, one of each kind, for the checks of the mapping.
const SAMPLES: [Error; 4] = [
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
    Error::InvalidInput {
        name: "x",
        reason: "not an input of the function",
    },
];

/// Returns the C status, field and reason of sample `index` with the inputs `("p", "t")`.
#[pyfunction(name = "_sample_detail")]
fn sample_detail(index: usize) -> PyResult<(i32, String, String)> {
    let e = SAMPLES
        .get(index)
        .ok_or_else(|| PyRuntimeError::new_err("no such sample"))?;
    let d = fault_of(e, &["p", "t"]).detail();
    Ok((d.code, text_of(&d.field), text_of(&d.reason)))
}

/// Returns the exception that [`core_error`] makes for sample `index` with the inputs `("p", "t")`.
#[pyfunction(name = "_sample_error")]
fn sample_error(py: Python<'_>, index: usize) -> PyResult<Py<PyAny>> {
    let e = SAMPLES
        .get(index)
        .ok_or_else(|| PyRuntimeError::new_err("no such sample"))?;
    Ok(core_error(py, e, &["p", "t"]).into_value(py).into_any())
}

/// The number of sample core errors.
#[pyfunction(name = "_sample_count")]
fn sample_count() -> usize {
    SAMPLES.len()
}

/// The module `pyrmsteam._native_pyo3`.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let globals: Bound<'_, PyDict> = m.dict();
    globals.set_item("__name__", MODULE)?;
    py.run(CLASSES, Some(&globals), None)?;
    m.add_function(wrap_pyfunction!(sample_detail, m)?)?;
    m.add_function(wrap_pyfunction!(sample_error, m)?)?;
    m.add_function(wrap_pyfunction!(sample_count, m)?)?;
    Ok(())
}
