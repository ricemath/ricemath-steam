//! Shared fixed-seed Monte Carlo comparison for the remaining uncertainty forms.
use ricemath_steam::uncertain::Measured;

struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}

pub(crate) fn check<const N: usize, const M: usize>(
    name: &str,
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M],
    got: [(f64, f64); M],
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j];
            sum[j] += d;
            square[j] += d * d;
        }
    }
    for j in 0..M {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].0.to_bits(), centre[j].to_bits(), "{name}: value {j}");
        assert!(
            (got[j].1 - spread).abs() <= 0.05 * spread + 1e-300,
            "{name}: result {j}: {} and {spread}",
            got[j].1
        );
    }
}

pub(crate) fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}
