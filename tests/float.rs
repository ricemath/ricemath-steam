//! Regression checks for rounding at the public float conversion boundary.

use ricemath_steam::Float;

/// Text of a joined file: made at run time, because a fresh clone has only the parts.
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn narrowing_has_no_lint_exception() {
    // Given the conversion source, when inspected, then its lint exception is absent.
    assert!(!include_str!("../src/float.rs").contains("#[expect"));
    assert!(!joined("tools/lint/baseline.txt").contains("src/float.rs"));
}

#[test]
fn rounding_boundaries() {
    // Given adjacent f32 values, when their midpoint and neighbors are converted,
    // then rounding chooses the nearest value and resolves ties to an even significand.
    for exponent in 0..255_u32 {
        for fraction in [0, 1, 2, 0x003f_ffff, 0x007f_fffe, 0x007f_ffff] {
            let lower_bits = (exponent << 23) | fraction;
            let lower = f32::from_bits(lower_bits);
            let upper = f32::from_bits(lower_bits + 1);
            if !upper.is_finite() {
                continue;
            }
            let midpoint = f64::midpoint(f64::from(lower), f64::from(upper));
            let even = if lower_bits & 1 == 0 { lower } else { upper };
            for (value, expected) in [
                (f64::from(lower), lower),
                (f64::from(upper), upper),
                (f64::from_bits(midpoint.to_bits() - 1), lower),
                (midpoint, even),
                (f64::from_bits(midpoint.to_bits() + 1), upper),
            ] {
                for (sign, sign_f32) in [(1.0, 1.0_f32), (-1.0, -1.0_f32)] {
                    assert_eq!(
                        <f32 as Float>::from_f64(value * sign).to_bits(),
                        (expected * sign_f32).to_bits(),
                        "input: {value:?}, sign: {sign}"
                    );
                }
            }
        }
    }
}

#[test]
fn special_values_and_overflow() {
    // Given zeros, extreme values and NaNs, when narrowed, then their classes and signs survive.
    for (input, expected) in [
        (0.0, 0.0_f32),
        (-0.0, -0.0_f32),
        (f64::INFINITY, f32::INFINITY),
        (f64::NEG_INFINITY, f32::NEG_INFINITY),
        (f64::MAX, f32::INFINITY),
        (-f64::MAX, f32::NEG_INFINITY),
        (f64::MIN_POSITIVE, 0.0),
        (-f64::MIN_POSITIVE, -0.0),
        (f64::from_bits(1), 0.0),
    ] {
        assert_eq!(
            <f32 as Float>::from_f64(input).to_bits(),
            expected.to_bits()
        );
    }
    let overflow = f64::from(f32::MAX) + f64::from_bits(1126_u64 << 52);
    assert_eq!(
        <f32 as Float>::from_f64(f64::from_bits(overflow.to_bits() - 1)).to_bits(),
        f32::MAX.to_bits()
    );
    assert_eq!(<f32 as Float>::from_f64(overflow), f32::INFINITY);
    for bits in [
        0x7ff0_0000_0000_0001,
        0x7fff_ffff_ffff_ffff,
        0xfff8_1234_5678_9abc,
    ] {
        assert!(<f32 as Float>::from_f64(f64::from_bits(bits)).is_nan());
    }
}
