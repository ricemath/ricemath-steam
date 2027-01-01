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
    ionization_pkw_pt_u, ionization_pkw_saturated_liquid_u, ionization_pkw_u,
    neutral_ph_u, property_text_u, property_u,
};

fn state_result<T: Float>(
    plain: &State<T>,
    f: impl Fn(&[f64; 2]) -> Result<State<f64>, Error>,
    names: &[&'static str; 2],
    x: [Measured<T>; 2],
) -> UncertainState<T> {
    let unavailable = Unavailable { reason: "field has no single finite value or slope" };
    let mut fields: [Field<T>; 10] = [Err(unavailable); 10];
    for (i, (out, value)) in fields.iter_mut().zip(state_array(plain)).enumerate() {
        if !value.to_f64().is_finite() { continue; }
        let spreads = crate::numeric_slope::std_devs(
            |x| f(x).ok().and_then(|s| state_array(&s).get(i).copied()).map(|v| [v]),
            names,
            &x.map(|v| v.value().to_f64()),
            &x.map(|v| v.std_dev().to_f64()),
        );
        if let Ok(([d], warning)) = spreads {
            *out = Ok(Uncertain { value, std_dev: T::from_f64(d), warning });
        }
    }
    let [p, t, rho, v, u, h, s, cp, cv, w] = fields;
    UncertainState { p, t, rho, v, u, h, s, cp, cv, w }
}
