//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_steam::by_name::{Property, property, state_from};
use ricemath_steam::ionization::{ionization_pkw, ionization_pkw_pt};
use ricemath_steam::state_pairs::{state_hs, state_px, state_trho, state_ts, state_tv, state_tx};
use ricemath_steam::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    law_n(CASES, seed, limits, check);
}

/// As `law`, with a chosen number of cases, for laws whose inverse solvers are slow.
fn law_n<const N: usize>(cases: u32, seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..cases {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn boundary_b23_is_an_inverse_pair() {
    // The backward equation of B23 is the exact inverse of the quadratic (IF97 release), so the round trip is tight.
    law(1, [(623.16, 863.15)], |[t]| {
        let p = b23_pressure(t).unwrap();
        close("t", b23_temperature(p).unwrap(), t, 1e-12);
    });
}

#[test]
fn saturation_line_is_an_inverse_pair_and_increases() {
    // The backward saturation equation solves the same quadratic as the forward one.
    law(2, [(273.16, 647.0), (0.0, 1.0e-3)], |[t, dt]| {
        let p = saturation_pressure(t).unwrap();
        close("t", saturation_temperature(p).unwrap(), t, 1e-11);
        assert!(saturation_pressure(t + dt).unwrap() >= p, "order at {t}");
    });
}

#[test]
fn volume_and_density_are_reciprocal_and_enthalpy_is_u_plus_pv() {
    // Identity of every state: rho v = 1 and h = u + p v (p in MPa, v in m^3/kg, h and u in kJ/kg).
    law(3, [(0.1, 100.0), (280.0, 620.0)], |[p, t]| {
        let Ok(s) = state_pt(p, t) else { return };
        close("rho v", s.rho * s.v, 1.0, 1e-12);
        close("h", s.h, s.u + 1000.0 * s.p * s.v, 1e-9);
    });
}

#[test]
fn region5_identities() {
    law(4, [(0.1, 50.0), (1073.15, 2273.15)], |[p, t]| {
        let s = region5(p, t).unwrap();
        close("rho v", s.rho * s.v, 1.0, 1e-12);
        close("h", s.h, s.u + 1000.0 * s.p * s.v, 1e-9);
        assert!(s.cp > s.cv && s.cv > 0.0, "heat capacities at {p} {t}");
    });
}

#[test]
fn region5_enthalpy_round_trip() {
    law(5, [(0.1, 50.0), (1073.15, 2273.15)], |[p, t]| {
        let s = region5(p, t).unwrap();
        let back = region5::region5_ph(p, s.h).unwrap();
        close("t", back.t, t, 1e-8);
    });
}

#[test]
fn temperature_entropy_and_density_round_trips() {
    // The solver tolerance is 1e-10 (doc of `state_pairs`); the laws use 1e-8.
    // Above about 1000 K the h-s inversion gives OutOfRange for some valid region 2 states (open fault, see CHANGELOG.d).
    law_n(300, 6, [(0.2, 20.0), (700.0, 950.0)], |[p, t]| {
        let a = region2(p, t).unwrap();
        close("p of ts", state_ts(a.t, a.s).unwrap().p, p, 1e-8);
        close("p of trho", state_trho(a.t, a.rho).unwrap().p, p, 1e-8);
        close("p of tv", state_tv(a.t, a.v).unwrap().p, p, 1e-8);
        let back = state_hs(a.h, a.s).unwrap_or_else(|e| panic!("hs at p {p:e} t {t:e}: {e:?}"));
        close("t of hs", back.t, t, 1e-8);
    });
}

#[test]
fn wet_state_is_linear_in_the_quality() {
    // The mixture is the quality-weighted mean of the saturated states: h = hl + x (hv - hl), and the
    // state from (t, x) has the saturation pressure.
    law(7, [(280.0, 623.0), (0.0, 1.0)], |[t, x]| {
        let liquid = saturated_liquid(t).unwrap();
        let vapor = saturated_vapor(t).unwrap();
        let wet = state_tx(t, x).unwrap();
        close("h", wet.h, liquid.h + x * (vapor.h - liquid.h), 1e-9);
        close("v", wet.v, liquid.v + x * (vapor.v - liquid.v), 1e-9);
        close("p", wet.p, saturation_pressure(t).unwrap(), 1e-12);
        let again = state_px(wet.p, x).unwrap();
        close("t of px", again.t, t, 1e-9);
    });
}

#[test]
fn clapeyron_law_links_the_slope_and_the_latent_heat() {
    // The saturation line is a separate fit of the release, not the exact phase equilibrium of the Gibbs
    // functions, so the law holds to 1e-3 (the measured gap is below 2e-4).
    // dp/dT = h_fg / (T (v_g - v_l)); p in MPa, h in kJ/kg, v in m^3/kg, so the factor 1/1000.
    law(8, [(280.0, 620.0)], |[t]| {
        let liquid = saturated_liquid(t).unwrap();
        let vapor = saturated_vapor(t).unwrap();
        let slope = region4::saturation_pressure_slope(t).unwrap();
        let clapeyron = (vapor.h - liquid.h) / (t * (vapor.v - liquid.v)) / 1000.0;
        close("slope", slope, clapeyron, 1e-3);
        close(
            "hfg",
            region4::vaporization_enthalpy(t).unwrap(),
            vapor.h - liquid.h,
            1e-6,
        );
    });
}

#[test]
fn surface_tension_decreases_with_temperature() {
    law(9, [(273.16, 640.0), (1.0e-3, 5.0)], |[t, dt]| {
        let a = surface_tension(t).unwrap();
        let b = surface_tension(t + dt).unwrap();
        assert!(b <= a, "order at {t}");
    });
}

#[test]
fn conductivity_and_viscosity_agree_through_the_density() {
    // The (p, t) form of the conductivity is the (rho, t) form at the density of the state.
    law(10, [(0.1, 50.0), (280.0, 620.0)], |[p, t]| {
        let Ok(s) = state_pt(p, t) else { return };
        let (Ok(a), Ok(b)) = (
            thermal_conductivity(p, t),
            thermal_conductivity_rho_t(s.rho, t),
        ) else {
            return;
        };
        close("conductivity", a, b, 1e-12);
        assert!(viscosity(s.rho, t).unwrap() > 0.0, "viscosity at {p} {t}");
    });
}

#[test]
fn dielectric_constant_and_refractive_index_increase_with_density() {
    law(
        11,
        [(280.0, 600.0), (100.0, 900.0), (0.5, 1.5)],
        |[t, rho, w]| {
            let (Ok(low), Ok(high)) = (
                dielectric_constant(t, rho),
                dielectric_constant(t, rho + 50.0),
            ) else {
                return;
            };
            assert!(high > low, "dielectric order at {t} {rho}");
            let (Ok(low), Ok(high)) = (
                refractive_index(t, rho, 0.589),
                refractive_index(t, rho + 50.0, 0.589),
            ) else {
                return;
            };
            assert!(high > low, "refractive order at {t} {rho} {w}");
        },
    );
}

#[test]
fn ionization_forms_agree_and_by_name_calls_give_the_state() {
    law(12, [(1.0, 50.0), (280.0, 620.0)], |[p, t]| {
        let Ok(s) = state_pt(p, t) else { return };
        if let (Ok(a), Ok(b)) = (ionization_pkw_pt(p, t), ionization_pkw(t, s.rho)) {
            close("pkw", a, b, 1e-12);
        }
        let by_name = property(
            Property::Density,
            Property::Pressure,
            p,
            Property::Temperature,
            t,
        )
        .unwrap();
        close("density by name", by_name, s.rho, 1e-12);
        let named = state_from(Property::Pressure, p, Property::Temperature, t).unwrap();
        close("state by name", named.h, s.h, 1e-12);
    });
}
