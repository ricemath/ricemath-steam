//! One call for a whole column of data: the function table and `call_batch`.
//!
//! Row `STEAM-BULK-1-ARRAY-CALLS-RS-C-PYTHON-1`. Each public function whose inputs and results
//! are all real numbers has a row in [`FUNCTIONS`]: an id, a name, the input names and the
//! result names. [`call_batch`] (and [`call_batch_f32`]) run one function on a column of rows.
//! No allocation; no new numeric code: each row calls the plain function, so every value has
//! the bits of the plain call.
//!
//! # Rules
//!
//! * `row_status.len()` is the number of rows `n`. Each output has length `n`. Each input has
//!   length `n` or length 1; an input of length 1 is used for every row.
//! * An error in the call itself (unknown id, wrong number of inputs or outputs, other lengths)
//!   is found before any value is written; nothing is written and [`CallError`] is returned.
//! * A bad row does not stop the call: its results are NaN and its status is a code that is not
//!   0. A good row has status 0.
//! * A function with a `State` result writes the fields in the order `p, t, rho, v, u, h, s,
//!   cp, cv, w`.
//!
//! # Status codes
//!
//! | Code | Name | Kind of error |
//! |---|---|---|
//! | 0 | `ok` | the row is good |
//! | 1 | `invalid_input` | an input is not finite or not positive ([`crate::Error::InvalidInput`]) |
//! | 2 | `out_of_range` | an input is outside the range of the method ([`crate::Error::OutOfRange`]) |
//! | 3 | `no_value` | the method has no value or the result is not finite ([`crate::Error::NoValue`]) |
//!
//! The list is also [`STATUS_CODES`]. [`status_code`] maps an [`crate::Error`] to its code.
//!
//! # References
//!
//! A bulk call has no formula of its own: each row uses the plain function of the same name, and
//! the sources of that function are the sources of the row. Read the `# References` of the
//! plain function, or the `citations` of its file in `spec/` (`spec/<module>.yaml`). The plain
//! functions are linked in the table below.
//!
//! Functions: `b23_pressure`, `b23_temperature`, `saturation_pressure`, `saturation_temperature`, `saturation_pressure_slope`, `saturation_temperature_slope`, `vaporization_enthalpy`, `surface_tension`, `viscosity`, `thermal_conductivity_background`, `thermal_conductivity`, `thermal_conductivity_rho_t`, `dielectric_constant`, `refractive_index`, `ionization_pkw`, `ionization_pkw_pt`, `ionization_pkw_saturated_liquid`, `neutral_ph`, `region5_thermal_coefficients`, `thermal_coefficients_pt`, `quality_ph`, `quality_ps`, `wet_properties_px`, `region1`, `region2`, `region2_metastable`, `region3`, `region3_pt`, `region5`, `region5_ph`, `region5_ps`, `saturated_liquid_region3`, `saturated_vapor_region3`, `state_pt`, `saturated_liquid`, `saturated_vapor`, `state_ph`, `state_ps`, `state_px`, `state_tx`, `state_ts`, `state_tv`, `state_trho`, `state_pv`, `state_hs`.

use crate::{Error, Float};

/// One row of the function table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Function {
    /// The id; equal to the index in [`FUNCTIONS`]. Stable: new functions get new ids at the end.
    pub id: u16,
    /// The name of the plain function.
    pub name: &'static str,
    /// The names of the inputs, in call order.
    pub inputs: &'static [&'static str],
    /// The names of the results, in output order.
    pub outputs: &'static [&'static str],
}

/// The function table. The id of a function is its index.
pub static FUNCTIONS: &[Function] = &[
    Function {
        id: 0,
        name: "b23_pressure",
        inputs: &["t"],
        outputs: &["p"],
    },
    Function {
        id: 1,
        name: "b23_temperature",
        inputs: &["p"],
        outputs: &["t"],
    },
    Function {
        id: 2,
        name: "saturation_pressure",
        inputs: &["t"],
        outputs: &["p"],
    },
    Function {
        id: 3,
        name: "saturation_temperature",
        inputs: &["p"],
        outputs: &["t"],
    },
    Function {
        id: 4,
        name: "saturation_pressure_slope",
        inputs: &["t"],
        outputs: &["dp_dt"],
    },
    Function {
        id: 5,
        name: "saturation_temperature_slope",
        inputs: &["p"],
        outputs: &["dt_dp"],
    },
    Function {
        id: 6,
        name: "vaporization_enthalpy",
        inputs: &["t"],
        outputs: &["h_fg"],
    },
    Function {
        id: 7,
        name: "surface_tension",
        inputs: &["t"],
        outputs: &["sigma"],
    },
    Function {
        id: 8,
        name: "viscosity",
        inputs: &["rho", "t"],
        outputs: &["mu"],
    },
    Function {
        id: 9,
        name: "thermal_conductivity_background",
        inputs: &["rho", "t"],
        outputs: &["lambda"],
    },
    Function {
        id: 10,
        name: "thermal_conductivity",
        inputs: &["p", "t"],
        outputs: &["lambda"],
    },
    Function {
        id: 11,
        name: "thermal_conductivity_rho_t",
        inputs: &["rho", "t"],
        outputs: &["lambda"],
    },
    Function {
        id: 12,
        name: "dielectric_constant",
        inputs: &["t", "rho"],
        outputs: &["epsilon"],
    },
    Function {
        id: 13,
        name: "refractive_index",
        inputs: &["t", "rho", "wavelength"],
        outputs: &["n"],
    },
    Function {
        id: 14,
        name: "ionization_pkw",
        inputs: &["t", "rho"],
        outputs: &["pkw"],
    },
    Function {
        id: 15,
        name: "ionization_pkw_pt",
        inputs: &["p", "t"],
        outputs: &["pkw"],
    },
    Function {
        id: 16,
        name: "ionization_pkw_saturated_liquid",
        inputs: &["t"],
        outputs: &["pkw"],
    },
    Function {
        id: 17,
        name: "neutral_ph",
        inputs: &["p", "t"],
        outputs: &["ph"],
    },
    Function {
        id: 18,
        name: "region5_thermal_coefficients",
        inputs: &["p", "t"],
        outputs: &["alpha", "kappa", "mu"],
    },
    Function {
        id: 19,
        name: "thermal_coefficients_pt",
        inputs: &["p", "t"],
        outputs: &["alpha", "kappa", "mu"],
    },
    Function {
        id: 20,
        name: "quality_ph",
        inputs: &["p", "h"],
        outputs: &["x"],
    },
    Function {
        id: 21,
        name: "quality_ps",
        inputs: &["p", "s"],
        outputs: &["x"],
    },
    Function {
        id: 22,
        name: "wet_properties_px",
        inputs: &["p", "x"],
        outputs: &["v", "u", "h", "s"],
    },
    Function {
        id: 23,
        name: "region1",
        inputs: &["p", "t"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 24,
        name: "region2",
        inputs: &["p", "t"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 25,
        name: "region2_metastable",
        inputs: &["p", "t"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 26,
        name: "region3",
        inputs: &["rho", "t"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 27,
        name: "region3_pt",
        inputs: &["p", "t"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 28,
        name: "region5",
        inputs: &["p", "t"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 29,
        name: "region5_ph",
        inputs: &["p", "h"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 30,
        name: "region5_ps",
        inputs: &["p", "s"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 31,
        name: "saturated_liquid_region3",
        inputs: &["t"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 32,
        name: "saturated_vapor_region3",
        inputs: &["t"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 33,
        name: "state_pt",
        inputs: &["p", "t"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 34,
        name: "saturated_liquid",
        inputs: &["t"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 35,
        name: "saturated_vapor",
        inputs: &["t"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 36,
        name: "state_ph",
        inputs: &["p", "h"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 37,
        name: "state_ps",
        inputs: &["p", "s"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 38,
        name: "state_px",
        inputs: &["p", "x"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 39,
        name: "state_tx",
        inputs: &["t", "x"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 40,
        name: "state_ts",
        inputs: &["t", "s"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 41,
        name: "state_tv",
        inputs: &["t", "v"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 42,
        name: "state_trho",
        inputs: &["t", "rho"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 43,
        name: "state_pv",
        inputs: &["p", "v"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
    Function {
        id: 44,
        name: "state_hs",
        inputs: &["h", "s"],
        outputs: &["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"],
    },
];

/// The status codes: code, name, meaning. Code 0 is a good row.
pub static STATUS_CODES: &[(i32, &str, &str)] = &[
    (0, "ok", "the row is good"),
    (1, "invalid_input", "an input is not finite or not positive"),
    (
        2,
        "out_of_range",
        "an input is outside the range of the method",
    ),
    (
        3,
        "no_value",
        "the method has no value or the result is not finite",
    ),
];

/// A shape error of the call itself. Nothing is written when it is returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CallError {
    /// The function id is not in [`FUNCTIONS`].
    UnknownFunction(u16),
    /// The number of inputs is not the number of input names of the function.
    InputCount {
        /// Inputs that the function needs.
        expected: usize,
        /// Inputs given.
        got: usize,
    },
    /// The number of outputs is not the number of result names of the function.
    OutputCount {
        /// Outputs that the function needs.
        expected: usize,
        /// Outputs given.
        got: usize,
    },
    /// An input or output has a length that is not allowed.
    LengthMismatch {
        /// The number of rows (length of `row_status`).
        rows: usize,
        /// The bad length.
        got: usize,
    },
}

impl core::fmt::Display for CallError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnknownFunction(id) => write!(f, "unknown function id {id}"),
            Self::InputCount { expected, got } => {
                write!(f, "{got} inputs given, {expected} needed")
            }
            Self::OutputCount { expected, got } => {
                write!(f, "{got} outputs given, {expected} needed")
            }
            Self::LengthMismatch { rows, got } => {
                write!(f, "length {got} is not allowed for {rows} rows")
            }
        }
    }
}

impl core::error::Error for CallError {}

/// Returns the status code of a scalar error (see the list in the module docs).
/// # Usage
/// Map the error of a plain call to the code that a bulk call writes for that row.
/// # Errors
/// It does not fail.
/// # Examples
/// ```
/// let e = ricemath_steam::saturation_pressure(-1.0_f64).unwrap_err();
/// assert_eq!(ricemath_steam::bulk::status_code(&e), 1);
/// ```
/// # See also
/// [`call_batch`] writes these codes.
#[must_use]
pub fn status_code(error: &Error) -> i32 {
    match error {
        Error::InvalidInput { .. } => 1,
        Error::OutOfRange { .. } => 2,
        _ => 3,
    }
}

/// The table row of a function name, or `None`.
/// # Usage
/// Find the id of a function by its name.
/// # Errors
/// It returns `None` for an unknown name.
/// # Examples
/// ```
/// assert!(ricemath_steam::bulk::find("state_pt").is_some());
/// ```
/// # See also
/// [`FUNCTIONS`] is the table.
#[must_use]
pub fn find(name: &str) -> Option<&'static Function> {
    FUNCTIONS.iter().find(|f| f.name == name)
}

const NO: usize = 10;

fn row<T: Float>(id: u16, x: [T; 3]) -> Result<[T; NO], Error> {
    let nan = T::from_f64(f64::NAN);
    match id {
        0 => {
            let v = crate::b23_pressure(x[0])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        1 => {
            let v = crate::b23_temperature(x[0])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        2 => {
            let v = crate::saturation_pressure(x[0])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        3 => {
            let v = crate::saturation_temperature(x[0])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        4 => {
            let v = crate::region4::saturation_pressure_slope(x[0])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        5 => {
            let v = crate::region4::saturation_temperature_slope(x[0])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        6 => {
            let v = crate::region4::vaporization_enthalpy(x[0])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        7 => {
            let v = crate::surface_tension(x[0])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        8 => {
            let v = crate::viscosity(x[0], x[1])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        9 => {
            let v = crate::thermal_conductivity_background(x[0], x[1])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        10 => {
            let v = crate::thermal_conductivity(x[0], x[1])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        11 => {
            let v = crate::thermal_conductivity_rho_t(x[0], x[1])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        12 => {
            let v = crate::dielectric_constant(x[0], x[1])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        13 => {
            let v = crate::refractive_index(x[0], x[1], x[2])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        14 => {
            let v = crate::ionization::ionization_pkw(x[0], x[1])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        15 => {
            let v = crate::ionization::ionization_pkw_pt(x[0], x[1])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        16 => {
            let v = crate::ionization::ionization_pkw_saturated_liquid(x[0])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        17 => {
            let v = crate::ionization::neutral_ph(x[0], x[1])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        18 => {
            let v = crate::region5::region5_thermal_coefficients(x[0], x[1])?;
            Ok([v[0], v[1], v[2], nan, nan, nan, nan, nan, nan, nan])
        }
        19 => {
            let v = crate::select::thermal_coefficients_pt(x[0], x[1])?;
            Ok([v[0], v[1], v[2], nan, nan, nan, nan, nan, nan, nan])
        }
        20 => {
            let v = crate::select::quality_ph(x[0], x[1])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        21 => {
            let v = crate::select::quality_ps(x[0], x[1])?;
            Ok([v, nan, nan, nan, nan, nan, nan, nan, nan, nan])
        }
        22 => {
            let v = crate::select::wet_properties_px(x[0], x[1])?;
            Ok([v[0], v[1], v[2], v[3], nan, nan, nan, nan, nan, nan])
        }
        23 => {
            let s = crate::region1(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        24 => {
            let s = crate::region2(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        25 => {
            let s = crate::region2_metastable(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        26 => {
            let s = crate::region3(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        27 => {
            let s = crate::region3::region3_pt(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        28 => {
            let s = crate::region5(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        29 => {
            let s = crate::region5::region5_ph(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        30 => {
            let s = crate::region5::region5_ps(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        31 => {
            let s = crate::region3::saturated_liquid_region3(x[0])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        32 => {
            let s = crate::region3::saturated_vapor_region3(x[0])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        33 => {
            let s = crate::state_pt(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        34 => {
            let s = crate::saturated_liquid(x[0])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        35 => {
            let s = crate::saturated_vapor(x[0])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        36 => {
            let s = crate::select::state_ph(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        37 => {
            let s = crate::select::state_ps(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        38 => {
            let s = crate::state_pairs::state_px(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        39 => {
            let s = crate::state_pairs::state_tx(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        40 => {
            let s = crate::state_pairs::state_ts(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        41 => {
            let s = crate::state_pairs::state_tv(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        42 => {
            let s = crate::state_pairs::state_trho(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        43 => {
            let s = crate::state_pairs::state_pv(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        44 => {
            let s = crate::state_pairs::state_hs(x[0], x[1])?;
            Ok([s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
        }
        _ => Err(Error::NoValue {
            reason: "unknown function",
        }),
    }
}

fn run<T: Float>(
    function: u16,
    inputs: &[&[T]],
    outputs: &mut [&mut [T]],
    row_status: &mut [i32],
) -> Result<(), CallError> {
    let f = FUNCTIONS
        .get(usize::from(function))
        .ok_or(CallError::UnknownFunction(function))?;
    if inputs.len() != f.inputs.len() {
        return Err(CallError::InputCount {
            expected: f.inputs.len(),
            got: inputs.len(),
        });
    }
    if outputs.len() != f.outputs.len() {
        return Err(CallError::OutputCount {
            expected: f.outputs.len(),
            got: outputs.len(),
        });
    }
    let n = row_status.len();
    for i in inputs {
        if i.len() != n && i.len() != 1 {
            return Err(CallError::LengthMismatch {
                rows: n,
                got: i.len(),
            });
        }
    }
    for o in outputs.iter() {
        if o.len() != n {
            return Err(CallError::LengthMismatch {
                rows: n,
                got: o.len(),
            });
        }
    }
    let nan = T::from_f64(f64::NAN);
    for r in 0..n {
        let mut x = [nan; 3];
        for (k, i) in inputs.iter().enumerate() {
            x[k] = if i.len() == 1 { i[0] } else { i[r] };
        }
        match row(function, x) {
            Ok(v) => {
                for (k, o) in outputs.iter_mut().enumerate() {
                    o[r] = v[k];
                }
                row_status[r] = 0;
            }
            Err(e) => {
                for o in outputs.iter_mut() {
                    o[r] = nan;
                }
                row_status[r] = status_code(&e);
            }
        }
    }
    Ok(())
}

/// Runs a function of [`FUNCTIONS`] on a column of rows, in `f64`.
/// # Usage
/// Pass the function id, one slice per input (length `n` or 1), one output slice per result
/// (length `n`) and `row_status` of length `n`. See the module docs for the rules.
/// # Errors
/// Returns [`CallError`] before any write for an unknown id or a wrong count or length. A bad
/// row gives NaN results and a status that is not 0; the call still returns `Ok(())`.
/// # Examples
/// ```
/// use ricemath_steam::bulk::{call_batch, find};
/// let id = find("saturation_pressure").unwrap().id;
/// let t = [300.0, -1.0];
/// let mut p = [0.0; 2];
/// let mut status = [0; 2];
/// call_batch(id, &[&t], &mut [&mut p], &mut status).unwrap();
/// assert_eq!(status, [0, 1]);
/// assert!(p[1].is_nan());
/// ```
/// # References
/// A bulk call has no formula of its own: each row is the plain function of the table, for
/// example [`crate::saturation_pressure`]. The sources of that function are in its `# References`
/// and in the `citations` of its spec file in `spec/`. See the module docs.
/// # See also
/// [`call_batch_f32`], [`FUNCTIONS`], [`STATUS_CODES`].
pub fn call_batch(
    function: u16,
    inputs: &[&[f64]],
    outputs: &mut [&mut [f64]],
    row_status: &mut [i32],
) -> Result<(), CallError> {
    run(function, inputs, outputs, row_status)
}

/// Runs a function of [`FUNCTIONS`] on a column of rows, in `f32`.
/// # Usage
/// Same as [`call_batch`], with `f32` slices. Each value has the bits of the plain `f32` call.
/// # Errors
/// Same as [`call_batch`].
/// # Examples
/// ```
/// use ricemath_steam::bulk::{call_batch_f32, find};
/// let id = find("saturation_temperature").unwrap().id;
/// let mut t = [0.0_f32; 1];
/// let mut status = [0; 1];
/// call_batch_f32(id, &[&[1.0]], &mut [&mut t], &mut status).unwrap();
/// assert_eq!(status, [0]);
/// ```
/// # References
/// A bulk call has no formula of its own: each row is the plain function of the table, for
/// example [`crate::saturation_temperature`]. The sources of that function are in its
/// `# References` and in the `citations` of its spec file in `spec/`. See the module docs.
/// # See also
/// [`call_batch`].
pub fn call_batch_f32(
    function: u16,
    inputs: &[&[f32]],
    outputs: &mut [&mut [f32]],
    row_status: &mut [i32],
) -> Result<(), CallError> {
    run(function, inputs, outputs, row_status)
}
