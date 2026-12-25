//! States from other pairs: turbine exit from the enthalpy and entropy.
use ricemath_steam::state_pairs::{state_hs, state_px};

fn main() {
    let wet = state_px(0.1_f64, 0.9).expect("state");
    let back = state_hs(wet.h, wet.s).expect("state");
    println!(
        "p = {} MPa, t = {} K, x from (h, s) ok: {}",
        back.p,
        back.t,
        (back.p - 0.1).abs() < 1e-8
    );
}
