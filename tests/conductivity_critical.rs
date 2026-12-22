//! probe
use ricemath_steam::{thermal_conductivity, thermal_conductivity_rho_t};
#[test]
fn probe() {
    for (p, t) in [(20.0, 620.0), (50.0, 620.0), (0.3, 650.0), (50.0, 800.0)] {
        eprintln!("{p} {t} {:?}", thermal_conductivity(p, t));
    }
    for r in [222.0, 322.0] {
        eprintln!("{r} {:?}", thermal_conductivity_rho_t(r, 647.35));
    }
}
