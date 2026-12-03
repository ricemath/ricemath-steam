//! Tests for mutants of `select` that the older tests did not catch.
//!
//! Each test names the function and the boundary that it pins. The reference values are
//! other public functions of the crate or exact limits of the input range.

use ricemath_steam::select::{state_ph, state_ps, wet_properties_px};
use ricemath_steam::{Error, region1, region2, saturation_pressure, saturation_temperature};

const T_MIN: f64 = 273.15;

fn next_down(x: f64) -> f64 {
    f64::from_bits(x.to_bits() - 1)
}

/// The smallest `f64` temperature in `[273.15, 274]` whose saturation pressure is at least `p`,
/// found by a search over the bit patterns.
fn first_temperature_at_or_above(p: f64) -> Result<f64, Error> {
    let (mut lo, mut hi) = (T_MIN.to_bits(), 274.0_f64.to_bits());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if saturation_pressure(f64::from_bits(mid))? >= p {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    Ok(f64::from_bits(lo))
}

fn bits4(a: [f64; 4]) -> [u64; 4] {
    a.map(f64::to_bits)
}

fn liquid_bits(p: f64, t: f64) -> Result<[u64; 4], Error> {
    let s = region1(p, t)?;
    Ok(bits4([s.v, s.u, s.h, s.s]))
}

/// `wet_phases`, pressure gap below 0.000611213 `MPa`: the liquid is at the bisected temperature.
#[test]
fn wet_phases_gap_pressures_use_the_bisected_temperature() -> Result<(), Error> {
    let p_min = saturation_pressure(T_MIN)?;
    assert!(p_min < 0.000_611_213);
    for k in 0..40 {
        let p = p_min * (1.0 + f64::from(k) * 1.0e-8);
        let got = bits4(wet_properties_px(p, 0.0)?);
        let hi = first_temperature_at_or_above(p)?;
        let mut candidates = vec![liquid_bits(p, hi)?];
        if hi > T_MIN {
            candidates.push(liquid_bits(p, next_down(hi))?);
        }
        assert!(candidates.contains(&got), "k = {k}");
    }
    Ok(())
}

/// `wet_phases`, pressure exactly 0.000611213 `MPa`: the saturation temperature is used.
#[test]
fn wet_phases_at_the_gap_limit_use_the_saturation_temperature() -> Result<(), Error> {
    let p = 0.000_611_213;
    let ts = saturation_temperature(p)?;
    let got = bits4(wet_properties_px(p, 0.0)?);
    assert_eq!(got, liquid_bits(p, ts)?);
    Ok(())
}

/// `inverse_state`, pressure exactly the saturation pressure at 273.15 K.
#[test]
fn inverse_state_at_the_lowest_saturation_pressure() -> Result<(), Error> {
    let p = saturation_pressure(T_MIN)?;
    let [_, _, h, s] = wet_properties_px(p, 1.0)?;
    // The saturation temperature of this pressure is out of range, so the state is an error.
    assert!(matches!(
        state_ph(p, h + 1.0),
        Err(Error::OutOfRange { name: "p", .. })
    ));
    assert!(matches!(
        state_ps(p, s + 0.001),
        Err(Error::OutOfRange { name: "p", .. })
    ));
    Ok(())
}

/// `inverse_state`, value exactly at the upper end of the search: the result stays below it.
#[test]
fn inverse_state_at_the_upper_end_stays_below_the_end() -> Result<(), Error> {
    for p in [1.0, 20.0, 50.0, 100.0] {
        let vapor = region2(p, 1073.15)?;
        assert!(state_ph(p, vapor.h)?.t < 1073.15, "h, p = {p}");
        assert!(state_ps(p, vapor.s)?.t < 1073.15, "s, p = {p}");
    }
    for p in [20.0, 50.0, 100.0] {
        let liquid = region1(p, 623.15)?;
        assert!(state_ph(p, liquid.h)?.t < 623.15, "h, p = {p}");
        assert!(state_ps(p, liquid.s)?.t < 623.15, "s, p = {p}");
    }
    for p in [0.1, 1.0, 10.0] {
        let ts = saturation_temperature(p)?;
        let liquid = region1(p, ts)?;
        assert!(state_ph(p, liquid.h)?.t < ts, "h, p = {p}");
        assert!(state_ps(p, liquid.s)?.t < ts, "s, p = {p}");
    }
    Ok(())
}
