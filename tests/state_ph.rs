//! Pressure/property inverse states: oracle replay and round trips.
use ricemath_steam::{
    Error, Float, State, region1, region2,
    select::{state_ph, state_ps},
};

fn solve<T: Float>(name: &str, p: T, x: T) -> Result<State<T>, Error> {
    if name == "state_ph" {
        state_ph(p, x)
    } else {
        state_ps(p, x)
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
        let region = match c[0] {
            "region1.h" => region1,
            "region2.h" => region2,
            _ => continue,
        };
        let p = c[1].parse::<f64>().unwrap();
        let t = c[2].parse::<f64>().unwrap();
        let st = region(T::from_f64(p), T::from_f64(t)).unwrap();
        for name in ["state_ph", "state_ps"] {
            let x = if name == "state_ph" { st.h } else { st.s };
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
    assert_eq!(counts, (576, 66, 160));
}

#[test]
fn oracle_f64() {
    // Given generated f64 rows, when replayed, then bounds, errors and monotonicity hold.
    replay::<f64>(include_str!("data/state_ph.tsv"));
}
#[test]
fn oracle_f32() {
    // Given rounded f32 rows, when replayed, then bounds, errors and monotonicity hold.
    replay::<f32>(include_str!("data/state_ph_f32.tsv"));
}

#[test]
fn boundaries_and_finite_negative_inputs() {
    // Given forward endpoints, when inverted, then endpoints remain in range.
    for p in [0.001, 1.0, 20.0, 100.0] {
        let high = ricemath_steam::b23::b23_temperature(p)
            .unwrap_or_else(|_| ricemath_steam::saturation_temperature(p).unwrap());
        for (one, t) in [(true, 273.15), (false, 1073.15), (false, high)] {
            let region = if one { region1::<f64> } else { region2::<f64> };
            let st = region(p, t).unwrap();
            for (name, x) in [("state_ph", st.h), ("state_ps", st.s)] {
                assert!((solve(name, p, x).unwrap().t - t).abs() < 1e-9);
            }
        }
    }
    for name in ["state_ph", "state_ps"] {
        assert!(matches!(
            solve(name, 1.0, -1e6),
            Err(Error::OutOfRange { .. })
        ));
        let st = region2(1e-8_f64, 500.0).unwrap();
        let x = if name == "state_ph" { st.h } else { st.s };
        assert!((solve(name, st.p, x).unwrap().t - st.t).abs() < 1e-9);
    }
}
