//! The pyo3 extension module `pyrmathsteam._native_pyo3`: the error classes and the public functions.
//!
//! Each public function of the ctypes layer exists here with the same name and parameters, as an
//! `f64` form and an `f32` form (suffix `_f32`). The core call runs without the GIL. The results
//! use the `State` and `Region` classes of `pyrmathsteam._types`, as the ctypes layer does.
//!
//! The error classes are those of `python/pyrmathsteam/_errors.py`; their source is `classes.py`,
//! which the module runs when it is imported. A core [`Error`] maps to the class that the ctypes
//! layer raises for the same C status, from [`fault_of`], the function of the C library.
#![forbid(unsafe_code)]

mod keep;

use std::ffi::CString;

use pyo3::buffer::PyBuffer;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyFloat, PyList, PyModule, PyTuple};
use ricemath_steam::select::Region;
use ricemath_steam::{Error, State};
use ricemath_steam_capi::{RM_STEAM_UNKNOWN_ERROR, RmSteamErrorDetail, fault_of, region_code};

/// The name of the module.
const MODULE: &str = "pyrmathsteam._native_pyo3";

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

/// The pure-Python module of the result classes `State` and `Region`.
const TYPES: &str = "pyrmathsteam._types";

/// A core result that becomes the Python value that the ctypes layer returns.
trait Output {
    /// Makes the Python value.
    fn output(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>>;
}

impl Output for f64 {
    fn output(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        Ok(PyFloat::new(py, self).into_any())
    }
}

impl Output for f32 {
    fn output(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        f64::from(self).output(py)
    }
}

impl<T: Into<f64>, const N: usize> Output for [T; N] {
    fn output(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        Ok(PyTuple::new(py, self.map(Into::<f64>::into))?.into_any())
    }
}

impl<T: Into<f64>> Output for State<T> {
    fn output(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        let kwargs = PyDict::new(py);
        let fields = [
            ("p", self.p),
            ("t", self.t),
            ("rho", self.rho),
            ("v", self.v),
            ("u", self.u),
            ("h", self.h),
            ("s", self.s),
            ("cp", self.cp),
            ("cv", self.cv),
            ("w", self.w),
        ];
        for (name, value) in fields {
            kwargs.set_item(name, value.into())?;
        }
        PyModule::import(py, TYPES)?
            .getattr("State")?
            .call((), Some(&kwargs))
    }
}

impl Output for Region {
    fn output(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        let code = region_code(self);
        if code == RM_STEAM_UNKNOWN_ERROR {
            let class = PyModule::import(py, MODULE)?.getattr("UnknownError")?;
            let reason = "the region is not known to this version";
            return Err(PyErr::from_value(class.call1((code, "", reason))?));
        }
        PyModule::import(py, TYPES)?
            .getattr("Region")?
            .call1((code,))
    }
}

/// Converts an argument as the ctypes layer does: Python `float(x)`. The caller extracts `f64`
/// or `f32`; the `f32` extraction of pyo3 is the C cast that `ctypes.c_float` makes.
fn number<'py>(x: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    x.py().get_type::<PyFloat>().call1((x,))
}

/// One public function: the core call without the GIL, its error through [`core_error`].
macro_rules! wrap {
    ($n:ident, $T:ty, $core:path, $($a:ident),+) => {
        #[doc = concat!("`", stringify!($core), "` in `", stringify!($T), "`; the GIL is released.")]
        #[pyfunction]
        fn $n<'py>(py: Python<'py>, $($a: &Bound<'py, PyAny>),+) -> PyResult<Bound<'py, PyAny>> {
            $(let $a: $T = number($a)?.extract()?;)+
            match py.detach(|| $core($($a),+)) {
                Ok(v) => v.output(py),
                Err(e) => Err(core_error(py, &e, &[$(stringify!($a)),+])),
            }
        }
    };
}

/// The public functions, each in the `f64` and the `f32` form, and the function that adds them.
macro_rules! functions {
    ($($f64n:ident $f32n:ident $core:path, $($a:ident),+;)+) => {
        $(
            wrap!($f64n, f64, $core, $($a),+);
            wrap!($f32n, f32, $core, $($a),+);
        )+
        /// Adds every public function to the module.
        fn add_functions(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($f64n, m)?)?;
                m.add_function(wrap_pyfunction!($f32n, m)?)?;
            )+
            Ok(())
        }
    };
}

functions! {
    b23_pressure b23_pressure_f32 ricemath_steam::b23::b23_pressure, t;
    b23_temperature b23_temperature_f32 ricemath_steam::b23::b23_temperature, p;
    thermal_conductivity_background thermal_conductivity_background_f32
        ricemath_steam::conductivity::thermal_conductivity_background, rho, t;
    region1 region1_f32 ricemath_steam::region1::region1, p, t;
    region2 region2_f32 ricemath_steam::region2::region2, p, t;
    saturation_pressure saturation_pressure_f32 ricemath_steam::region4::saturation_pressure, t;
    saturation_pressure_slope saturation_pressure_slope_f32
        ricemath_steam::region4::saturation_pressure_slope, t;
    saturation_temperature_slope saturation_temperature_slope_f32
        ricemath_steam::region4::saturation_temperature_slope, p;
    vaporization_enthalpy vaporization_enthalpy_f32
        ricemath_steam::region4::vaporization_enthalpy, t;
    saturation_temperature saturation_temperature_f32
        ricemath_steam::region4::saturation_temperature, p;
    region3 region3_f32 ricemath_steam::region3::region3, rho, t;
    region3_pt region3_pt_f32 ricemath_steam::region3::region3_pt, p, t;
    saturated_liquid_region3 saturated_liquid_region3_f32
        ricemath_steam::region3::saturated_liquid_region3, t;
    saturated_vapor_region3 saturated_vapor_region3_f32
        ricemath_steam::region3::saturated_vapor_region3, t;
    region5 region5_f32 ricemath_steam::region5::region5, p, t;
    region5_thermal_coefficients region5_thermal_coefficients_f32
        ricemath_steam::region5::region5_thermal_coefficients, p, t;
    region5_ph region5_ph_f32 ricemath_steam::region5::region5_ph, p, h;
    region5_ps region5_ps_f32 ricemath_steam::region5::region5_ps, p, s;
    region_of region_of_f32 ricemath_steam::select::region_of, p, t;
    state_pt state_pt_f32 ricemath_steam::select::state_pt, p, t;
    saturated_liquid saturated_liquid_f32 ricemath_steam::select::saturated_liquid, t;
    saturated_vapor saturated_vapor_f32 ricemath_steam::select::saturated_vapor, t;
    state_ph state_ph_f32 ricemath_steam::select::state_ph, p, h;
    state_ps state_ps_f32 ricemath_steam::select::state_ps, p, s;
    thermal_coefficients_pt thermal_coefficients_pt_f32
        ricemath_steam::select::thermal_coefficients_pt, p, t;
    quality_ph quality_ph_f32 ricemath_steam::select::quality_ph, p, h;
    quality_ps quality_ps_f32 ricemath_steam::select::quality_ps, p, s;
    wet_properties_px wet_properties_px_f32 ricemath_steam::select::wet_properties_px, p, x;
    surface_tension surface_tension_f32 ricemath_steam::surface::surface_tension, t;
    viscosity viscosity_f32 ricemath_steam::viscosity::viscosity, rho, t;
    thermal_conductivity_rho_t thermal_conductivity_rho_t_f32
        ricemath_steam::conductivity_critical::thermal_conductivity_rho_t, rho, t;
    region2_metastable region2_metastable_f32
        ricemath_steam::region2_metastable::region2_metastable, p, t;
    dielectric_constant dielectric_constant_f32
        ricemath_steam::dielectric::dielectric_constant, t, rho;
    refractive_index refractive_index_f32
        ricemath_steam::refractive::refractive_index, t, rho, wavelength;
}

/// Reads an input column of any object with the buffer protocol (format `d`).
fn read_column(py: Python<'_>, object: &Bound<'_, PyAny>) -> PyResult<Vec<f64>> {
    PyBuffer::<f64>::get(object)?.to_vec(py)
}

/// `(number of inputs, number of results)` of the bulk function `name`.
#[pyfunction(name = "_bulk_shape")]
fn bulk_shape(name: &str) -> PyResult<(u16, usize, usize)> {
    let f = ricemath_steam::bulk::find(name)
        .ok_or_else(|| PyValueError::new_err(format!("unknown function {name:?}")))?;
    Ok((f.id, f.inputs.len(), f.outputs.len()))
}

/// One call for the whole column: the function `name` on the rows of `inputs` (buffers of `f64`),
/// results into `outputs` (writable buffers of `f64`) and `status` (a writable buffer of `i32`).
/// The row count is the length of `status`. The core call runs without the GIL. An error of the
/// call is found before a value is written and raises `ValueError`.
#[pyfunction(name = "_bulk_call_batch")]
fn bulk_call_batch(
    py: Python<'_>,
    name: &str,
    inputs: &Bound<'_, PyList>,
    outputs: &Bound<'_, PyList>,
    status: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let (id, _, _) = bulk_shape(name)?;
    let status_buffer = PyBuffer::<i32>::get(status)?;
    let columns = inputs
        .iter()
        .map(|c| read_column(py, &c))
        .collect::<PyResult<Vec<_>>>()?;
    let targets = outputs
        .iter()
        .map(|c| PyBuffer::<f64>::get(&c))
        .collect::<PyResult<Vec<_>>>()?;
    if targets.iter().any(|b| b.readonly()) || status_buffer.readonly() {
        return Err(PyTypeError::new_err("an output buffer is read-only"));
    }
    let rows = status_buffer.item_count();
    let mut results = vec![vec![f64::NAN; rows]; targets.len()];
    let mut codes = vec![0_i32; rows];
    let done = py.detach(|| {
        let ins: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
        let mut outs: Vec<&mut [f64]> = results.iter_mut().map(Vec::as_mut_slice).collect();
        ricemath_steam::bulk::call_batch(id, &ins, &mut outs, &mut codes)
    });
    done.map_err(|e| PyValueError::new_err(e.to_string()))?;
    for (buffer, values) in targets.iter().zip(&results) {
        buffer.copy_from_slice(py, values)?;
    }
    status_buffer.copy_from_slice(py, &codes)
}

/// The module `pyrmathsteam._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let globals = m.dict();
    globals.set_item("__name__", MODULE)?;
    let source = CString::new(include_str!("classes.py"))?;
    m.py().run(&source, Some(&globals), None)?;
    m.add("__version__", ricemath_steam::VERSION)?;
    add_functions(m)?;
    m.add_function(wrap_pyfunction!(bulk_shape, m)?)?;
    m.add_function(wrap_pyfunction!(bulk_call_batch, m)?)?;
    m.add_function(wrap_pyfunction!(samples, m)?)
}
