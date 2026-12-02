//! Thermal coefficient oracle replay and thermodynamic identities.
use ricemath_steam::{Error, Float, select::thermal_coefficients_pt, state_pt};

#[test]
fn physical_properties() {
    // Given liquid water, when evaluated, then expansion changes sign near its density maximum.
    assert!(thermal_coefficients_pt(0.1_f64, 275.0).unwrap()[0] < 0.0);
    assert!(thermal_coefficients_pt(0.1_f64, 300.0).unwrap()[0] > 0.0);
}
