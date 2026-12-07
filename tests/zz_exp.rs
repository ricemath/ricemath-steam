//! experiment
use ricemath_steam::*;
#[test]
fn exp() {
    let t = 623.114990234375_f64;
    let p = saturation_pressure(t).unwrap();
    println!("p {p:e}");
    for d in [-4i64, -2, -1, 0, 1, 2, 4] {
        let pp = f64::from_bits((p.to_bits() as i64 + d) as u64);
        let s = region1(pp, t).unwrap();
        println!(
            "{d} u {:.17e} h {:.17e} cv {:.17e} w {:.17e}",
            s.u, s.h, s.cv, s.w
        );
    }
}
