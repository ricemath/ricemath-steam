//! Regression tests of the remaining uncertainty forms.
use ricemath_steam::uncertain::Measured;

#[test]
fn scalar_value_matches_plain_bits() {
    let t = Measured::new(300.0_f64, 0.3).unwrap();
    let rho = Measured::new(1000.0_f64, 1.0).unwrap();
    let r = ricemath_steam::uncertain_rest::ionization_pkw_u(t, rho).unwrap();
    assert_eq!(r.value.to_bits(), ricemath_steam::ionization::ionization_pkw(300.0_f64, 1000.0).unwrap().to_bits());
}
