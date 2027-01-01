//! State uncertainty regression tests.
mod uncertain_rest_support;
use ricemath_steam::{State, select::UncertainState};
use uncertain_rest_support::{check, m};
fn values(s: State<f64>) -> [f64; 10] {
    [s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w]
}
fn fields(s: &UncertainState<f64>) -> [(f64, f64); 10] {
    [s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w]
        .map(|f| f.map_or((0.0, 0.0), |r| (r.value, r.std_dev)))
}

#[test]
fn state_px_u_agrees_with_monte_carlo() {
    // Given independent measured inputs, when propagated, then all finite fields match the nominal bits and Monte Carlo spread.
    let r = ricemath_steam::uncertain_rest::state_px_u(m(1.0, 1.0 * 0.001), m(0.5, 0.5 * 0.001))
        .unwrap();
    let f = |[a, b]: &[f64; 2]| {
        values(ricemath_steam::state_pairs::state_px(*a, *b).unwrap())
            .map(|v| if v.is_finite() { v } else { 0.0 })
    };
    check(
        "state_px",
        [1.0, 0.5],
        [1.0 * 0.001, 0.5 * 0.001],
        f,
        fields(&r),
    );
}

#[test]
fn state_tx_u_agrees_with_monte_carlo() {
    // Given independent measured inputs, when propagated, then all finite fields match the nominal bits and Monte Carlo spread.
    let r =
        ricemath_steam::uncertain_rest::state_tx_u(m(450.0, 450.0 * 0.001), m(0.5, 0.5 * 0.001))
            .unwrap();
    let f = |[a, b]: &[f64; 2]| {
        values(ricemath_steam::state_pairs::state_tx(*a, *b).unwrap())
            .map(|v| if v.is_finite() { v } else { 0.0 })
    };
    check(
        "state_tx",
        [450.0, 0.5],
        [450.0 * 0.001, 0.5 * 0.001],
        f,
        fields(&r),
    );
}

#[test]
fn state_from_u_agrees_with_monte_carlo() {
    // Given independent measured inputs, when propagated, then all finite fields match the nominal bits and Monte Carlo spread.
    let r = ricemath_steam::uncertain_rest::state_from_u(
        ricemath_steam::by_name::Property::Pressure,
        m(10.0, 10.0 * 0.001),
        ricemath_steam::by_name::Property::Temperature,
        m(700.0, 700.0 * 0.001),
    )
    .unwrap();
    let f = |[a, b]: &[f64; 2]| {
        values(
            ricemath_steam::by_name::state_from(
                ricemath_steam::by_name::Property::Pressure,
                *a,
                ricemath_steam::by_name::Property::Temperature,
                *b,
            )
            .unwrap(),
        )
        .map(|v| if v.is_finite() { v } else { 0.0 })
    };
    check(
        "state_from",
        [10.0, 700.0],
        [10.0 * 0.001, 700.0 * 0.001],
        f,
        fields(&r),
    );
}

fn analytic_inverse(
    plain: State<f64>,
    got: &UncertainState<f64>,
    indices: [usize; 2],
    u: [f64; 2],
) {
    let forward =
        ricemath_steam::select::state_pt_propagate(&[plain.p, plain.t], &[0.0, 0.0], None).unwrap();
    let grad = forward.map(|r| r.unwrap().gradient);
    let [a, b] = indices.map(|i| grad[i]);
    let det = a[0] * b[1] - a[1] * b[0];
    for ((value, result), g) in values(plain).into_iter().zip(fields(got)).zip(grad) {
        let d0 = (g[0] * b[1] - g[1] * b[0]) / det;
        let d1 = (g[1] * a[0] - g[0] * a[1]) / det;
        let expected = libm::hypot(d0 * u[0], d1 * u[1]);
        assert_eq!(value.to_bits(), result.0.to_bits());
        assert!(
            (result.1 - expected).abs() <= 1e-6 * expected + 1e-10,
            "{} versus {expected}",
            result.1
        );
    }
}

#[test]
fn state_ts_u_agrees_with_analytic_inverse() {
    // Given a smooth state, when the forward analytic Jacobian is inverted, then every propagated deviation agrees.
    let plain = ricemath_steam::state_pairs::state_ts(700.0, 7.0).unwrap();
    let r =
        ricemath_steam::uncertain_rest::state_ts_u(m(700.0, 700.0 * 0.001), m(7.0, 7.0 * 0.001))
            .unwrap();
    analytic_inverse(plain, &r, [1, 6], [700.0 * 0.001, 7.0 * 0.001]);
}

#[test]
fn state_tv_u_agrees_with_analytic_inverse() {
    // Given a smooth state, when the forward analytic Jacobian is inverted, then every propagated deviation agrees.
    let plain = ricemath_steam::state_pairs::state_tv(700.0, 0.3).unwrap();
    let r =
        ricemath_steam::uncertain_rest::state_tv_u(m(700.0, 700.0 * 0.001), m(0.3, 0.3 * 0.001))
            .unwrap();
    analytic_inverse(plain, &r, [1, 3], [700.0 * 0.001, 0.3 * 0.001]);
}

#[test]
fn state_trho_u_agrees_with_analytic_inverse() {
    // Given a smooth state, when the forward analytic Jacobian is inverted, then every propagated deviation agrees.
    let plain = ricemath_steam::state_pairs::state_trho(700.0, 3.0).unwrap();
    let r =
        ricemath_steam::uncertain_rest::state_trho_u(m(700.0, 700.0 * 0.001), m(3.0, 3.0 * 0.001))
            .unwrap();
    analytic_inverse(plain, &r, [1, 2], [700.0 * 0.001, 3.0 * 0.001]);
}

#[test]
fn state_pv_u_agrees_with_analytic_inverse() {
    // Given a smooth state, when the forward analytic Jacobian is inverted, then every propagated deviation agrees.
    let plain = ricemath_steam::state_pairs::state_pv(1.0, 0.3).unwrap();
    let r = ricemath_steam::uncertain_rest::state_pv_u(m(1.0, 1.0 * 0.001), m(0.3, 0.3 * 0.001))
        .unwrap();
    analytic_inverse(plain, &r, [0, 3], [1.0 * 0.001, 0.3 * 0.001]);
}

#[test]
fn state_hs_u_agrees_with_analytic_inverse() {
    // Given a smooth state, when the forward analytic Jacobian is inverted, then every propagated deviation agrees.
    let plain = ricemath_steam::state_pairs::state_hs(3000.0, 7.0).unwrap();
    let r =
        ricemath_steam::uncertain_rest::state_hs_u(m(3000.0, 3000.0 * 0.001), m(7.0, 7.0 * 0.001))
            .unwrap();
    analytic_inverse(plain, &r, [5, 6], [3000.0 * 0.001, 7.0 * 0.001]);
}

#[test]
fn exact_inputs_keep_f32_bits_and_wet_fields_unavailable() {
    // Given exact measured f32 inputs in a mixture, when propagated, then finite fields retain bits and zero spread and undefined fields are unavailable.
    let p = ricemath_steam::uncertain::Measured::new(1.0_f32, 0.0).unwrap();
    let x = ricemath_steam::uncertain::Measured::new(0.5_f32, 0.0).unwrap();
    let plain = ricemath_steam::state_pairs::state_px(p.value(), x.value()).unwrap();
    let r = ricemath_steam::uncertain_rest::state_px_u(p, x).unwrap();
    assert_eq!(r.h.unwrap().value.to_bits(), plain.h.to_bits());
    assert_eq!(r.h.unwrap().std_dev.to_bits(), 0.0_f32.to_bits());
    assert!(r.cp.is_err() && r.cv.is_err() && r.w.is_err());
}

#[test]
fn invalid_inputs_preserve_plain_errors() {
    // Given invalid nominal inputs, when propagated, then the original error is returned.
    let r = ricemath_steam::uncertain_rest::state_px_u(m(-1.0, 0.1), m(0.5, 0.01));
    assert!(matches!(
        r,
        Err(ricemath_steam::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn scalar_f32_results_keep_the_plain_bits() {
    // Given exact measured f32 inputs, when evaluated, then each scalar form keeps its plain return type and bits.
    use ricemath_steam::{
        by_name::{self, Property},
        ionization, uncertain_rest,
    };
    let m = |v| ricemath_steam::uncertain::Measured::new(v, 0.0_f32).unwrap();
    let a = uncertain_rest::ionization_pkw_u(m(300.0), m(1000.0)).unwrap();
    assert_eq!(
        a.value.to_bits(),
        ionization::ionization_pkw(300.0_f32, 1000.0)
            .unwrap()
            .to_bits()
    );
    let a = uncertain_rest::ionization_pkw_pt_u(m(1.0), m(300.0)).unwrap();
    assert_eq!(
        a.value.to_bits(),
        ionization::ionization_pkw_pt(1.0_f32, 300.0)
            .unwrap()
            .to_bits()
    );
    let a = uncertain_rest::ionization_pkw_saturated_liquid_u(m(300.0)).unwrap();
    assert_eq!(
        a.value.to_bits(),
        ionization::ionization_pkw_saturated_liquid(300.0_f32)
            .unwrap()
            .to_bits()
    );
    let a = uncertain_rest::neutral_ph_u(m(1.0), m(300.0)).unwrap();
    assert_eq!(
        a.value.to_bits(),
        ionization::neutral_ph(1.0_f32, 300.0).unwrap().to_bits()
    );
    let a = uncertain_rest::property_u(
        Property::Density,
        Property::Pressure,
        m(10.0),
        Property::Temperature,
        m(700.0),
    )
    .unwrap();
    assert_eq!(
        a.value.to_bits(),
        by_name::property(
            Property::Density,
            Property::Pressure,
            10.0_f32,
            Property::Temperature,
            700.0
        )
        .unwrap()
        .to_bits()
    );
    let a = uncertain_rest::property_text_u("D", "P", m(10.0), "T", m(700.0)).unwrap();
    assert_eq!(
        a.value.to_bits(),
        by_name::property_text("D", "P", 10.0_f32, "T", 700.0)
            .unwrap()
            .to_bits()
    );
}
