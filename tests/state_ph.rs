//! Pressure/property inverse states: oracle replay and round trips.
use ricemath_steam::{Error, Float, State, region1, region2, select::{state_ph, state_ps}};

fn solve<T: Float>(name: &str, p: T, x: T) -> Result<State<T>, Error> {
    if name == "state_ph" { state_ph(p, x) } else { state_ps(p, x) }
}

#[test]
fn release_round_trips() {
    // Given release verification states, when inverted, then temperature is recovered.
    for line in include_str!("fixtures/values.tsv").lines() {
        let c: Vec<_> = line.split('\t').collect();
        if c.len() != 11 || c[7] == "-" { continue; }
        let region = match c[0] { "region1.h" => region1, "region2.h" => region2, _ => continue };
        let p = c[1].parse::<f64>().unwrap();
        let t = c[2].parse::<f64>().unwrap();
        let st = region(p, t).unwrap();
        for name in ["state_ph", "state_ps"] {
            let x = if name == "state_ph" { st.h } else { st.s };
            assert!((solve(name, p, x).unwrap().t - t).abs() < 1e-9);
        }
    }
}
