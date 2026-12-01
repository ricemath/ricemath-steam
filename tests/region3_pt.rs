//! Supercritical pressure/temperature inversion: oracle, release and property routes.
use ricemath_steam::{Error, Float, region3, region3::region3_pt};

fn replay<T: Float>(text: &str) {
    let mut groups = std::collections::BTreeMap::new();
    let mut counts = (0, 0, 0);
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let c: [&str; 11] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let p = T::from_f64(c[1].parse().unwrap());
        let t = T::from_f64(c[2].parse().unwrap());
        let result = region3_pt(p, t);
        if c[3] != "-" {
            let code = match result.unwrap_err() {
                Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                Error::OutOfRange { name, .. } => format!("OutOfRange:{name}"),
                e => format!("{e:?}"),
            };
            assert_eq!(code, c[3], "{line}");
            counts.1 += 1;
            continue;
        }
        let st = result.unwrap();
        let field = c[0].strip_prefix("region3_pt.").unwrap();
        let y = match field {
            "rho" => st.rho,
            "v" => st.v,
            "h" => st.h,
            "s" => st.s,
            "cp" => st.cp,
            _ => panic!("unknown field"),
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
            if let Some((old_p, old_rho)) = groups.insert(c[10], (p.to_f64(), y)) {
                assert!(p.to_f64() > old_p && y > old_rho, "{line}");
                counts.2 += 1;
            }
        }
    }
    assert!(counts.0 >= 175 && counts.1 >= 15 && counts.2 >= 28);
}

#[test]
fn oracle_f64() {
    // Given generated f64 inputs, when inverted, then oracle bounds, errors and mono hold.
    replay::<f64>(include_str!("data/region3_pt.tsv"));
}
#[test]
fn oracle_f32() {
    // Given rounded f32 inputs, when inverted, then oracle bounds, errors and mono hold.
    replay::<f32>(include_str!("data/region3_pt_f32.tsv"));
}

fn round_trips<T: Float>() {
    let mut count = 0;
    for line in include_str!("fixtures/values.tsv").lines() {
        let Ok(c): Result<[&str; 11], _> = line.split('\t').collect::<Vec<_>>().try_into() else {
            continue;
        };
        if c[0] != "region3.p" || c[7] == "-" {
            continue;
        }
        let rho: f64 = c[1].parse().unwrap();
        let t: f64 = c[2].parse().unwrap();
        if t < 647.096 {
            continue;
        }
        let st = region3(T::from_f64(rho), T::from_f64(t)).unwrap();
        let got = region3_pt(st.p, st.t).unwrap();
        assert!((got.rho.to_f64() - rho).abs() <= (256.0 * T::EPSILON.to_f64() * rho).max(1e-8));
        count += 1;
    }
    assert_eq!(count, 3);
}
#[test]
fn release_round_trips() {
    // Given release verification states above critical T, when inverted, then rho is recovered.
    round_trips::<f64>();
    round_trips::<f32>();
}

#[test]
fn boundaries_and_pressure_field() {
    // Given boundary inputs, when inverted, then rounded bounds and equation pressure hold.
    for t in [647.096_f64, 650.0, 700.0, 800.0] {
        let p = ricemath_steam::b23::b23_pressure(t).unwrap();
        for p in [p, 100.0] {
            let st = region3_pt(p, t).unwrap();
            assert!((st.p - p).abs() < 1e-9);
            assert_eq!(st.p, region3(st.rho, t).unwrap().p);
        }
    }
    assert!(region3_pt(100.0_f32, 647.096_f32).is_ok());
    assert!(matches!(
        region3_pt(101.0_f64, f64::NAN),
        Err(Error::OutOfRange { name: "p", .. })
    ));
}
