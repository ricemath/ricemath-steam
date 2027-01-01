// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Fixed-seed Monte Carlo comparisons.
mod uncertain_rest_support;
use uncertain_rest_support::{check, m};

#[test]
fn property_u_agrees_with_monte_carlo() {
    // Given independent inputs, when propagated, then bits and sampled spread agree.
    let r = ricemath_steam::uncertain_rest::property_u(
        ricemath_steam::by_name::Property::Density,
        ricemath_steam::by_name::Property::Pressure,
        m(10.0, 0.01),
        ricemath_steam::by_name::Property::Temperature,
        m(700.0, 0.7),
    )
    .unwrap();
    let f = |[a2, a4]: &[f64; 2]| {
        [ricemath_steam::by_name::property(
            ricemath_steam::by_name::Property::Density,
            ricemath_steam::by_name::Property::Pressure,
            *a2,
            ricemath_steam::by_name::Property::Temperature,
            *a4,
        )
        .unwrap()]
    };
    check(
        "property",
        [10.0, 700.0],
        [0.01, 0.7],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn property_text_u_agrees_with_monte_carlo() {
    // Given independent inputs, when propagated, then bits and sampled spread agree.
    let r = ricemath_steam::uncertain_rest::property_text_u(
        "D",
        "P",
        m(10.0, 0.01),
        "T",
        m(700.0, 0.7),
    )
    .unwrap();
    let f = |[a2, a4]: &[f64; 2]| {
        [ricemath_steam::by_name::property_text("D", "P", *a2, "T", *a4).unwrap()]
    };
    check(
        "property_text",
        [10.0, 700.0],
        [0.01, 0.7],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn ionization_pkw_u_agrees_with_monte_carlo() {
    // Given independent inputs, when propagated, then bits and sampled spread agree.
    let r =
        ricemath_steam::uncertain_rest::ionization_pkw_u(m(300.0, 0.3), m(1000.0, 1.0)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| [ricemath_steam::ionization::ionization_pkw(*a0, *a1).unwrap()];
    check(
        "ionization_pkw",
        [300.0, 1000.0],
        [0.3, 1.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn ionization_pkw_pt_u_agrees_with_monte_carlo() {
    // Given independent inputs, when propagated, then bits and sampled spread agree.
    let r =
        ricemath_steam::uncertain_rest::ionization_pkw_pt_u(m(1.0, 0.001), m(300.0, 0.3)).unwrap();
    let f =
        |[a0, a1]: &[f64; 2]| [ricemath_steam::ionization::ionization_pkw_pt(*a0, *a1).unwrap()];
    check(
        "ionization_pkw_pt",
        [1.0, 300.0],
        [0.001, 0.3],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn ionization_pkw_saturated_liquid_u_agrees_with_monte_carlo() {
    // Given independent inputs, when propagated, then bits and sampled spread agree.
    let r =
        ricemath_steam::uncertain_rest::ionization_pkw_saturated_liquid_u(m(300.0, 0.3)).unwrap();
    let f = |[a0]: &[f64; 1]| {
        [ricemath_steam::ionization::ionization_pkw_saturated_liquid(*a0).unwrap()]
    };
    check(
        "ionization_pkw_saturated_liquid",
        [300.0],
        [0.3],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn neutral_ph_u_agrees_with_monte_carlo() {
    // Given independent inputs, when propagated, then bits and sampled spread agree.
    let r = ricemath_steam::uncertain_rest::neutral_ph_u(m(1.0, 0.001), m(300.0, 0.3)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| [ricemath_steam::ionization::neutral_ph(*a0, *a1).unwrap()];
    check(
        "neutral_ph",
        [1.0, 300.0],
        [0.001, 0.3],
        f,
        [(r.value, r.std_dev)],
    );
}
