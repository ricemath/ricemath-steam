//! `quality_ph_u`, `quality_ps_u` and `wet_properties_px_u`: bits, exact inputs, `near_limit` and
//! the errors.

use ricemath_steam::select::{
    quality_ph, quality_ph_propagate, quality_ph_u, quality_ps, quality_ps_u, wet_properties_px,
    wet_properties_px_propagate, wet_properties_px_u,
};
use ricemath_steam::uncertain::{Measured, WarningKind};

#[test]
fn value_bits_equal_the_plain_call_and_exact_inputs_give_zero() {
    let q = quality_ph_u(Measured::exact(1.0_f64), Measured::exact(1500.0)).unwrap();
    assert_eq!(
        q.value.to_bits(),
        quality_ph(1.0_f64, 1500.0).unwrap().to_bits()
    );
    assert_eq!(q.std_dev, 0.0);
    let q = quality_ps_u(Measured::exact(1.0_f64), Measured::exact(4.0)).unwrap();
    assert_eq!(
        q.value.to_bits(),
        quality_ps(1.0_f64, 4.0).unwrap().to_bits()
    );
    let w = wet_properties_px_u(Measured::exact(5.0_f64), Measured::exact(0.4)).unwrap();
    let plain = wet_properties_px(5.0_f64, 0.4).unwrap();
    for (f, p) in w.iter().zip(plain) {
        let f = f.unwrap();
        assert_eq!(f.value.to_bits(), p.to_bits());
        assert_eq!(f.std_dev, 0.0);
    }
}

#[test]
fn f32_forms_round_once() {
    let q = quality_ph_u(Measured::exact(1.0_f32), Measured::exact(1500.0)).unwrap();
    assert_eq!(
        q.value.to_bits(),
        quality_ph(1.0_f32, 1500.0).unwrap().to_bits()
    );
}

#[test]
fn near_limit_names_the_input() {
    // Quality 0.99999: x within 2 standard deviations of 1.
    let w = wet_properties_px_u(
        Measured::new(1.0_f64, 0.001).unwrap(),
        Measured::new(0.99, 0.01).unwrap(),
    )
    .unwrap();
    let h = w[2].unwrap();
    assert_eq!(h.warning.unwrap().kind, WarningKind::NearLimit);
    assert_eq!(h.warning.unwrap().input, "x");
    assert!(h.std_dev > 0.0);
    // Pressure near the lower end of the range.
    let low = wet_properties_px_u(
        Measured::new(0.00062_f64, 0.0001).unwrap(),
        Measured::new(0.5, 0.01).unwrap(),
    )
    .unwrap();
    assert_eq!(low[3].unwrap().warning.unwrap().input, "p");
    // The enthalpy next to the saturated liquid.
    let q = quality_ph_u(
        Measured::new(1.0_f64, 0.001).unwrap(),
        Measured::new(763.0, 2.0).unwrap(),
    );
    assert_eq!(q.unwrap().warning.unwrap().input, "h");
    // An interior point has no warning.
    let q = quality_ph_u(
        Measured::new(1.0_f64, 0.001).unwrap(),
        Measured::new(1500.0, 5.0).unwrap(),
    );
    assert!(q.unwrap().warning.is_none());
}

#[test]
fn errors_are_the_plain_errors_and_bad_std_dev() {
    assert!(quality_ph_u(Measured::exact(1.0_f64), Measured::exact(100.0)).is_err());
    assert!(wet_properties_px_u(Measured::exact(1.0_f64), Measured::exact(1.5)).is_err());
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    assert!(quality_ph_propagate(&[1.0_f64, 1500.0], &[0.0, f64::INFINITY], None).is_err());
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert!(wet_properties_px_propagate(&[1.0_f64, 0.5], &[0.1, 0.1], Some(&bad)).is_err());
    let not_psd = [[1.0, 2.0], [2.0, 1.0]];
    assert!(wet_properties_px_propagate(&[1.0_f64, 0.5], &[0.1, 0.1], Some(&not_psd)).is_err());
}

#[test]
fn gradient_holds_exact_inputs_too() {
    let r = wet_properties_px_propagate(&[1.0_f64, 0.5], &[0.0, 0.0], None).unwrap();
    let h = r[2].as_ref().unwrap();
    assert!(h.gradient[0] != 0.0 && h.gradient[1] > 0.0);
    assert_eq!(h.output.std_dev, 0.0);
}
