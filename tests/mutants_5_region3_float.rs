//! Boundary test for the liquid scan of region 3 (mutation row 5,
//! `docs/mutants/5-region3-float.md`).

use ricemath_steam::region3::{region3, saturated_liquid_region3};
use ricemath_steam::{Error, saturation_pressure};

/// At this `t` the pressure at the scan density 573 equals the saturation pressure bit for bit.
/// The scan wants a pressure below it, so it goes on to 571, and the bisection of 571 to 573
/// returns its lower end: a density under 573 with a pressure under the saturation pressure.
/// A scan that stops at the equal pressure returns a density of 573 or more.
#[test]
fn liquid_scan_passes_a_pressure_equal_to_saturation() -> Result<(), Error> {
    let t = f64::from_bits(0x4083_7c82_e787_cac6);
    let ps: f64 = saturation_pressure(t)?;
    assert_eq!(region3(573.0, t)?.p.to_bits(), ps.to_bits());
    let liquid = saturated_liquid_region3(t)?;
    assert!(
        liquid.rho > 571.0 && liquid.rho < 573.0,
        "rho = {}",
        liquid.rho
    );
    assert!(liquid.p < ps, "p = {}, ps = {ps}", liquid.p);
    Ok(())
}
