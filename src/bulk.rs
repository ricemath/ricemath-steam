//! One call for a whole column of data: the function table and `call_batch`.
//!
//! Each public function whose inputs and results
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

use crate::{Error, Float, State};
pub use num_core::bulk::{
    BulkError, BulkStatistics, Groups, Histogram, LimitCount, RunningSummary,
};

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
    /// The number of statistics is not 0 and not the number of outputs.
    StatisticsCount {
        /// Outputs of the function.
        expected: usize,
        /// Statistics given.
        got: usize,
    },
    /// A statistics part refused its input (a group number, for example).
    Statistics(BulkError),
    /// Two statistics have other parts (present or absent, limits, bins or groups) and do not merge.
    StatisticsShape,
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
            Self::StatisticsCount { expected, got } => {
                write!(f, "{got} statistics given, 0 or {expected} needed")
            }
            Self::Statistics(e) => write!(f, "statistics: {e}"),
            Self::StatisticsShape => f.write_str("statistics with other parts do not merge"),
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

fn pack<T: Float>(values: &[T]) -> [T; NO] {
    let mut out = [T::from_f64(f64::NAN); NO];
    for (slot, v) in out.iter_mut().zip(values) {
        *slot = *v;
    }
    out
}

fn state<T: Float>(s: Result<State<T>, Error>) -> Result<[T; NO], Error> {
    let s = s?;
    Ok(pack(&[
        s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w,
    ]))
}

fn row_values<T: Float>(id: u16, x: [T; 3]) -> Result<[T; NO], Error> {
    match id {
        0 => Ok(pack(&[crate::b23_pressure(x[0])?])),
        1 => Ok(pack(&[crate::b23_temperature(x[0])?])),
        2 => Ok(pack(&[crate::saturation_pressure(x[0])?])),
        3 => Ok(pack(&[crate::saturation_temperature(x[0])?])),
        4 => Ok(pack(&[crate::region4::saturation_pressure_slope(x[0])?])),
        5 => Ok(pack(&[crate::region4::saturation_temperature_slope(x[0])?])),
        6 => Ok(pack(&[crate::region4::vaporization_enthalpy(x[0])?])),
        7 => Ok(pack(&[crate::surface_tension(x[0])?])),
        8 => Ok(pack(&[crate::viscosity(x[0], x[1])?])),
        9 => Ok(pack(&[crate::thermal_conductivity_background(x[0], x[1])?])),
        10 => Ok(pack(&[crate::thermal_conductivity(x[0], x[1])?])),
        11 => Ok(pack(&[crate::thermal_conductivity_rho_t(x[0], x[1])?])),
        12 => Ok(pack(&[crate::dielectric_constant(x[0], x[1])?])),
        13 => Ok(pack(&[crate::refractive_index(x[0], x[1], x[2])?])),
        14 => Ok(pack(&[crate::ionization::ionization_pkw(x[0], x[1])?])),
        15 => Ok(pack(&[crate::ionization::ionization_pkw_pt(x[0], x[1])?])),
        16 => Ok(pack(&[crate::ionization::ionization_pkw_saturated_liquid(
            x[0],
        )?])),
        17 => Ok(pack(&[crate::ionization::neutral_ph(x[0], x[1])?])),
        18 => Ok(pack(&crate::region5::region5_thermal_coefficients(
            x[0], x[1],
        )?)),
        19 => Ok(pack(&crate::select::thermal_coefficients_pt(x[0], x[1])?)),
        20 => Ok(pack(&[crate::select::quality_ph(x[0], x[1])?])),
        21 => Ok(pack(&[crate::select::quality_ps(x[0], x[1])?])),
        22 => Ok(pack(&crate::select::wet_properties_px(x[0], x[1])?)),
        _ => row_states(id, x),
    }
}

fn row_states<T: Float>(id: u16, x: [T; 3]) -> Result<[T; NO], Error> {
    match id {
        23 => state(crate::region1(x[0], x[1])),
        24 => state(crate::region2(x[0], x[1])),
        25 => state(crate::region2_metastable(x[0], x[1])),
        26 => state(crate::region3(x[0], x[1])),
        27 => state(crate::region3::region3_pt(x[0], x[1])),
        28 => state(crate::region5(x[0], x[1])),
        29 => state(crate::region5::region5_ph(x[0], x[1])),
        30 => state(crate::region5::region5_ps(x[0], x[1])),
        31 => state(crate::region3::saturated_liquid_region3(x[0])),
        32 => state(crate::region3::saturated_vapor_region3(x[0])),
        33 => state(crate::state_pt(x[0], x[1])),
        34 => state(crate::saturated_liquid(x[0])),
        35 => state(crate::saturated_vapor(x[0])),
        36 => state(crate::select::state_ph(x[0], x[1])),
        37 => state(crate::select::state_ps(x[0], x[1])),
        38 => state(crate::state_pairs::state_px(x[0], x[1])),
        39 => state(crate::state_pairs::state_tx(x[0], x[1])),
        40 => state(crate::state_pairs::state_ts(x[0], x[1])),
        41 => state(crate::state_pairs::state_tv(x[0], x[1])),
        42 => state(crate::state_pairs::state_trho(x[0], x[1])),
        43 => state(crate::state_pairs::state_pv(x[0], x[1])),
        44 => state(crate::state_pairs::state_hs(x[0], x[1])),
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
    for (r, status) in row_status.iter_mut().enumerate() {
        let mut x = [nan; 3];
        for (slot, i) in x.iter_mut().zip(inputs) {
            let at = if i.len() == 1 { 0 } else { r };
            *slot = i.get(at).copied().unwrap_or(nan);
        }
        match row_values(function, x) {
            Ok(v) => {
                for (o, val) in outputs.iter_mut().zip(v) {
                    if let Some(cell) = o.get_mut(r) {
                        *cell = val;
                    }
                }
                *status = 0;
            }
            Err(e) => {
                for o in outputs.iter_mut() {
                    if let Some(cell) = o.get_mut(r) {
                        *cell = nan;
                    }
                }
                *status = status_code(&e);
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

 
fn check_batch_counts(
    f: &Function,
    inputs: &[&[f64]],
    outputs: &[Option<&mut [f64]>],
    stats: &[BulkStatistics<'_, '_>],
) -> Result<(), CallError> {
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
    if !stats.is_empty() && stats.len() != outputs.len() {
        return Err(CallError::StatisticsCount {
            expected: outputs.len(),
            got: stats.len(),
        });
    }
    Ok(())
}

/// Runs a function of [`FUNCTIONS`] on a column of rows, in `f64`, and records statistics of
/// the result columns.
/// # Usage
/// `outputs` has one entry for each result of the function; `None` means the column is not
/// stored (only its statistics are wanted) and nothing is allocated. `stats` is empty or has one
/// [`BulkStatistics`] for each result column; a default value records nothing. Row `r` of the
/// call is row `first_row + r` of the file: pass the row where a chunk starts, and the
/// statistics continue over the chunks. The group numbers of a [`Groups`] are indexed by that
/// row number. A bad row is counted as failed and left out. The statistics describe the results
/// of the formula, not the uncertainty of the inputs.
/// # Errors
/// Returns [`CallError`] before any write for the errors of [`call_batch`], for a wrong number
/// of statistics, and for a group number that is out of range.
/// # Examples
/// ```
/// use ricemath_steam::bulk::{BulkStatistics, RunningSummary, call_batch_stats, find};
/// let id = find("saturation_pressure").unwrap().id;
/// let t = [300.0, -1.0, 400.0];
/// let mut s = RunningSummary::new();
/// let mut stats = [BulkStatistics { summary: Some(&mut s), ..Default::default() }];
/// let mut status = [0; 3];
/// call_batch_stats(id, &[&t], &mut [None], &mut status, 10, &mut stats).unwrap();
/// assert_eq!((s.count(), s.failed()), (2, 1));
/// assert_eq!(s.min().map(|m| m.0), Some(10));
/// ```
/// # References
/// The running mean and variance use the update of Welford (1962) and the merge of two parts
/// of Chan, Golub and `LeVeque` (1983), in the shared number crate (`num_core::bulk`).
/// - Welford, B. P. (1962). Note on a Method for Calculating Corrected Sums of Squares and
///   Products. Technometrics 4(3), 419-420. doi:10.1080/00401706.1962.10490022
/// - Chan, T. F., Golub, G. H. and `LeVeque`, R. J. (1983). Algorithms for Computing the Sample
///   Variance: Analysis and Recommendations. The American Statistician 37(3), 242-247.
///   doi:10.1080/00031305.1983.10483115
///
/// The text of both works was not read for this row; no page or equation is cited.
/// # See also
/// [`call_batch`], [`merge_statistics`].
pub fn call_batch_stats(
    function: u16,
    inputs: &[&[f64]],
    outputs: &mut [Option<&mut [f64]>],
    row_status: &mut [i32],
    first_row: u64,
    stats: &mut [BulkStatistics<'_, '_>],
) -> Result<(), CallError> {
    let f = FUNCTIONS
        .get(usize::from(function))
        .ok_or(CallError::UnknownFunction(function))?;
    check_batch_counts(f, inputs, outputs, stats)?;
    let n = row_status.len();
    for i in inputs {
        if i.len() != n && i.len() != 1 {
            return Err(CallError::LengthMismatch {
                rows: n,
                got: i.len(),
            });
        }
    }
    for o in outputs.iter().flatten() {
        if o.len() != n {
            return Err(CallError::LengthMismatch {
                rows: n,
                got: o.len(),
            });
        }
    }
    let end = first_row
        .checked_add(n as u64)
        .ok_or(CallError::Statistics(BulkError::RowOutOfRange {
            row: first_row,
        }))?;
    for s in stats.iter() {
        s.check().map_err(CallError::Statistics)?;
        if let Some(g) = s
            .groups
            .as_ref()
            .filter(|g| (g.ids.len() as u64) < end && n > 0)
        {
            return Err(CallError::Statistics(BulkError::RowOutOfRange {
                row: g.ids.len() as u64,
            }));
        }
    }
    let nan = f64::NAN;
    for (r, status) in row_status.iter_mut().enumerate() {
        let mut x = [nan; 3];
        for (slot, i) in x.iter_mut().zip(inputs) {
            let at = if i.len() == 1 { 0 } else { r };
            *slot = i.get(at).copied().unwrap_or(nan);
        }
        let row = first_row + r as u64;
        let result = row_values(function, x);
        *status = result.as_ref().err().map_or(0, status_code);
        let v = result.unwrap_or([nan; NO]);
        for (c, o) in outputs.iter_mut().enumerate() {
            if let Some(cell) = o.as_mut().and_then(|o| o.get_mut(r)) {
                *cell = v.get(c).copied().unwrap_or(nan);
            }
        }
        for (c, s) in stats.iter_mut().enumerate() {
            let value = if *status == 0 {
                v.get(c).copied()
            } else {
                None
            };
            s.record(row, value).map_err(CallError::Statistics)?;
        }
    }
    Ok(())
}

/// Adds the statistics `other` to `target`: the join of two chunks or of the parts of four
/// threads.
/// # Usage
/// Both values need the same parts: a summary in both or in none, the same limits in the same
/// order, histograms with equal edges and bins, and the same number of group summaries. A
/// failed row is counted and left out. The count, the failed count, the smallest and the largest
/// value with their rows equal one call over all rows; the last bits of the mean and the standard
/// deviation can differ. A percentile from a histogram is a range between two bin edges:
/// [`Histogram::quantile_bounds`].
/// # Errors
/// Returns [`CallError::StatisticsShape`] when the parts differ. `target` is not changed then.
/// # Examples
/// ```
/// use ricemath_steam::bulk::{BulkStatistics, RunningSummary, merge_statistics};
/// let (mut a, mut b) = (RunningSummary::new(), RunningSummary::new());
/// a.push(0, 1.0);
/// b.push(1, 3.0);
/// let mut x = BulkStatistics { summary: Some(&mut a), ..Default::default() };
/// let y = BulkStatistics { summary: Some(&mut b), ..Default::default() };
/// merge_statistics(&mut x, &y).unwrap();
/// assert_eq!(a.mean(), Some(2.0));
/// ```
/// # References
/// The merge of two running summaries is the pairwise update of Chan, Golub and `LeVeque` (1983).
/// The text was not read for this row; no page or equation is cited.
/// - Chan, T. F., Golub, G. H. and `LeVeque`, R. J. (1983). Algorithms for Computing the Sample
///   Variance: Analysis and Recommendations. The American Statistician 37(3), 242-247.
///   doi:10.1080/00031305.1983.10483115
/// # See also
/// [`call_batch_stats`].
pub fn merge_statistics(
    target: &mut BulkStatistics<'_, '_>,
    other: &BulkStatistics<'_, '_>,
) -> Result<(), CallError> {
    let same_limits = target.limits.len() == other.limits.len()
        && target
            .limits
            .iter()
            .zip(other.limits.iter())
            .all(|(a, b)| a.limit.to_bits() == b.limit.to_bits());
    let same_groups = match (&target.groups, &other.groups) {
        (None, None) => true,
        (Some(a), Some(b)) => a.summaries.len() == b.summaries.len(),
        _ => false,
    };
    if !same_limits
        || !same_groups
        || target.summary.is_some() != other.summary.is_some()
        || target.histogram.is_some() != other.histogram.is_some()
    {
        return Err(CallError::StatisticsShape);
    }
    if let (Some(a), Some(b)) = (target.histogram.as_deref_mut(), other.histogram.as_deref()) {
        a.merge(b).map_err(|_| CallError::StatisticsShape)?;
    }
    if let (Some(a), Some(b)) = (target.summary.as_deref_mut(), other.summary.as_deref()) {
        a.merge(b);
    }
    for (a, b) in target.limits.iter_mut().zip(other.limits.iter()) {
        a.merge(b).map_err(|_| CallError::StatisticsShape)?;
    }
    if let (Some(a), Some(b)) = (target.groups.as_mut(), other.groups.as_ref()) {
        for (x, y) in a.summaries.iter_mut().zip(b.summaries.iter()) {
            x.merge(y);
        }
    }
    Ok(())
}
