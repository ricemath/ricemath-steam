//! Pressure/property inverse states: oracle replay and round trips.
use ricemath_steam::{
    Error, Float, State, region5,
    region5::{region5_ph, region5_ps},
};

fn solve<T: Float>(name: &str, p: T, x: T) -> Result<State<T>, Error> {
    if name == "region5_ph" {
        region5_ph(p, x)
    } else {
        region5_ps(p, x)
    }
}

#[test]
fn release_round_trips() {
    round_trips::<f64>();
    round_trips::<f32>();
}
fn round_trips<T: Float>() {
    // Given release verification states, when inverted, then temperature is recovered.
    for line in include_str!("fixtures/values.tsv").lines() {
        let Ok(c): Result<[&str; 11], _> = line.split('\t').collect::<Vec<_>>().try_into() else {
            continue;
        };
        if c[7] == "-" {
            continue;
        }
        if c[0] != "region5.h" {
            continue;
        }
        let p = c[1].parse::<f64>().unwrap();
        let t = c[2].parse::<f64>().unwrap();
        let st = region5(T::from_f64(p), T::from_f64(t)).unwrap();
        for name in ["region5_ph", "region5_ps"] {
            let x = if name == "region5_ph" { st.h } else { st.s };
            let got = solve(name, st.p, x).unwrap().t.to_f64();
            assert!((got - t).abs() <= (32.0 * T::EPSILON.to_f64() * t).max(1e-9));
        }
    }
}

fn replay<T: Float>(text: &str) {
    let mut groups = std::collections::BTreeMap::new();
    let mut counts = (0, 0, 0);
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let c: [&str; 11] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let (name, field) = c[0].split_once('.').unwrap_or((c[0], "t"));
        let p = T::from_f64(c[1].parse().unwrap());
        let x = T::from_f64(c[2].parse().unwrap());
        let result = solve(name, p, x);
        if c[3] != "-" {
            let code = match result.unwrap_err() {
                Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                Error::OutOfRange { name, .. } => format!("OutOfRange:{name}"),
                e => format!("{e:?}"),
            };
            assert_eq!(code, c[3]);
            counts.1 += 1;
            continue;
        }
        let st = result.unwrap();
        assert!(["t", "v", "h", "s"].contains(&field));
        let y = match field {
            "t" => st.t,
            "v" => st.v,
            "h" => st.h,
            _ => st.s,
        }
        .to_f64();
        let o: f64 = c[4].parse().unwrap();
        let bound =
            c[5].parse::<f64>().unwrap() * c[6].parse::<f64>().unwrap() * T::EPSILON.to_f64();
        assert!(
            (y - o).abs() <= bound,
            "{line}: got {y}, error {} bounds",
            (y - o).abs() / bound
        );
        counts.0 += 1;
        if c[9] == "up" {
            if let Some((old_x, old_t)) = groups.insert(c[10], (x.to_f64(), y)) {
                assert!(x.to_f64() > old_x && y > old_t, "{line}");
                counts.2 += 1;
            }
        }
    }
    assert_eq!(counts, (150, 22, 40));
}

#[test]
fn oracle_f64() {
    // Given generated f64 rows, when replayed, then bounds, errors and monotonicity hold.
    replay::<f64>(include_str!("data/region5_inverse.tsv"));
}
#[test]
fn oracle_f32() {
    // Given rounded f32 rows, when replayed, then bounds, errors and monotonicity hold.
    replay::<f32>(include_str!("data/region5_inverse_f32.tsv"));
}

#[test]
fn endpoints_and_adjacent_roots() {
    // Given forward endpoints, when inverted, then both temperature limits are recovered.
    for p in [0.001_f64, 0.5, 5.0, 30.0, 50.0] {
        for t in [1073.15, 2273.15] {
            let st = region5(p, t).unwrap();
            for (name, x) in [("region5_ph", st.h), ("region5_ps", st.s)] {
                assert!((solve(name, p, x).unwrap().t - t).abs() <= f64::EPSILON * t);
                let outside = if t < 1500.0 {
                    f64::from_bits(x.to_bits() - 1)
                } else {
                    f64::from_bits(x.to_bits() + 1)
                };
                assert!(matches!(
                    solve(name, p, outside),
                    Err(Error::OutOfRange { .. })
                ));
            }
        }
        // Given interior properties, when solved, then the next temperature exceeds the target.
        for t in [1200.0, 1500.0, 2000.0] {
            let st = region5(p, t).unwrap();
            for (name, x) in [("region5_ph", st.h), ("region5_ps", st.s)] {
                let got = solve(name, p, x).unwrap();
                let next = region5(p, f64::from_bits(got.t.to_bits() + 1)).unwrap();
                let (low, high) = if name == "region5_ph" {
                    (got.h, next.h)
                } else {
                    (got.s, next.s)
                };
                assert!(low <= x && high > x);
            }
        }
    }
}
