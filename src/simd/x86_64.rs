//! AVX2 kernels: 4 lanes of `f64`. Only IEEE add, sub, mul, div and sqrt, in the order of the
//! scalar code; no fused multiply-add. Bad lanes may hold NaN or infinity; the caller discards them.

use core::arch::x86_64::{
    __m256d, _mm256_add_pd, _mm256_div_pd, _mm256_mul_pd, _mm256_set_pd, _mm256_set1_pd,
    _mm256_sqrt_pd, _mm256_storeu_pd, _mm256_sub_pd,
};

use super::Op;

const SAT: [f64; 10] = [
    0.116_705_214_527_67e4,
    -0.724_213_167_032_06e6,
    -0.170_738_469_400_92e2,
    0.120_208_247_024_70e5,
    -0.323_255_503_223_33e7,
    0.149_151_086_135_30e2,
    -0.482_326_573_615_91e4,
    0.405_113_405_420_57e6,
    -0.238_555_575_678_49,
    0.650_175_348_447_98e3,
];
const B23: [f64; 5] = [
    0.348_051_856_289_69e3,
    -0.116_718_598_799_75e1,
    0.101_929_700_393_26e-2,
    0.572_544_598_627_46e3,
    0.139_188_397_788_70e2,
];

/// Evaluates `op` on four lanes with AVX2.
/// Callers have checked the run-time AVX2 flag.
pub(super) fn eval4(op: Op, x: [f64; 4]) -> [f64; 4] {
    let mut out = [0.0; 4];
    // SAFETY: the only caller, `simd::eval4`, runs after the run-time check for AVX2.
    unsafe { run(op, x, &mut out) };
    out
}

#[target_feature(enable = "avx2")]
fn run(op: Op, x: [f64; 4], out: &mut [f64; 4]) {
    let v = _mm256_set_pd(x[3], x[2], x[1], x[0]);
    let r = match op {
        Op::B23Pressure => b23_pressure(v),
        Op::B23Temperature => b23_temperature(v),
        Op::SaturationPressure => sat_pressure(v),
        Op::SaturationTemperature => sat_temperature(v),
    };
    // SAFETY: `out` holds four `f64`; the unaligned store writes exactly 32 bytes.
    unsafe { _mm256_storeu_pd(out.as_mut_ptr(), r) };
}

#[target_feature(enable = "avx2")]
fn c(v: f64) -> __m256d {
    _mm256_set1_pd(v)
}

/// `(a * t + b) * t + cc` in the scalar order.
#[target_feature(enable = "avx2")]
fn horner2(a: f64, b: f64, cc: f64, t: __m256d) -> __m256d {
    let inner = _mm256_add_pd(_mm256_mul_pd(c(a), t), c(b));
    _mm256_add_pd(_mm256_mul_pd(inner, t), c(cc))
}

#[target_feature(enable = "avx2")]
fn b23_pressure(t: __m256d) -> __m256d {
    horner2(B23[2], B23[1], B23[0], t)
}

#[target_feature(enable = "avx2")]
fn b23_temperature(p: __m256d) -> __m256d {
    let q = _mm256_div_pd(_mm256_sub_pd(p, c(B23[4])), c(B23[2]));
    _mm256_add_pd(c(B23[3]), _mm256_sqrt_pd(q))
}

/// `(x + a) * x + b` in the scalar order.
#[target_feature(enable = "avx2")]
fn monic2(x: __m256d, a: f64, b: f64) -> __m256d {
    _mm256_add_pd(_mm256_mul_pd(_mm256_add_pd(x, c(a)), x), c(b))
}

#[target_feature(enable = "avx2")]
fn sat_pressure(t: __m256d) -> __m256d {
    let [n1, n2, n3, n4, n5, n6, n7, n8, n9, n10] = SAT;
    let th = _mm256_add_pd(t, _mm256_div_pd(c(n9), _mm256_sub_pd(t, c(n10))));
    let a = monic2(th, n1, n2);
    let b = horner2(n3, n4, n5, th);
    let cc = horner2(n6, n7, n8, th);
    let four_ac = _mm256_mul_pd(_mm256_mul_pd(c(4.0), a), cc);
    let disc = _mm256_sub_pd(_mm256_mul_pd(b, b), four_ac);
    let den = _mm256_add_pd(_mm256_sub_pd(c(-0.0), b), _mm256_sqrt_pd(disc));
    let x = _mm256_div_pd(_mm256_mul_pd(c(2.0), cc), den);
    let x2 = _mm256_mul_pd(x, x);
    _mm256_mul_pd(x2, x2)
}

#[target_feature(enable = "avx2")]
fn sat_temperature(p: __m256d) -> __m256d {
    let [n1, n2, n3, n4, n5, n6, n7, n8, n9, n10] = SAT;
    let beta = _mm256_sqrt_pd(_mm256_sqrt_pd(p));
    let e = monic2(beta, n3, n6);
    let f = horner2(n1, n4, n7, beta);
    let g = horner2(n2, n5, n8, beta);
    let four_eg = _mm256_mul_pd(_mm256_mul_pd(c(4.0), e), g);
    let disc = _mm256_sub_pd(_mm256_mul_pd(f, f), four_eg);
    let den = _mm256_sub_pd(_mm256_sub_pd(c(-0.0), f), _mm256_sqrt_pd(disc));
    let d = _mm256_div_pd(_mm256_mul_pd(c(2.0), g), den);
    let big = _mm256_add_pd(c(n10), d);
    let small = _mm256_add_pd(c(n9), _mm256_mul_pd(c(n10), d));
    let disc2 = _mm256_sub_pd(_mm256_mul_pd(big, big), _mm256_mul_pd(c(4.0), small));
    let root = _mm256_sqrt_pd(disc2);
    _mm256_div_pd(_mm256_mul_pd(c(2.0), small), _mm256_add_pd(big, root))
}
