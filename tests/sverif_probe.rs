//! probe
use ricemath_steam::{saturation_pressure, saturation_temperature, state_pt};
#[test]
fn probe() {
    println!("ps273={:?} ts(0.000611213)={:?}", saturation_pressure(273.15_f64), saturation_temperature(0.000611213_f64));
    println!("ps273 f32={:?} ", saturation_pressure(273.15_f32));
    println!("{:?}", state_pt(60.0_f64, 700.0));
    println!("{:?}", saturation_temperature(saturation_pressure(273.16_f64).unwrap()));
}
