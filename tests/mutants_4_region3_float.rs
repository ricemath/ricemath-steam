//! Tests that pin the code facts behind the equivalent mutants of mutation row 4
//! (`docs/mutants/4-region3-float.md`): the region 3 saturation scans find their root before
//! the guard at 322 kg/m3, and `<f32 as Float>::from_f64` keeps sign and magnitude apart.

use ricemath_steam::region3::{saturated_liquid_region3, saturated_vapor_region3};
use ricemath_steam::{Error, Float};

/// The temperatures of the sweep: both range ends and 47 points between them.
fn sweep() -> Vec<f64> {
    let mut ts = vec![623.15, 647.0];
    for k in 1..48 {
        ts.push(623.15 + (647.0 - 623.15) * f64::from(k) / 48.0);
    }
    ts
}

/// The liquid scan finds a root above 322 for every tested `t` in range, so the guard
/// `lo < 322.0` never returns (the `<=` and `==` mutants of that guard act on no input).
#[test]
fn liquid_root_is_above_the_scan_guard_in_the_whole_range() -> Result<(), Error> {
    for t in sweep() {
        let s = saturated_liquid_region3(t)?;
        assert!(s.rho > 323.0, "t = {t}, rho = {}", s.rho);
    }
    Ok(())
}

/// The vapor scan finds a root below 322 for every tested `t` in range, so the pass at
/// `lo = 322` (the `<=` mutant of `lo < 322.0`) is never reached.
#[test]
fn vapor_root_is_below_the_scan_guard_in_the_whole_range() -> Result<(), Error> {
    for t in sweep() {
        let s = saturated_vapor_region3(t)?;
        assert!(s.rho < 322.0, "t = {t}, rho = {}", s.rho);
    }
    Ok(())
}

/// The range ends are exact limits: a value one step outside is refused.
#[test]
fn region3_saturation_range_ends_are_exact() {
    let below = f64::from_bits(623.15_f64.to_bits() - 1);
    let above = f64::from_bits(647.0_f64.to_bits() + 1);
    for t in [below, above] {
        assert!(matches!(
            saturated_liquid_region3(t),
            Err(Error::OutOfRange { .. })
        ));
        assert!(matches!(
            saturated_vapor_region3(t),
            Err(Error::OutOfRange { .. })
        ));
    }
}

/// The largest magnitude that `from_f64` makes is the carry into infinity, `0x7f80_0000`; the
/// sign bit stays apart from it, so `sign | magnitude` and `sign ^ magnitude` are equal.
#[test]
fn from_f64_rounding_carry_reaches_infinity_without_the_sign_bit() {
    // Half an f32 ulp above f32::MAX: the tie rounds to even, which is the carry to infinity.
    let max_bits = f64::from(f32::MAX).to_bits();
    let tie = f64::from_bits(max_bits + (1_u64 << 28));
    assert_eq!(<f32 as Float>::from_f64(tie).to_bits(), 0x7f80_0000);
    assert_eq!(<f32 as Float>::from_f64(-tie).to_bits(), 0xff80_0000);
    // Just below the tie: f32::MAX itself.
    let below = f64::from_bits(max_bits + (1_u64 << 28) - 1);
    assert_eq!(
        <f32 as Float>::from_f64(below).to_bits(),
        f32::MAX.to_bits()
    );
    assert_eq!(
        <f32 as Float>::from_f64(-below).to_bits(),
        (-f32::MAX).to_bits()
    );
}

/// A NaN with every fraction bit set keeps 23 bits and no bit above the fraction field.
#[test]
fn from_f64_full_payload_nan_stays_in_the_fraction_field() {
    let nan = f64::from_bits(0x7fff_ffff_ffff_ffff);
    assert_eq!(<f32 as Float>::from_f64(nan).to_bits(), 0x7fff_ffff);
    let negative = f64::from_bits(0xffff_ffff_ffff_ffff);
    assert_eq!(<f32 as Float>::from_f64(negative).to_bits(), 0xffff_ffff);
}
