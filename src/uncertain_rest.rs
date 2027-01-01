//! Remaining measured-input forms. Nominal values retain the plain result bits.
//!
//! Standard deviations use first-order propagation for independent inputs. The state
//! fields share inputs and are correlated: their separate deviations are not a covariance
//! matrix. Undefined wet fields and fields without a unique finite slope are unavailable.
//! Precision: slopes are evaluated in f64 and rounded once to the requested float type.

use crate::by_name::Property;
use crate::steam_u::{UncertainState, state_array};
use crate::uncertain::{Field, Measured, Unavailable, Uncertain, UncertainError};
use crate::{Error, Float, State};

#[path = "generated/uncertain_rest.rs"]
mod scalars;
pub use scalars::{
    ionization_pkw_pt_u, ionization_pkw_saturated_liquid_u, ionization_pkw_u, neutral_ph_u,
    property_text_u, property_u,
};

fn state_result<T: Float>(
    plain: &State<T>,
    f: impl Fn(&[f64; 2]) -> Result<State<f64>, Error>,
    names: &[&'static str; 2],
    x: [Measured<T>; 2],
) -> UncertainState<T> {
    let unavailable = Unavailable {
        reason: "field has no single finite value or slope",
    };
    let mut fields: [Field<T>; 10] = [Err(unavailable); 10];
    for (i, (out, value)) in fields.iter_mut().zip(state_array(plain)).enumerate() {
        if !value.to_f64().is_finite() {
            continue;
        }
        let spreads = crate::numeric_slope::std_devs(
            |x| {
                f(x).ok()
                    .and_then(|s| state_array(&s).get(i).copied())
                    .map(|v| [v])
            },
            names,
            &x.map(|v| v.value().to_f64()),
            &x.map(|v| v.std_dev().to_f64()),
        );
        if let Ok(([d], warning)) = spreads {
            *out = Ok(Uncertain {
                value,
                std_dev: T::from_f64(d),
                warning,
            });
        }
    }
    let [p, t, rho, v, u, h, s, cp, cv, w] = fields;
    UncertainState {
        p,
        t,
        rho,
        v,
        u,
        h,
        s,
        cp,
        cv,
        w,
    }
}

/// [`crate::state_pairs::state_px`] with independent measured inputs.
///
/// Precision: checked numerical slopes in f64, rounded once to T. Values retain the plain bits.
/// Separate fields share inputs; use a covariance calculation before combining them.
///
/// # Usage
/// Units and valid range are those of the plain function. Undefined wet fields are unavailable.
///
/// # Errors
/// Those of the plain call. A field without a single finite slope is unavailable.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v.abs() * 0.001).unwrap();
/// let r = ricemath_steam::uncertain_rest::state_px_u(m(1.0), m(0.5)).unwrap();
/// assert!(r.p.unwrap().std_dev >= 0.0);
/// ```
///
/// # See also
/// [`crate::state_pairs::state_px`], [`UncertainState`].
pub fn state_px_u<T: Float>(
    p: Measured<T>,
    x: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let plain = crate::state_pairs::state_px(p.value(), x.value())?;
    Ok(state_result(
        &plain,
        |[a, b]| crate::state_pairs::state_px(*a, *b),
        &["p", "x"],
        [p, x],
    ))
}

/// [`crate::state_pairs::state_tx`] with independent measured inputs.
///
/// Precision: checked numerical slopes in f64, rounded once to T. Values retain the plain bits.
/// Separate fields share inputs; use a covariance calculation before combining them.
///
/// # Usage
/// Units and valid range are those of the plain function. Undefined wet fields are unavailable.
///
/// # Errors
/// Those of the plain call. A field without a single finite slope is unavailable.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v.abs() * 0.001).unwrap();
/// let r = ricemath_steam::uncertain_rest::state_tx_u(m(450.0), m(0.5)).unwrap();
/// assert!(r.p.unwrap().std_dev >= 0.0);
/// ```
///
/// # See also
/// [`crate::state_pairs::state_tx`], [`UncertainState`].
pub fn state_tx_u<T: Float>(
    t: Measured<T>,
    x: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let plain = crate::state_pairs::state_tx(t.value(), x.value())?;
    Ok(state_result(
        &plain,
        |[a, b]| crate::state_pairs::state_tx(*a, *b),
        &["t", "x"],
        [t, x],
    ))
}

/// [`crate::state_pairs::state_ts`] with independent measured inputs.
///
/// Precision: checked numerical slopes in f64, rounded once to T. Values retain the plain bits.
/// Separate fields share inputs; use a covariance calculation before combining them.
///
/// # Usage
/// Units and valid range are those of the plain function. Undefined wet fields are unavailable.
///
/// # Errors
/// Those of the plain call. A field without a single finite slope is unavailable.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v.abs() * 0.001).unwrap();
/// let r = ricemath_steam::uncertain_rest::state_ts_u(m(700.0), m(7.0)).unwrap();
/// assert!(r.p.unwrap().std_dev >= 0.0);
/// ```
///
/// # See also
/// [`crate::state_pairs::state_ts`], [`UncertainState`].
pub fn state_ts_u<T: Float>(
    t: Measured<T>,
    s: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let plain = crate::state_pairs::state_ts(t.value(), s.value())?;
    Ok(state_result(
        &plain,
        |[a, b]| crate::state_pairs::state_ts(*a, *b),
        &["t", "s"],
        [t, s],
    ))
}

/// [`crate::state_pairs::state_tv`] with independent measured inputs.
///
/// Precision: checked numerical slopes in f64, rounded once to T. Values retain the plain bits.
/// Separate fields share inputs; use a covariance calculation before combining them.
///
/// # Usage
/// Units and valid range are those of the plain function. Undefined wet fields are unavailable.
///
/// # Errors
/// Those of the plain call. A field without a single finite slope is unavailable.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v.abs() * 0.001).unwrap();
/// let r = ricemath_steam::uncertain_rest::state_tv_u(m(700.0), m(0.3)).unwrap();
/// assert!(r.p.unwrap().std_dev >= 0.0);
/// ```
///
/// # See also
/// [`crate::state_pairs::state_tv`], [`UncertainState`].
pub fn state_tv_u<T: Float>(
    t: Measured<T>,
    v: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let plain = crate::state_pairs::state_tv(t.value(), v.value())?;
    Ok(state_result(
        &plain,
        |[a, b]| crate::state_pairs::state_tv(*a, *b),
        &["t", "v"],
        [t, v],
    ))
}

/// [`crate::state_pairs::state_trho`] with independent measured inputs.
///
/// Precision: checked numerical slopes in f64, rounded once to T. Values retain the plain bits.
/// Separate fields share inputs; use a covariance calculation before combining them.
///
/// # Usage
/// Units and valid range are those of the plain function. Undefined wet fields are unavailable.
///
/// # Errors
/// Those of the plain call. A field without a single finite slope is unavailable.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v.abs() * 0.001).unwrap();
/// let r = ricemath_steam::uncertain_rest::state_trho_u(m(700.0), m(3.0)).unwrap();
/// assert!(r.p.unwrap().std_dev >= 0.0);
/// ```
///
/// # See also
/// [`crate::state_pairs::state_trho`], [`UncertainState`].
pub fn state_trho_u<T: Float>(
    t: Measured<T>,
    rho: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let plain = crate::state_pairs::state_trho(t.value(), rho.value())?;
    Ok(state_result(
        &plain,
        |[a, b]| crate::state_pairs::state_trho(*a, *b),
        &["t", "rho"],
        [t, rho],
    ))
}

/// [`crate::state_pairs::state_pv`] with independent measured inputs.
///
/// Precision: checked numerical slopes in f64, rounded once to T. Values retain the plain bits.
/// Separate fields share inputs; use a covariance calculation before combining them.
///
/// # Usage
/// Units and valid range are those of the plain function. Undefined wet fields are unavailable.
///
/// # Errors
/// Those of the plain call. A field without a single finite slope is unavailable.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v.abs() * 0.001).unwrap();
/// let r = ricemath_steam::uncertain_rest::state_pv_u(m(1.0), m(0.3)).unwrap();
/// assert!(r.p.unwrap().std_dev >= 0.0);
/// ```
///
/// # See also
/// [`crate::state_pairs::state_pv`], [`UncertainState`].
pub fn state_pv_u<T: Float>(
    p: Measured<T>,
    v: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let plain = crate::state_pairs::state_pv(p.value(), v.value())?;
    Ok(state_result(
        &plain,
        |[a, b]| crate::state_pairs::state_pv(*a, *b),
        &["p", "v"],
        [p, v],
    ))
}

/// [`crate::state_pairs::state_hs`] with independent measured inputs.
///
/// Precision: checked numerical slopes in f64, rounded once to T. Values retain the plain bits.
/// Separate fields share inputs; use a covariance calculation before combining them.
///
/// # Usage
/// Units and valid range are those of the plain function. Undefined wet fields are unavailable.
///
/// # Errors
/// Those of the plain call. A field without a single finite slope is unavailable.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v.abs() * 0.001).unwrap();
/// let r = ricemath_steam::uncertain_rest::state_hs_u(m(3000.0), m(7.0)).unwrap();
/// assert!(r.p.unwrap().std_dev >= 0.0);
/// ```
///
/// # See also
/// [`crate::state_pairs::state_hs`], [`UncertainState`].
pub fn state_hs_u<T: Float>(
    h: Measured<T>,
    s: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let plain = crate::state_pairs::state_hs(h.value(), s.value())?;
    Ok(state_result(
        &plain,
        |[a, b]| crate::state_pairs::state_hs(*a, *b),
        &["h", "s"],
        [h, s],
    ))
}

/// [`crate::by_name::state_from`] with independent measured inputs.
///
/// Precision: checked numerical slopes in f64, rounded once to T. Values retain the plain bits.
/// Separate fields share inputs; use a covariance calculation before combining them.
///
/// # Usage
/// Units and valid range are those of the plain function. Undefined wet fields are unavailable.
///
/// # Errors
/// Those of the plain call. A field without a single finite slope is unavailable.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v.abs() * 0.001).unwrap();
/// let r = ricemath_steam::uncertain_rest::state_from_u(ricemath_steam::by_name::Property::Pressure, m(10.0), ricemath_steam::by_name::Property::Temperature, m(700.0)).unwrap();
/// assert!(r.p.unwrap().std_dev >= 0.0);
/// ```
///
/// # See also
/// [`crate::by_name::state_from`], [`UncertainState`].
pub fn state_from_u<T: Float>(
    input1: Property,
    value1: Measured<T>,
    input2: Property,
    value2: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let plain = crate::by_name::state_from(input1, value1.value(), input2, value2.value())?;
    Ok(state_result(
        &plain,
        |[a, b]| crate::by_name::state_from(input1, *a, input2, *b),
        &["value1", "value2"],
        [value1, value2],
    ))
}
