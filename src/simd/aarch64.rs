//! NEON kernels with two `f64` lanes. Four widened `f32` inputs use two vectors.
//! Each lane follows the scalar order with separate multiply and add operations.

use core::arch::aarch64::{
    float64x2_t, vaddq_f64, vdivq_f64, vdupq_n_f64, vld1q_f64, vmulq_f64, vsqrtq_f64, vst1q_f64,
    vsubq_f64,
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

/// Evaluates four inputs as two NEON vectors. ARM64 always has NEON.
pub(super) fn eval4(op: Op, x: [f64; 4]) -> [f64; 4] {
    let mut out = [0.0; 4];
    // SAFETY: NEON is required by the ARM64 target.
    unsafe { run(op, &x, &mut out) };
    out
}

#[target_feature(enable = "neon")]
fn run(op: Op, x: &[f64; 4], out: &mut [f64; 4]) {
    for (input, output) in x.chunks_exact(2).zip(out.chunks_exact_mut(2)) {
        // SAFETY: each input chunk contains two initialized f64 values.
        let v = unsafe { vld1q_f64(input.as_ptr()) };
        let r = match op {
            Op::B23Pressure => b23_pressure(v),
            Op::B23Temperature => b23_temperature(v),
            Op::SaturationPressure => sat_pressure(v),
            Op::SaturationTemperature => sat_temperature(v),
        };
        // SAFETY: each output chunk has room for the two f64 lanes.
        unsafe { vst1q_f64(output.as_mut_ptr(), r) };
    }
}

#[target_feature(enable = "neon")]
fn c(v: f64) -> float64x2_t {
    vdupq_n_f64(v)
}

/// `(a * t + b) * t + cc` in the scalar order.
#[target_feature(enable = "neon")]
fn horner2(a: f64, b: f64, cc: f64, t: float64x2_t) -> float64x2_t {
    let inner = vaddq_f64(vmulq_f64(c(a), t), c(b));
    vaddq_f64(vmulq_f64(inner, t), c(cc))
}

#[target_feature(enable = "neon")]
fn b23_pressure(t: float64x2_t) -> float64x2_t {
    horner2(B23[2], B23[1], B23[0], t)
}

#[target_feature(enable = "neon")]
fn b23_temperature(p: float64x2_t) -> float64x2_t {
    let q = vdivq_f64(vsubq_f64(p, c(B23[4])), c(B23[2]));
    vaddq_f64(c(B23[3]), vsqrtq_f64(q))
}

/// `(x + a) * x + b` in the scalar order.
#[target_feature(enable = "neon")]
fn monic2(x: float64x2_t, a: f64, b: f64) -> float64x2_t {
    vaddq_f64(vmulq_f64(vaddq_f64(x, c(a)), x), c(b))
}

#[target_feature(enable = "neon")]
fn sat_pressure(t: float64x2_t) -> float64x2_t {
    let [n1, n2, n3, n4, n5, n6, n7, n8, n9, n10] = SAT;
    let th = vaddq_f64(t, vdivq_f64(c(n9), vsubq_f64(t, c(n10))));
    let a = monic2(th, n1, n2);
    let b = horner2(n3, n4, n5, th);
    let cc = horner2(n6, n7, n8, th);
    let four_ac = vmulq_f64(vmulq_f64(c(4.0), a), cc);
    let disc = vsubq_f64(vmulq_f64(b, b), four_ac);
    let den = vaddq_f64(vsubq_f64(c(-0.0), b), vsqrtq_f64(disc));
    let x = vdivq_f64(vmulq_f64(c(2.0), cc), den);
    let x2 = vmulq_f64(x, x);
    vmulq_f64(x2, x2)
}

#[target_feature(enable = "neon")]
fn sat_temperature(p: float64x2_t) -> float64x2_t {
    let [n1, n2, n3, n4, n5, n6, n7, n8, n9, n10] = SAT;
    let beta = vsqrtq_f64(vsqrtq_f64(p));
    let e = monic2(beta, n3, n6);
    let f = horner2(n1, n4, n7, beta);
    let g = horner2(n2, n5, n8, beta);
    let four_eg = vmulq_f64(vmulq_f64(c(4.0), e), g);
    let disc = vsubq_f64(vmulq_f64(f, f), four_eg);
    let den = vsubq_f64(vsubq_f64(c(-0.0), f), vsqrtq_f64(disc));
    let d = vdivq_f64(vmulq_f64(c(2.0), g), den);
    let big = vaddq_f64(c(n10), d);
    let small = vaddq_f64(c(n9), vmulq_f64(c(n10), d));
    let disc2 = vsubq_f64(vmulq_f64(big, big), vmulq_f64(c(4.0), small));
    let root = vsqrtq_f64(disc2);
    vdivq_f64(vmulq_f64(c(2.0), small), vaddq_f64(big, root))
}
