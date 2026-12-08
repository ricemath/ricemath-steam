//! Tests that kill mutants of `<f32 as Float>::from_f64` (mutation row 3).

use ricemath_steam::Float;

/// A quiet `f64` NaN keeps the top 23 fraction bits and the quiet bit in `f32`.
#[test]
fn from_f64_nan_keeps_the_top_payload_bits() {
    // Fraction bit 51 (quiet) and bit 29 (the lowest bit that `f32` keeps).
    let quiet = f64::from_bits(0x7ff8_0000_2000_0000);
    assert_eq!(<f32 as Float>::from_f64(quiet).to_bits(), 0x7fc0_0001);
    let negative = f64::from_bits(0xfff8_0000_2000_0000);
    assert_eq!(<f32 as Float>::from_f64(negative).to_bits(), 0xffc0_0001);
}

/// The default quiet NaN stays a NaN; it does not become an infinity.
#[test]
fn from_f64_default_nan_stays_nan() {
    let x = <f32 as Float>::from_f64(f64::NAN);
    assert!(x.is_nan());
    assert_eq!(x.to_bits() & 0x0040_0000, 0x0040_0000);
}

/// A signaling `f64` NaN becomes a quiet `f32` NaN with the kept payload bits.
#[test]
fn from_f64_signaling_nan_is_quieted() {
    let signaling = f64::from_bits(0x7ff0_0000_6000_0000);
    assert_eq!(<f32 as Float>::from_f64(signaling).to_bits(), 0x7fc0_0003);
}
