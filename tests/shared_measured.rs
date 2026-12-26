//! The shared measured-value type of `ricemath-core` works in the `_u` functions with no conversion.

use num_core::{Fraction, measured::Measured};
use ricemath_steam::region4::saturation_pressure_u;
use ricemath_steam::uncertain::UncertainError;

#[test]
fn shared_measured_goes_into_a_u_function() {
    let t: Measured<f64> = Measured::new(400.0, 0.5).expect("valid std_dev");
    let r = saturation_pressure_u(t).expect("in range");
    assert!(r.value > 0.0 && r.std_dev > 0.0);
}

#[test]
fn from_fraction_gives_an_input_with_no_uncertainty() {
    let t =
        Measured::<f64>::from_fraction(Fraction::new(400, 1).expect("fraction")).expect("float");
    assert_eq!(t.std_dev(), 0.0);
    let r = saturation_pressure_u(t).expect("in range");
    assert_eq!(
        r.value,
        ricemath_steam::region4::saturation_pressure(400.0).expect("plain")
    );
}

#[test]
fn bad_std_dev_text_is_the_same_as_before() {
    fn make() -> Result<Measured<f64>, UncertainError> {
        Ok(Measured::new(1.0, -1.0)?)
    }
    let e = make().expect_err("negative std_dev");
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
