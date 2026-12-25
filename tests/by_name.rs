//! Tests of `ricemath_steam::by_name`: the by-name calls equal the direct functions bit for bit,
//! both orders of each pair, the names and letters, and the errors.
//!
//! Route X: the direct functions of the crate (the same code path). Independent reference
//! values are not used here.

use ricemath_steam::by_name::{Property, property, property_text, state_from};
use ricemath_steam::{Error, select, state_pairs};

const P: Property = Property::Pressure;
const T: Property = Property::Temperature;

#[test]
fn pt_states_equal_direct_for_100_states() {
    let mut n = 0;
    for i in 0..10 {
        for j in 0..10 {
            let p = 1.0 + 0.9 * f64::from(i);
            let t = 400.0 + 20.0 * f64::from(j);
            let a = state_from(P, p, T, t);
            let b = select::state_pt(p, t);
            if let (Ok(a), Ok(b)) = (a, b) {
                assert_eq!(a, b);
                n += 1;
            }
        }
    }
    assert!(n >= 90, "only {n} states in range");
}

#[test]
fn pair_orders_are_equal() {
    let a = state_from(P, 10.0_f64, T, 700.0).unwrap();
    let b = state_from(T, 700.0_f64, P, 10.0).unwrap();
    assert_eq!(a, b);
    let c = state_from(Property::Enthalpy, 3000.0_f64, P, 10.0).unwrap();
    let d = state_from(P, 10.0_f64, Property::Enthalpy, 3000.0).unwrap();
    assert_eq!(c, d);
}

#[test]
fn each_pair_calls_its_function() {
    let s = state_pairs::state_pv(10.0_f64, 0.0).ok();
    assert!(s.is_none(), "v = 0 is not valid");
    let direct = select::state_pt(10.0_f64, 700.0).unwrap();
    let v = property(Property::Volume, P, 10.0_f64, T, 700.0).unwrap();
    assert_eq!(v, direct.v);
    let wet = state_pairs::state_px(1.0_f64, 0.5).unwrap();
    let t_wet = state_from(P, 1.0_f64, Property::Quality, 0.5).unwrap();
    // cp and cv are NaN in the wet region: compare the bits of the fields.
    assert_eq!(wet.t.to_bits(), t_wet.t.to_bits());
    assert_eq!(wet.h.to_bits(), t_wet.h.to_bits());
    assert_eq!(wet.v.to_bits(), t_wet.v.to_bits());
    let tx = state_from(T, wet.t, Property::Quality, 0.5).unwrap();
    // The pair functions solve for the other input: compare to 1e-6 (not bit-equal).
    assert!((tx.p - wet.p).abs() < 1e-6);
    let ts = state_from(T, direct.t, Property::Entropy, direct.s).unwrap();
    assert!((ts.p - direct.p).abs() < 1e-6);
    let hs = state_from(Property::Enthalpy, direct.h, Property::Entropy, direct.s).unwrap();
    assert!((hs.t - direct.t).abs() < 1e-6);
    let td = state_from(T, direct.t, Property::Density, direct.rho).unwrap();
    assert!((td.p - direct.p).abs() < 1e-6);
}

#[test]
fn property_equals_field_of_state() {
    let s = select::state_pt(10.0_f64, 700.0).unwrap();
    let pairs = [
        (Property::Temperature, s.t),
        (Property::Pressure, s.p),
        (Property::Enthalpy, s.h),
        (Property::Entropy, s.s),
        (Property::Volume, s.v),
        (Property::Density, s.rho),
        (Property::InternalEnergy, s.u),
        (Property::Cp, s.cp),
        (Property::Cv, s.cv),
        (Property::SpeedOfSound, s.w),
    ];
    for (o, want) in pairs {
        assert_eq!(property(o, P, 10.0_f64, T, 700.0).unwrap(), want);
    }
}

#[test]
fn names_and_letters_are_equal() {
    let d = property(Property::Density, P, 10.0_f64, T, 700.0).unwrap();
    assert_eq!(
        property_text("density", "pressure", 10.0_f64, "temperature", 700.0).unwrap(),
        d
    );
    assert_eq!(property_text("D", "p", 10.0_f64, "T", 700.0).unwrap(), d);
    assert_eq!(
        property_text("Density", "P", 10.0_f64, "t", 700.0).unwrap(),
        d
    );
    let c = property(Property::Cp, P, 10.0_f64, T, 700.0).unwrap();
    assert_eq!(property_text("C", "P", 10.0_f64, "T", 700.0).unwrap(), c);
    let w = property(Property::SpeedOfSound, P, 10.0_f64, T, 700.0).unwrap();
    assert_eq!(property_text("A", "P", 10.0_f64, "T", 700.0).unwrap(), w);
}

#[test]
fn unknown_name_lists_valid_names() {
    let err = property_text("X", "P", 10.0_f64, "T", 700.0).unwrap_err();
    match err {
        Error::InvalidInput { name, reason } => {
            assert_eq!(name, "output");
            assert!(reason.contains("temperature") && reason.contains("surface_tension"));
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn unsupported_pair_is_an_error() {
    let err = state_from(Property::Viscosity, 1.0_f64, T, 700.0).unwrap_err();
    assert_eq!(
        err,
        Error::InvalidInput {
            name: "input",
            reason: "pair not supported"
        }
    );
}

#[test]
fn quality_of_single_phase_is_error() {
    let err = property(Property::Quality, P, 10.0_f64, T, 700.0).unwrap_err();
    assert!(matches!(err, Error::NoValue { .. }));
}

#[test]
fn transport_in_wet_region_is_error() {
    let err = property(Property::Viscosity, P, 1.0_f64, Property::Quality, 0.5).unwrap_err();
    assert!(matches!(err, Error::NoValue { .. }));
    let err = property(Property::PrandtlNumber, P, 1.0_f64, Property::Quality, 0.5).unwrap_err();
    assert!(matches!(err, Error::NoValue { .. }));
}

#[test]
fn transport_single_phase_is_finite() {
    let mu = property(Property::Viscosity, P, 10.0_f64, T, 700.0).unwrap();
    assert!(mu > 0.0 && mu.is_finite());
    let k = property(Property::ThermalConductivity, P, 10.0_f64, T, 700.0).unwrap();
    assert!(k > 0.0 && k.is_finite());
    let pr = property(Property::PrandtlNumber, P, 10.0_f64, T, 700.0).unwrap();
    assert!(pr > 0.0 && pr.is_finite());
}

#[test]
fn surface_tension_uses_temperature() {
    let sigma = property(Property::SurfaceTension, P, 1.0_f64, T, 400.0).unwrap();
    assert!(sigma > 0.0);
}
