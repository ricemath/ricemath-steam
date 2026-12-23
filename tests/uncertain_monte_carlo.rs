//! A fixed-seed Monte Carlo run through the plain functions against the `std_dev` of the `_u`
//! forms, for five functions; the state function uses correlated inputs.

use ricemath_steam::select::{
    quality_ph, quality_ph_propagate, state_pt, state_pt_propagate, wet_properties_px,
    wet_properties_px_propagate,
};
use ricemath_steam::surface::{surface_tension, surface_tension_propagate};
use ricemath_steam::viscosity::{viscosity, viscosity_propagate};

const SAMPLES: u32 = 20_000;

/// A fixed-seed generator of standard normal numbers (xorshift64 and Box-Muller).
struct Normal(u64);

impl Normal {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }

    fn next(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

/// The sample standard deviation of `f` over inputs `x` with deviations `u` and correlation `r`.
fn monte_carlo(x: [f64; 2], u: [f64; 2], r: f64, f: impl Fn(f64, f64) -> f64) -> f64 {
    let mut rng = Normal(0x9E37_79B9_7F4A_7C15);
    let (mut sum, mut square) = (0.0, 0.0);
    for _ in 0..SAMPLES {
        let (z1, z2) = (rng.next(), rng.next());
        let w = z1 * r + z2 * (1.0 - r * r).sqrt();
        let y = f(x[0] + u[0] * z1, x[1] + u[1] * w);
        sum += y;
        square += y * y;
    }
    let n = f64::from(SAMPLES);
    let mean = sum / n;
    ((square / n - mean * mean) * n / (n - 1.0)).sqrt()
}

fn agree(u: f64, mc: f64) {
    assert!(
        u >= 0.99 * mc && u <= 1.05 * mc,
        "std_dev {u}, Monte Carlo {mc}"
    );
}

#[test]
fn state_pt_with_correlated_inputs() {
    let (x, s, r) = ([10.0, 500.0], [0.05, 0.5], 0.8);
    let out = state_pt_propagate(&x, &s, Some(&[[1.0, r], [r, 1.0]])).unwrap();
    for (k, pick) in [(5, 'h'), (7, 'c')] {
        let mc = monte_carlo(x, s, r, |p, t| {
            let st = state_pt(p, t).unwrap();
            if pick == 'h' { st.h } else { st.cp }
        });
        agree(out[k].as_ref().unwrap().output.std_dev, mc);
    }
}

#[test]
fn quality_ph_with_independent_inputs() {
    let (x, s) = ([1.0, 1500.0], [0.01, 10.0]);
    let out = quality_ph_propagate(&x, &s, None).unwrap();
    agree(
        out.output.std_dev,
        monte_carlo(x, s, 0.0, |p, h| quality_ph(p, h).unwrap()),
    );
}

#[test]
fn wet_properties_with_correlated_inputs() {
    let (x, s, r) = ([5.0, 0.4], [0.05, 0.02], -0.5);
    let out = wet_properties_px_propagate(&x, &s, Some(&[[1.0, r], [r, 1.0]])).unwrap();
    let mc = monte_carlo(x, s, r, |p, q| wet_properties_px(p, q).unwrap()[2]);
    agree(out[2].as_ref().unwrap().output.std_dev, mc);
}

#[test]
fn viscosity_with_independent_inputs() {
    let (x, s) = ([998.0, 300.0], [2.0, 1.0]);
    let out = viscosity_propagate(&x, &s, None).unwrap();
    agree(
        out.output.std_dev,
        monte_carlo(x, s, 0.0, |rho, t| viscosity(rho, t).unwrap()),
    );
}

#[test]
fn surface_tension_with_one_input() {
    let out = surface_tension_propagate(&[400.0], &[2.0], None).unwrap();
    let mc = monte_carlo([400.0, 0.0], [2.0, 0.0], 0.0, |t, _| {
        surface_tension(t).unwrap()
    });
    agree(out.output.std_dev, mc);
}
