//! debug
fn main() {
    let s = -1.2102731957171063e-4_f64;
    println!(
        "{:?}",
        ricemath_steam::state_pairs::pressures_ts(273.15_f64, s)
    );
    for p in [0.0007, 0.001, 0.01, 0.1, 0.5, 1.0, 5.0] {
        let st = ricemath_steam::region1(p, 273.15_f64).unwrap();
        println!("{p} {:e}", st.s);
    }
}
