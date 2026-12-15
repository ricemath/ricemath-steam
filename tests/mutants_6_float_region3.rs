//! Tests that pin the code facts behind the equivalent mutants of mutation row 6
//! (`docs/mutants/6-float-region3.md`): the region 3 saturation scans find their root before
//! the guard at 322 kg/m3, and `<f32 as Float>::from_f64` keeps its bit fields apart.

use ricemath_steam::region3::{saturated_liquid_region3, saturated_vapor_region3};
use ricemath_steam::{Error, Float};

/// Both range ends and 47 points between them.
fn sweep() -> Vec<f64> {
    let mut ts = vec![623.15, 647.0];
    for k in 1..48 {
        ts.push(623.15 + (647.0 - 623.15) * f64::from(k) / 48.0);
    }
    ts
}

/// The liquid root lies above 323 and the vapor root below 322 for every tested `t`, so the
/// scan guards (`lo < 322.0`) never return and their `<=` and `==` mutants act on no input.
#[test]
fn saturation_roots_lie_on_the_right_side_of_the_scan_guards() -> Result<(), Error> {
    for t in sweep() {
        let l = saturated_liquid_region3(t)?;
        let v = saturated_vapor_region3(t)?;
        assert!(l.rho > 323.0, "t = {t}, rho = {}", l.rho);
        assert!(v.rho < 322.0, "t = {t}, rho = {}", v.rho);
    }
    Ok(())
}

/// `from_f64` for f32 at the edges: signed zero, the largest finite value, infinities and a
/// NaN with all fraction bits set (quieted, payload kept), each with the sign apart.
#[test]
fn from_f64_f32_keeps_sign_and_magnitude_apart_at_the_edges() {
    assert_eq!(<f32 as Float>::from_f64(-0.0).to_bits(), 0x8000_0000);
    assert_eq!(
        <f32 as Float>::from_f64(f64::from(f32::MAX)).to_bits(),
        0x7f7f_ffff
    );
    assert_eq!(
        <f32 as Float>::from_f64(f64::INFINITY).to_bits(),
        0x7f80_0000
    );
    assert_eq!(
        <f32 as Float>::from_f64(f64::NEG_INFINITY).to_bits(),
        0xff80_0000
    );
    let nan = f64::from_bits(0xffff_ffff_ffff_ffff);
    assert_eq!(<f32 as Float>::from_f64(nan).to_bits(), 0xffff_ffff);
}
