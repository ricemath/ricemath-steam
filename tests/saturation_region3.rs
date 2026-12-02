//! Saturated states above 623.15 K from region 3 density roots: oracle, release and property routes.
use ricemath_steam::{
    Error, Float, region3::saturated_liquid_region3, region3::saturated_vapor_region3,
    saturated_liquid, saturated_vapor,
};

fn replay<T: Float>(text: &str) {
    let mut counts = (0, 0);
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let c: [&str; 6] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let t = T::from_f64(c[1].parse().unwrap());
        let (name, field) = c[0].split_once('.').unwrap_or((c[0], ""));
        let result = match name {
            "saturated_liquid_region3" => saturated_liquid_region3(t),
            "saturated_vapor_region3" => saturated_vapor_region3(t),
            _ => panic!("unknown function"),
        };
        if c[2] != "-" {
            let code = match result.unwrap_err() {
                Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                Error::OutOfRange { name, .. } => format!("OutOfRange:{name}"),
                e => format!("{e:?}"),
            };
            assert_eq!(code, c[2], "{line}");
            counts.1 += 1;
            continue;
        }
        let st = result.unwrap();
        let y = match field {
            "rho" => st.rho,
            "v" => st.v,
            "h" => st.h,
            "s" => st.s,
            _ => panic!("unknown field"),
        }
        .to_f64();
        let o: f64 = c[3].parse().unwrap();
        let bound =
            c[4].parse::<f64>().unwrap() * c[5].parse::<f64>().unwrap() * T::EPSILON.to_f64();
        assert!(
            (y - o).abs() <= bound,
            "{line}: got {y}, error {} bounds",
            (y - o).abs() / bound
        );
        counts.0 += 1;
    }
    assert_eq!(counts, (80, 8));
}

#[test]
fn oracle_f64() {
    // Given generated f64 inputs, when solved, then oracle bounds and errors hold.
    replay::<f64>(include_str!("data/saturation_region3.tsv"));
}
#[test]
fn oracle_f32() {
    // Given rounded f32 inputs, when solved, then oracle bounds and errors hold.
    replay::<f32>(include_str!("data/saturation_region3_f32.tsv"));
}

#[test]
fn route_t_agrees_with_region_1_and_2_at_623_15() {
    // Given 623.15 K, when region 3 and the older functions solve, then rho, h, s agree within
    // 2e-4 relative (measured worst: 1.02e-4 in rho of the vapor, IF97 region consistency).
    let t = 623.15_f64;
    for (a, b) in [
        (
            saturated_liquid_region3(t).unwrap(),
            saturated_liquid(t).unwrap(),
        ),
        (
            saturated_vapor_region3(t).unwrap(),
            saturated_vapor(t).unwrap(),
        ),
    ] {
        assert!(
            (a.rho - b.rho).abs() <= 2e-4 * b.rho,
            "rho {} {}",
            a.rho,
            b.rho
        );
        assert!((a.h - b.h).abs() <= 2e-4 * b.h, "h {} {}", a.h, b.h);
        assert!((a.s - b.s).abs() <= 2e-4 * b.s, "s {} {}", a.s, b.s);
    }
}

#[test]
fn route_p_orders_and_monotony() {
    // Given a rising grid, when solved, then rho_l > 322 > rho_v and the trends hold.
    let mut old: Option<(f64, f64, f64)> = None;
    for i in 0..=47 {
        let t = 623.15 + f64::from(i) * 0.5;
        let l = saturated_liquid_region3(t).unwrap();
        let v = saturated_vapor_region3(t).unwrap();
        assert!(l.rho > 322.0 && 322.0 > v.rho, "{t}");
        let dh = v.h - l.h;
        if let Some((rl, rv, d)) = old {
            assert!(l.rho < rl && v.rho > rv && dh < d, "{t}");
        }
        old = Some((l.rho, v.rho, dh));
    }
}
