//! scratch
use ricemath_steam::*;
use ricemath_steam::state_pairs::*;
#[test]
fn dbg() {
    for t in [700.0, 800.0, 900.0, 950.0, 1000.0] {
        let bad: Vec<f64> = (0..200).map(|i| 0.2 + i as f64 * 0.1).filter(|&p| { let a = region2(p, t).unwrap(); state_hs(a.h, a.s).is_err() }).collect();
        eprintln!("T {t}: first bad {:?} count {}", bad.first(), bad.len());
    }
}
