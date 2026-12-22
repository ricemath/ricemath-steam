//! Metastable vapor acceptance tests: independent values, domain, and regression.
mod common;

use common::Value;
use ricemath_steam::{Error, Float, region2_metastable, saturation_temperature};

/// Given independent O/S values and table 18, when evaluated, then every property meets its bound.
#[test]
fn independent_reference_values() {
    for (data, eps) in [
        (include_str!("data/region2_metastable.tsv"), f64::EPSILON),
        (
            include_str!("data/region2_metastable_f32.tsv"),
            f64::from(f32::EPSILON),
        ),
    ] {
        let mut count = 0;
        let mut printed = 0;
        for line in data
            .lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        {
            let f: Vec<_> = line.split('\t').collect();
            let p: f64 = f[1].parse().unwrap();
            let t: f64 = f[2].parse().unwrap();
            let field = f[0].split_once('.').unwrap().1;
            let actual = if eps > f64::EPSILON {
                region2_metastable(<f32 as Float>::from_f64(p), <f32 as Float>::from_f64(t))
                    .unwrap()
                    .field(field)
            } else {
                region2_metastable(p, t).unwrap().field(field)
            };
            let expected: f64 = f[4].parse().unwrap();
            let scale: f64 = f[5].parse().unwrap();
            let k: f64 = f[6].parse().unwrap();
            assert!(
                (actual - expected).abs() <= k * eps * scale,
                "{line}: {actual}"
            );
            if f[7] != "-" {
                let reference: f64 = f[7].parse().unwrap();
                let half_digit: f64 = f[8].parse().unwrap();
                assert!((actual - reference).abs() <= half_digit + k * eps * scale);
                printed += 1;
            }
            count += 1;
        }
        assert!(count >= 100);
        assert_eq!(printed, 18);
    }
}

/// Given invalid arguments, when called, then the first bad argument and its kind are reported.
#[test]
fn input_checks() {
    for p in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 0.0] {
        assert!(matches!(
            region2_metastable(p, f64::NAN),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
    for p in [0.0006, 10.0001] {
        assert!(matches!(
            region2_metastable(p, f64::NAN),
            Err(Error::OutOfRange { name: "p", .. })
        ));
    }
    for t in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 0.0] {
        assert!(matches!(
            region2_metastable(1.0, t),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
    for t in [1.0, 300.0, 454.0, 1000.0] {
        assert!(matches!(
            region2_metastable(1.0, t),
            Err(Error::OutOfRange { name: "t", .. })
        ));
    }
}

/// Given saturation and the 5% moisture line, when crossed, then each domain side is enforced.
#[test]
fn moisture_and_saturation_boundaries() {
    for p in [0.000_611_657_f64, 0.001, 0.1, 1.0, 5.0, 10.0] {
        let ts = saturation_temperature(p).unwrap();
        let hf = ricemath_steam::region1(p, ts).unwrap().h;
        let hg = ricemath_steam::region2(p, ts).unwrap().h;
        let target = hg - 0.05 * (hg - hf);
        assert!(region2_metastable(p, ts).is_ok());
        assert!(matches!(
            region2_metastable(p, ts + 1e-6),
            Err(Error::OutOfRange { name: "t", .. })
        ));
        let (mut lo, mut hi) = (ts * 0.5, ts);
        for _ in 0..60 {
            let mid = lo + (hi - lo) * 0.5;
            if region2_metastable(p, mid).is_ok() {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        let edge = region2_metastable(p, hi).unwrap();
        assert!((edge.h - target).abs() < 1e-9);
        assert!(region2_metastable(p, hi + 1e-6).is_ok());
        assert!(matches!(
            region2_metastable(p, lo - 1e-6),
            Err(Error::OutOfRange { name: "t", .. })
        ));
        let p32 = <f32 as Float>::from_f64(p);
        let ts32 = <f32 as Float>::from_f64(saturation_temperature(f64::from(p32)).unwrap());
        assert!(region2_metastable(p32, ts32).is_ok());
    }
}

/// Given vapor states, when warmed, then h rises, energy is conserved and cp > cv > 0.
#[test]
fn physical_relations_and_rounding() {
    let mut previous = 0.0;
    for t in [440.0_f64, 445.0, 450.0] {
        let s = region2_metastable(1.0, t).unwrap();
        assert!(s.h > previous && s.cp > s.cv && s.cv > 0.0);
        assert!((s.h - s.u - 1000.0 * s.p * s.v).abs() < 1e-10);
        assert!((s.rho * s.v - 1.0).abs() < 1e-14);
        let rounded = region2_metastable(1.0_f32, <f32 as Float>::from_f64(t)).unwrap();
        for field in ["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"] {
            assert_eq!(
                rounded.field(field),
                f64::from(<f32 as Float>::from_f64(s.field(field)))
            );
        }
        previous = s.h;
    }
}

/// Given stable region 2 fixtures, when replayed, then its O/T/P counts and values are unchanged.
#[test]
fn stable_region2_regression() {
    assert_eq!(
        common::replay::<f64, _, _>("region2", |a| ricemath_steam::region2(a[0], a[1])).counts(),
        (1416, 104, 18)
    );
    assert_eq!(
        common::replay::<f32, _, _>("region2", |a| ricemath_steam::region2(a[0], a[1])).counts(),
        (1416, 104, 6)
    );
}
