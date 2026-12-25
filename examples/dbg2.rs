//! debug
fn main() {
    let st = ricemath_steam::region1(2.0_f64, 275.0).unwrap();
    println!(
        "{:?}",
        ricemath_steam::state_pairs::pressures_ts(275.0_f64, st.s)
    );
}
