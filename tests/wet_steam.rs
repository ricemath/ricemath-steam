//! Wet-steam oracle, release and property routes.
use ricemath_steam::{
    Error, Float,
    select::{quality_ph, quality_ps, wet_properties_px},
};

fn replay<T: Float>(text: &str) {
    let mut count = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')) {
        let (name, cases) = line.split_once('\t').unwrap();
        for case in cases.split(';') {
            let c: Vec<f64> = case.split(',').map(|v| v.parse().unwrap()).collect();
            let p = T::from_f64(c[0]);
            for (i, a) in c[2..].chunks_exact(4).enumerate() {
                let got = match name {
                    "quality_ph" => quality_ph(p, T::from_f64(a[0])).unwrap(),
                    "quality_ps" => quality_ps(p, T::from_f64(a[0])).unwrap(),
                    _ => wet_properties_px(p, T::from_f64(c[1])).unwrap()[i],
                }
                .to_f64();
                assert!(
                    (got - a[1]).abs() <= a[2] * T::EPSILON.to_f64() * a[3],
                    "{case}: {got}"
                );
            }
            count += 1;
        }
    }
    assert_eq!(count, 90);
}
#[test]
fn oracle_tables() {
    // Given generated rounded inputs, when evaluated, then every field meets its bound.
    replay::<f64>(include_str!("data/wet_steam.tsv"));
    replay::<f32>(include_str!("data/wet_steam_f32.tsv"));
}
#[test]
fn mixture_round_trips() {
    // Given ordered qualities, when mixed and inverted, then quality returns and properties rise.
    for p in [0.001_f64, 0.1, 1.0, 5.0, 10.0, 16.0] {
        let mut previous = wet_properties_px(p, 0.0).unwrap();
        for x in [0.25, 0.5, 0.9, 1.0] {
            let z = wet_properties_px(p, x).unwrap();
            assert!((quality_ph(p, z[2]).unwrap() - x).abs() < 1e-9);
            assert!((quality_ps(p, z[3]).unwrap() - x).abs() < 1e-9);
            for i in 0..4 {
                assert!(z[i] > previous[i]);
            }
            previous = z;
        }
    }
}
#[test]
fn error_names_and_boundaries() {
    // Given invalid arguments, when evaluated, then the first argument error has its own name.
    for p in [f64::NAN, f64::INFINITY, -1.0, 0.0, 1e-4, 20.0] {
        for e in [
            wet_properties_px(p, f64::NAN).unwrap_err(),
            quality_ph(p, f64::NAN).unwrap_err(),
            quality_ps(p, f64::NAN).unwrap_err(),
        ] {
            assert!(matches!(
                e,
                Error::InvalidInput { name: "p", .. } | Error::OutOfRange { name: "p", .. }
            ));
        }
    }
    for x in [f64::NAN, f64::INFINITY, -0.1, 1.1] {
        assert!(matches!(
            wet_properties_px(1.0, x),
            Err(Error::InvalidInput { name: "x", .. } | Error::OutOfRange { name: "x", .. })
        ));
    }
    for (field, name) in [(2, "h"), (3, "s")] {
        let solve = if field == 2 {
            quality_ph::<f64>
        } else {
            quality_ps::<f64>
        };
        for y in [f64::NAN, f64::INFINITY, -f64::INFINITY] {
            assert!(matches!(solve(1.0, y), Err(Error::InvalidInput {name: n, ..}) if n == name));
        }
        for (x, delta) in [(0.0, -1.0), (1.0, 1.0)] {
            assert!(
                matches!(solve(1.0, wet_properties_px(1.0, x).unwrap()[field]+delta), Err(Error::OutOfRange {name: n, ..}) if n == name)
            );
        }
    }
    for t in [273.15, 623.15] {
        let p = ricemath_steam::saturation_pressure::<f64>(t).unwrap();
        assert!(wet_properties_px(p, 0.5).is_ok());
        assert!(wet_properties_px(f32::from_f64(p), 0.5).is_ok());
    }
}

#[test]
fn release_endpoints() {
    // Given printed release temperatures, when inverted, then quality matches within 1e-6.
    let mut count = 0;
    for line in include_str!("fixtures/values.tsv").lines() {
        let c: Vec<_> = line.split('\t').collect();
        if c[0] != "saturation_temperature" || c[7] == "-" {
            continue;
        }
        let p: f64 = c[1].parse().unwrap();
        let t: f64 = c[7].parse().unwrap();
        let lo = wet_properties_px(p, 0.0).unwrap()[2];
        let hi = wet_properties_px(p, 1.0).unwrap()[2];
        for (state, x) in [
            (ricemath_steam::saturated_liquid(t).unwrap(), 0.0),
            (ricemath_steam::saturated_vapor(t).unwrap(), 1.0),
        ] {
            // Printed temperatures can put enthalpy just outside the strict dome.
            assert!((state.h - state.h.clamp(lo, hi)).abs() / (hi - lo) < 1e-6);
            assert!((quality_ph(p, state.h.clamp(lo, hi)).unwrap() - x).abs() < 1e-6);
        }
        count += 1;
    }
    assert_eq!(count, 3);
}
