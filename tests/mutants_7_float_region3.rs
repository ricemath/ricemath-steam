//! Tests that pin the code facts behind the equivalent mutants of mutation row 7
//! (`docs/mutants/7-float-region3.md`).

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

/// The liquid root is above 322 and the vapor root below 322, so the scan guards never return.
#[test]
fn saturation_roots_stay_clear_of_the_scan_guards() -> Result<(), Error> {
    for t in sweep() {
        let l = saturated_liquid_region3(t)?;
        let v = saturated_vapor_region3(t)?;
        assert!(l.rho > 322.0, "t = {t}, rho = {}", l.rho);
        assert!(v.rho < 322.0, "t = {t}, rho = {}", v.rho);
    }
    Ok(())
}

/// `from_f64` for f32: exact values, signs, the carry to infinity and full-payload NaNs.
#[test]
fn from_f64_f32_bits_at_exact_points() {
    let cases: [(f64, u32); 7] = [
        (1.0, 0x3f80_0000),
        (-2.0, 0xc000_0000),
        (-0.0, 0x8000_0000),
        (f64::from(f32::MAX), 0x7f7f_ffff),
        (f64::INFINITY, 0x7f80_0000),
        (f64::NEG_INFINITY, 0xff80_0000),
        (3.5e38, 0x7f80_0000),
    ];
    for (v, bits) in cases {
        assert_eq!(<f32 as Float>::from_f64(v).to_bits(), bits, "v = {v:e}");
    }
    let nan = <f32 as Float>::from_f64(f64::from_bits(0x7fff_ffff_ffff_ffff));
    assert_eq!(nan.to_bits(), 0x7fff_ffff);
    let neg = <f32 as Float>::from_f64(f64::from_bits(0xfff0_0000_0000_0001));
    assert_eq!(neg.to_bits(), 0xffc0_0000);
}
