//! States from other pairs: a turbine exit state from the enthalpy and entropy.
use ricemath_steam::Error;
use ricemath_steam::state_pairs::{state_hs, state_px};

fn main() -> Result<(), Error> {
    let wet = state_px(0.1_f64, 0.9)?;
    let back = state_hs(wet.h, wet.s)?;
    assert!((back.p - 0.1).abs() < 1e-8);
    Ok(())
}
