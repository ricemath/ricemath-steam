// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Scalar uncertainty forms generated from plain signatures.
use crate::Float;
use crate::by_name::Property;
use crate::numeric_slope::std_devs;
use crate::uncertain::{Measured, Uncertain, UncertainError};

/// [`property`](crate::by_name::property) for independent measured inputs.
///
/// Central differences check both sides and two widths. The nominal result keeps the plain bits.
/// Precision: f64 slopes, rounded once for T; first-order propagation, without output correlations.
///
/// # Usage
/// Use the units and ranges of the plain function.
///
/// # Errors
/// The plain errors, or an unavailable result if there is no single finite slope.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_steam::uncertain_rest::property_u(ricemath_steam::by_name::Property::Density, ricemath_steam::by_name::Property::Pressure, m(10.0, 0.01), ricemath_steam::by_name::Property::Temperature, m(700.0, 0.7)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`crate::by_name::property`].
pub fn property_u<T: Float>(
    output: Property,
    input1: Property,
    value1: Measured<T>,
    input2: Property,
    value2: Measured<T>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::by_name::property(output, input1, value1.value(), input2, value2.value())?;
    let (spread, warning) = std_devs(
        |[value1, value2]: &[f64; 2]| {
            crate::by_name::property::<f64>(output, input1, *value1, input2, *value2)
                .ok()
                .map(|r| [r])
        },
        &["value1", "value2"],
        &[value1.value().to_f64(), value2.value().to_f64()],
        &[value1.std_dev().to_f64(), value2.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`property_text`](crate::by_name::property_text) for independent measured inputs.
///
/// Central differences check both sides and two widths. The nominal result keeps the plain bits.
/// Precision: f64 slopes, rounded once for T; first-order propagation, without output correlations.
///
/// # Usage
/// Use the units and ranges of the plain function.
///
/// # Errors
/// The plain errors, or an unavailable result if there is no single finite slope.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_steam::uncertain_rest::property_text_u("D", "P", m(10.0, 0.01), "T", m(700.0, 0.7)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`crate::by_name::property_text`].
pub fn property_text_u<T: Float>(
    output: &str,
    input1: &str,
    value1: Measured<T>,
    input2: &str,
    value2: Measured<T>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::by_name::property_text(output, input1, value1.value(), input2, value2.value())?;
    let (spread, warning) = std_devs(
        |[value1, value2]: &[f64; 2]| {
            crate::by_name::property_text::<f64>(output, input1, *value1, input2, *value2)
                .ok()
                .map(|r| [r])
        },
        &["value1", "value2"],
        &[value1.value().to_f64(), value2.value().to_f64()],
        &[value1.std_dev().to_f64(), value2.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`ionization_pkw`](crate::ionization::ionization_pkw) for independent measured inputs.
///
/// Central differences check both sides and two widths. The nominal result keeps the plain bits.
/// Precision: f64 slopes, rounded once for T; first-order propagation, without output correlations.
///
/// # Usage
/// Use the units and ranges of the plain function.
///
/// # Errors
/// The plain errors, or an unavailable result if there is no single finite slope.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_steam::uncertain_rest::ionization_pkw_u(m(300.0, 0.3), m(1000.0, 1.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`crate::ionization::ionization_pkw`].
pub fn ionization_pkw_u<T: Float>(
    t: Measured<T>,
    rho: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::ionization::ionization_pkw(t.value(), rho.value())?;
    let (spread, warning) = std_devs(
        |[t, rho]: &[f64; 2]| {
            crate::ionization::ionization_pkw::<f64>(*t, *rho)
                .ok()
                .map(|r| [r])
        },
        &["t", "rho"],
        &[t.value().to_f64(), rho.value().to_f64()],
        &[t.std_dev().to_f64(), rho.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`ionization_pkw_pt`](crate::ionization::ionization_pkw_pt) for independent measured inputs.
///
/// Central differences check both sides and two widths. The nominal result keeps the plain bits.
/// Precision: f64 slopes, rounded once for T; first-order propagation, without output correlations.
///
/// # Usage
/// Use the units and ranges of the plain function.
///
/// # Errors
/// The plain errors, or an unavailable result if there is no single finite slope.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_steam::uncertain_rest::ionization_pkw_pt_u(m(1.0, 0.001), m(300.0, 0.3)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`crate::ionization::ionization_pkw_pt`].
pub fn ionization_pkw_pt_u<T: Float>(
    p: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::ionization::ionization_pkw_pt(p.value(), t.value())?;
    let (spread, warning) = std_devs(
        |[p, t]: &[f64; 2]| {
            crate::ionization::ionization_pkw_pt::<f64>(*p, *t)
                .ok()
                .map(|r| [r])
        },
        &["p", "t"],
        &[p.value().to_f64(), t.value().to_f64()],
        &[p.std_dev().to_f64(), t.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`ionization_pkw_saturated_liquid`](crate::ionization::ionization_pkw_saturated_liquid) for independent measured inputs.
///
/// Central differences check both sides and two widths. The nominal result keeps the plain bits.
/// Precision: f64 slopes, rounded once for T; first-order propagation, without output correlations.
///
/// # Usage
/// Use the units and ranges of the plain function.
///
/// # Errors
/// The plain errors, or an unavailable result if there is no single finite slope.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_steam::uncertain_rest::ionization_pkw_saturated_liquid_u(m(300.0, 0.3)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`crate::ionization::ionization_pkw_saturated_liquid`].
pub fn ionization_pkw_saturated_liquid_u<T: Float>(
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::ionization::ionization_pkw_saturated_liquid(t.value())?;
    let (spread, warning) = std_devs(
        |[t]: &[f64; 1]| {
            crate::ionization::ionization_pkw_saturated_liquid::<f64>(*t)
                .ok()
                .map(|r| [r])
        },
        &["t"],
        &[t.value().to_f64()],
        &[t.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`neutral_ph`](crate::ionization::neutral_ph) for independent measured inputs.
///
/// Central differences check both sides and two widths. The nominal result keeps the plain bits.
/// Precision: f64 slopes, rounded once for T; first-order propagation, without output correlations.
///
/// # Usage
/// Use the units and ranges of the plain function.
///
/// # Errors
/// The plain errors, or an unavailable result if there is no single finite slope.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_steam::uncertain_rest::neutral_ph_u(m(1.0, 0.001), m(300.0, 0.3)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`crate::ionization::neutral_ph`].
pub fn neutral_ph_u<T: Float>(
    p: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::ionization::neutral_ph(p.value(), t.value())?;
    let (spread, warning) = std_devs(
        |[p, t]: &[f64; 2]| {
            crate::ionization::neutral_ph::<f64>(*p, *t)
                .ok()
                .map(|r| [r])
        },
        &["p", "t"],
        &[p.value().to_f64(), t.value().to_f64()],
        &[p.std_dev().to_f64(), t.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}
