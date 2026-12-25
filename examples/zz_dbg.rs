//! debug
fn main() {
    let a = ricemath_steam::region1(0.5_f64, 277.0).unwrap();
    println!("{:?}", ricemath_steam::state_pairs::state_pv(0.5_f64, a.v));
    for t in [276.65, 277.0, 277.15, 277.65] {
        let st = ricemath_steam::region1(0.5, t).unwrap();
        println!("{t} {:e}", st.v / a.v - 1.0);
    }
}
