//! Fixed-seed laws for background conductivity, liquid water and metastable vapor, plus region 3 coverage.
#![cfg(test)]

use ricemath_steam::{
    region1, region2_metastable, saturation_temperature, thermal_conductivity_background,
};

const MODULES: [&str; 4] = ["conductivity", "region1", "region2_metastable", "region3"];
const CASES: u32 = 2000;

// law elsewhere: region3 | tests/sverif.rs::inverse_functions_round_trip_at_100_points

/// The xorshift64 generator; each law starts from its own nonzero fixed seed.
struct Random(u64);

impl Random {
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

fn identities(s: ricemath_steam::State<f64>) {
    let pv = 1000.0 * s.p * s.v;
    let scale = s.h.abs().max(s.u.abs()).max(pv.abs());
    assert!(
        (s.h - (s.u + pv)).abs() <= 16.0 * f64::EPSILON * scale,
        "h = u + pv at p={}, t={}, rho={}: h={}, u={}, pv={pv}",
        s.p,
        s.t,
        s.rho,
        s.h,
        s.u
    );
    assert!(
        (s.rho * s.v - 1.0).abs() <= 16.0 * f64::EPSILON,
        "rho v = 1 at p={}, t={}, rho={}, v={}",
        s.p,
        s.t,
        s.rho,
        s.v
    );
}

// Tolerance source: spec/conductivity.yaml route P specifies rising dilute-gas conductivity.
// This is an order comparison, with no numerical tolerance.
#[test]
fn conductivity_dilute_gas_rises_with_temperature() {
    let mut random = Random(0xC011_D017_0000_0001);
    for _ in 0..CASES {
        let a = random.number(273.15, 1173.15);
        let b = random.number(273.15, 1173.15);
        let low = a.min(b);
        let high = a.max(b);
        let first = thermal_conductivity_background(0.0, low)
            .unwrap_or_else(|e| panic!("rho=0, t={low}: {e:?}"));
        let second = thermal_conductivity_background(0.0, high)
            .unwrap_or_else(|e| panic!("rho=0, t={high}: {e:?}"));
        assert!(
            second >= first,
            "rho=0, t={low} -> {high}: lambda={first} -> {second}"
        );
    }
}

// Tolerance source: spec/region1.yaml route P gives the exact energy and reciprocal identities;
// PLAN.md's fixture bound has a minimum of 16 epsilon. Use that rounding allowance on the
// largest energy term, so cancellation at the reference state does not use a relative h bound.
#[test]
fn region1_energy_and_reciprocal_density_identities() {
    let mut random = Random(0xAE61_0001_0000_0001);
    for _ in 0..CASES {
        let p = random.number(20.0, 100.0);
        let t = random.number(273.15, 623.15);
        // This pressure interval stays on the liquid side over the whole temperature range.
        let s = region1(p, t).unwrap_or_else(|e| panic!("p={p}, t={t}: {e:?}"));
        identities(s);
    }
    // The region1 function doc requires p >= saturation_pressure(t) for liquid states.
    // Exercise temperature endpoints and the pressure ceiling on that side of the line.
    for (p, t) in [
        (0.000_611_657, 273.15),
        (20.0, 623.15),
        (100.0, 273.15),
        (100.0, 623.15),
    ] {
        identities(region1(p, t).unwrap_or_else(|e| panic!("p={p}, t={t}: {e:?}")));
    }
}

// Tolerance source: spec/region1.yaml route P specifies rising h at fixed p.
// The order comparison needs no numerical tolerance.
#[test]
fn region1_enthalpy_rises_with_temperature() {
    let mut random = Random(0xAE61_0001_0000_0002);
    for _ in 0..CASES {
        let p = random.number(20.0, 100.0);
        let a = random.number(273.15, 623.15);
        let b = random.number(273.15, 623.15);
        let low = a.min(b);
        let high = a.max(b);
        let first = region1(p, low)
            .unwrap_or_else(|e| panic!("p={p}, t={low}: {e:?}"))
            .h;
        let second = region1(p, high)
            .unwrap_or_else(|e| panic!("p={p}, t={high}: {e:?}"))
            .h;
        assert!(
            second >= first,
            "p={p}, t={low} -> {high}: h={first} -> {second}"
        );
    }
}

// Tolerance source: spec/region2_metastable.yaml route P gives the exact energy identity;
// PLAN.md's minimum 16-epsilon bound allows rounding of the energy and reciprocal identities.
#[test]
fn region2_metastable_energy_and_reciprocal_density_identities() {
    let mut random = Random(0xAE62_0002_0000_0001);
    for _ in 0..CASES {
        let p = random.number(0.000_611_657, 10.0);
        let ts = saturation_temperature(p).unwrap_or_else(|e| panic!("p={p}: {e:?}"));
        // Sample the saturation boundary and its adjacent metastable interior (up to 1 K below).
        let t = ts - random.number(0.0, 1.0);
        let s = region2_metastable(p, t).unwrap_or_else(|e| panic!("p={p}, t={t}: {e:?}"));
        identities(s);
    }
    // Both inclusive pressure bounds and the saturation-temperature boundary.
    for p in [0.000_611_657, 10.0] {
        let t = saturation_temperature(p).unwrap_or_else(|e| panic!("p={p}: {e:?}"));
        identities(region2_metastable(p, t).unwrap_or_else(|e| panic!("p={p}, t={t}: {e:?}")));
    }
}

// Tolerance source: spec/region2_metastable.yaml route P specifies rising enthalpy.
// Compare interior vapor to its saturation boundary at the same p, with no tolerance.
#[test]
fn region2_metastable_enthalpy_rises_to_saturation() {
    let mut random = Random(0xAE62_0002_0000_0002);
    for _ in 0..CASES {
        let p = random.number(0.000_611_657, 10.0);
        let ts = saturation_temperature(p).unwrap_or_else(|e| panic!("p={p}: {e:?}"));
        let t = ts - random.number(0.0, 1.0);
        let first = region2_metastable(p, t).unwrap_or_else(|e| panic!("p={p}, t={t}: {e:?}"));
        let second = region2_metastable(p, ts).unwrap_or_else(|e| panic!("p={p}, t={ts}: {e:?}"));
        assert!(
            second.h >= first.h,
            "p={p}, t={t} -> {ts}: h={} -> {}",
            first.h,
            second.h
        );
    }
}

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_1.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}
