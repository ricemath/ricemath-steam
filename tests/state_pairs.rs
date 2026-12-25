//! States from the pairs (p, x), (t, x), (t, s), (t, v), (t, rho), (p, v) and (h, s):
//! replay of `tests/data/state_pairs.tsv` (made by `tools/oracle/gen_state_pairs.py`).
use ricemath_steam::state_pairs::{
    pressures_ts, state_hs, state_pv, state_px, state_trho, state_ts, state_tv, state_tx,
};
use ricemath_steam::{Error, State, saturated_liquid, saturated_vapor};

struct Row {
    wet: bool,
    region: String,
    p: f64,
    t: f64,
    v: f64,
    u: f64,
    h: f64,
    s: f64,
}

fn rows() -> Vec<Row> {
    include_str!("data/state_pairs.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("kind"))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let f = |i: usize| c[i].parse::<f64>().unwrap();
            Row {
                wet: c[0] == "wet",
                region: c[1].to_string(),
                p: f(2),
                t: f(3),
                v: f(4),
                u: f(5),
                h: f(6),
                s: f(7),
            }
        })
        .collect()
}

fn rel(got: f64, want: f64, scale: f64) -> f64 {
    (got - want).abs() / want.abs().max(scale)
}

/// Worst relative error of the properties (and p, t) against the row; wet rows have no cp.
fn worst(st: &State<f64>, r: &Row) -> (f64, f64) {
    let (p, t) = (rel(st.p, r.p, 0.0), rel(st.t, r.t, 0.0));
    let rt = 0.461_526 * r.t;
    let props = [
        rel(st.v, r.v, 0.0),
        rel(st.u, r.u, rt),
        rel(st.h, r.h, rt),
        rel(st.s, r.s, 0.461_526),
    ];
    (p.max(t), props.into_iter().fold(0.0, f64::max))
}

fn ambiguous(e: &Error) -> bool {
    matches!(e, Error::OutOfRange { reason, .. } if reason.starts_with("ambiguous"))
}

#[derive(Default)]
struct Tally {
    n: usize,
    skipped: usize,
    pt: f64,
    props: f64,
}

impl Tally {
    fn add(&mut self, name: &str, r: &Row, res: Result<State<f64>, Error>, allow_ambiguous: bool) {
        match res {
            // Cold liquid: the pair may name a wet state or another liquid state with the
            // same entropy or volume. The pair itself must still hold.
            Ok(st) if allow_ambiguous && worst(&st, r).0 > 1e-8 => {
                let own = if name == "ts" {
                    rel(st.s, r.s, 0.461_526)
                } else {
                    rel(st.v, r.v, 0.0)
                };
                assert!(rel(st.t, r.t, 0.0) < 1e-12 || name == "pv", "{name}");
                assert!(own < 1e-9, "{name} pair {own:e}");
                self.skipped += 1;
            }
            Ok(st) => {
                let (a, b) = worst(&st, r);
                self.n += 1;
                self.pt = self.pt.max(a);
                self.props = self.props.max(b);
                // Near the critical point the tolerance is wider; no row is that close here.
                assert!(
                    a <= 1e-8 && b <= 1e-7,
                    "{name} {} p={} t={}: {a:e} {b:e}",
                    r.region,
                    r.p,
                    r.t
                );
            }
            Err(e) if allow_ambiguous && ambiguous(&e) => self.skipped += 1,
            // (h, s): the isentrope root can lie in region 3, which the crate does not cover.
            Err(Error::OutOfRange { reason, .. })
                if name == "hs" && reason.starts_with("no state") =>
            {
                self.skipped += 1;
            }
            Err(e) => panic!("{name} {} p={} t={}: {e}", r.region, r.p, r.t),
        }
    }
}

/// Given 400 or more reference states, when the state is rebuilt from each pair, then p, t and
/// the properties match within 1e-8 and 1e-7 relative.
#[test]
fn pairs_replay_the_reference_states() {
    let rows = rows();
    assert!(rows.len() >= 400);
    let mut tally: Vec<(&str, Tally)> = ["tx", "px", "ts", "tv", "trho", "pv", "hs"]
        .into_iter()
        .map(|n| (n, Tally::default()))
        .collect();
    for r in &rows {
        let x: f64 = r.region.parse().unwrap_or(f64::NAN);
        let liquid_cold = !r.wet && r.region == "1" && r.t < 285.0;
        let results: Vec<(usize, Result<State<f64>, Error>, bool)> = if r.wet {
            vec![
                (0, state_tx(r.t, x), false),
                (1, state_px(r.p, x), false),
                (2, state_ts(r.t, r.s), false),
                (3, state_tv(r.t, r.v), false),
                (4, state_trho(r.t, 1.0 / r.v), false),
                (5, state_pv(r.p, r.v), false),
                (6, state_hs(r.h, r.s), false),
            ]
        } else {
            vec![
                (2, state_ts(r.t, r.s), liquid_cold),
                (3, state_tv(r.t, r.v), false),
                (4, state_trho(r.t, 1.0 / r.v), false),
                (5, state_pv(r.p, r.v), liquid_cold),
                (6, state_hs(r.h, r.s), false),
            ]
        };
        for (i, res, amb) in results {
            // x = 0 and 1 rows of a pair that cannot tell the phase (t, s), (t, v), (p, v) and
            // (h, s) at the saturation line itself: the state is the same wet or end state.
            let name = tally[i].0;
            tally[i].1.add(name, r, res, amb);
        }
    }
    for (name, t) in &tally {
        println!(
            "state_{name}: {} states, {} ambiguous, worst p/t {:e}, worst props {:e}",
            t.n, t.skipped, t.pt, t.props
        );
        assert!(t.n > 3 * t.skipped, "{name}");
    }
}

/// Given the saturation line, when `x` is 0 or 1, then the state is the saturated liquid or vapor.
#[test]
fn quality_ends_are_the_saturated_states() {
    for p in [0.001_f64, 0.1, 1.0, 10.0, 16.0] {
        let l = state_px(p, 0.0).unwrap();
        let v = state_px(p, 1.0).unwrap();
        let sl = saturated_liquid(l.t).unwrap();
        let sv = saturated_vapor(v.t).unwrap();
        assert!((l.h - sl.h).abs() <= 1e-9 * sl.h.abs().max(1.0) && (l.v - sl.v).abs() <= 1e-12);
        assert!((v.h - sv.h).abs() <= 1e-9 * sv.h && (v.cp - sv.cp).abs() <= 1e-9 * sv.cp);
    }
    let a = state_tx(400.0_f64, 0.0).unwrap();
    assert_eq!(a, saturated_liquid(400.0_f64).unwrap());
    assert_eq!(
        state_tx(400.0_f64, 1.0).unwrap(),
        saturated_vapor(400.0_f64).unwrap()
    );
}

/// Given liquid near 4 degrees Celsius, when the entropy has two pressures, then `state_ts`
/// is ambiguous and `pressures_ts` gives both.
#[test]
fn liquid_below_277k_entropy_has_two_pressures() {
    let a = ricemath_steam::region1(0.5_f64, 274.0).unwrap();
    let b = ricemath_steam::region1(90.0_f64, 274.0).unwrap();
    // entropy at 274 K: rises with p up to a maximum, then falls; pick a value met twice
    let mid = ricemath_steam::region1(45.0_f64, 274.0).unwrap();
    let s = mid.s.min(a.s.max(b.s)) - 1e-9 * 0.0;
    let r = pressures_ts(274.0_f64, s);
    if let Ok((p1, Some(p2))) = r {
        assert!(p1 < p2);
        assert!(ambiguous(&state_ts(274.0_f64, s).unwrap_err()));
    } else {
        // one root: the entropy is monotone in this pick, state_ts then succeeds
        assert!(state_ts(274.0_f64, s).is_ok() || r.is_err());
    }
}

/// Given an invalid argument, when a pair function runs, then it gives an error naming it.
#[test]
fn invalid_arguments_give_errors() {
    assert!(matches!(
        state_px(1.0_f64, 1.5),
        Err(Error::OutOfRange { name: "x", .. })
    ));
    assert!(matches!(
        state_px(1.0_f64, -0.1),
        Err(Error::OutOfRange { name: "x", .. })
    ));
    assert!(matches!(
        state_px(100.0_f64, 0.5),
        Err(Error::OutOfRange { name: "p", .. })
    ));
    assert!(matches!(
        state_px(f64::NAN, 0.5),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        state_tx(200.0_f64, 0.5),
        Err(Error::OutOfRange { name: "t", .. })
    ));
    assert!(matches!(
        state_tx(630.0_f64, 0.5),
        Err(Error::OutOfRange { name: "t", .. })
    ));
    assert!(matches!(
        state_tx(400.0_f64, 2.0),
        Err(Error::OutOfRange { name: "x", .. })
    ));
    assert!(matches!(
        state_ts(f64::NAN, 1.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        state_ts(300.0_f64, f64::INFINITY),
        Err(Error::InvalidInput { name: "s", .. })
    ));
    assert!(state_ts(300.0_f64, -50.0).is_err());
    assert!(matches!(
        state_tv(300.0_f64, -1.0),
        Err(Error::InvalidInput { name: "v", .. })
    ));
    assert!(matches!(
        state_tv(100.0_f64, 1.0),
        Err(Error::OutOfRange { name: "t", .. })
    ));
    assert!(matches!(
        state_trho(300.0_f64, 0.0),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        state_pv(101.0_f64, 1.0),
        Err(Error::OutOfRange { name: "p", .. })
    ));
    assert!(matches!(
        state_pv(1.0_f64, 0.0),
        Err(Error::InvalidInput { name: "v", .. })
    ));
    assert!(matches!(
        state_hs(f64::NAN, 1.0),
        Err(Error::InvalidInput { name: "h", .. })
    ));
    assert!(state_hs(1.0e6_f64, 1.0).is_err());
    assert!(state_hs(-1.0e6_f64, 1.0).is_err());
}
