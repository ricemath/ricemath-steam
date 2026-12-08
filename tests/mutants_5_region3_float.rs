//! Search for an exact zero (temporary).

use ricemath_steam::{region3::region3, saturation_pressure};

#[test]
fn search_equal_pressure() {
    let mut found = 0;
    let mut rho = 763.0_f64;
    while rho > 323.0 && found < 12 {
        let f = |t: f64| region3(rho, t).unwrap().p - saturation_pressure(t).unwrap();
        let (mut a, mut b) = (623.15_f64, 647.0_f64);
        if (f(a) < 0.0) != (f(b) < 0.0) {
            let s = f(a) < 0.0;
            for _ in 0..80 {
                let m = a + (b - a) * 0.5;
                if (f(m) < 0.0) == s {
                    a = m;
                } else {
                    b = m;
                }
            }
            let mut t = a;
            for _ in 0..500 {
                t = t.next_down();
            }
            for _ in 0..1000 {
                if f(t) == 0.0 {
                    let got = ricemath_steam::region3::saturated_liquid_region3(t).unwrap();
                    println!("rho {rho} t {:#x} got {:?} {:#x}", t.to_bits(), got.rho, got.rho.to_bits());
                    found += 1;
                    break;
                }
                t = t.next_up();
            }
        }
        rho -= 2.0;
    }
}
