//! State uncertainty regression tests.
mod uncertain_rest_support;
use ricemath_steam::{State, steam_u::UncertainState};
use uncertain_rest_support::{check, m};
fn values(s: State<f64>) -> [f64; 10] {
    [s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w]
}
fn fields(s: UncertainState<f64>) -> [(f64, f64); 10] {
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
        fields(r),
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
        fields(r),
    );
}

#[test]
fn state_ts_u_agrees_with_monte_carlo() {
    // Given independent measured inputs, when propagated, then all finite fields match the nominal bits and Monte Carlo spread.
    let r =
        ricemath_steam::uncertain_rest::state_ts_u(m(700.0, 700.0 * 0.001), m(7.0, 7.0 * 0.001))
            .unwrap();
    let f = |[a, b]: &[f64; 2]| {
        values(ricemath_steam::state_pairs::state_ts(*a, *b).unwrap())
            .map(|v| if v.is_finite() { v } else { 0.0 })
    };
    check(
        "state_ts",
        [700.0, 7.0],
        [700.0 * 0.001, 7.0 * 0.001],
        f,
        fields(r),
    );
}

#[test]
fn state_tv_u_agrees_with_monte_carlo() {
    // Given independent measured inputs, when propagated, then all finite fields match the nominal bits and Monte Carlo spread.
    let r =
        ricemath_steam::uncertain_rest::state_tv_u(m(700.0, 700.0 * 0.001), m(0.3, 0.3 * 0.001))
            .unwrap();
    let f = |[a, b]: &[f64; 2]| {
        values(ricemath_steam::state_pairs::state_tv(*a, *b).unwrap())
            .map(|v| if v.is_finite() { v } else { 0.0 })
    };
    check(
        "state_tv",
        [700.0, 0.3],
        [700.0 * 0.001, 0.3 * 0.001],
        f,
        fields(r),
    );
}

#[test]
fn state_trho_u_agrees_with_monte_carlo() {
    // Given independent measured inputs, when propagated, then all finite fields match the nominal bits and Monte Carlo spread.
    let r =
        ricemath_steam::uncertain_rest::state_trho_u(m(700.0, 700.0 * 0.001), m(3.0, 3.0 * 0.001))
            .unwrap();
    let f = |[a, b]: &[f64; 2]| {
        values(ricemath_steam::state_pairs::state_trho(*a, *b).unwrap())
            .map(|v| if v.is_finite() { v } else { 0.0 })
    };
    check(
        "state_trho",
        [700.0, 3.0],
        [700.0 * 0.001, 3.0 * 0.001],
        f,
        fields(r),
    );
}

#[test]
fn state_pv_u_agrees_with_monte_carlo() {
    // Given independent measured inputs, when propagated, then all finite fields match the nominal bits and Monte Carlo spread.
    let r = ricemath_steam::uncertain_rest::state_pv_u(m(1.0, 1.0 * 0.001), m(0.3, 0.3 * 0.001))
        .unwrap();
    let f = |[a, b]: &[f64; 2]| {
        values(ricemath_steam::state_pairs::state_pv(*a, *b).unwrap())
            .map(|v| if v.is_finite() { v } else { 0.0 })
    };
    check(
        "state_pv",
        [1.0, 0.3],
        [1.0 * 0.001, 0.3 * 0.001],
        f,
        fields(r),
    );
}

#[test]
fn state_hs_u_agrees_with_monte_carlo() {
    // Given independent measured inputs, when propagated, then all finite fields match the nominal bits and Monte Carlo spread.
    let r =
        ricemath_steam::uncertain_rest::state_hs_u(m(3000.0, 3000.0 * 0.001), m(7.0, 7.0 * 0.001))
            .unwrap();
    let f = |[a, b]: &[f64; 2]| {
        values(ricemath_steam::state_pairs::state_hs(*a, *b).unwrap())
            .map(|v| if v.is_finite() { v } else { 0.0 })
    };
    check(
        "state_hs",
        [3000.0, 7.0],
        [3000.0 * 0.001, 7.0 * 0.001],
        f,
        fields(r),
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
        fields(r),
    );
}
