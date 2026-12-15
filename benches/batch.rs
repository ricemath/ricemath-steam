//! Batch benchmark without a dependency. Run: `cargo bench --features simd --bench batch`.
//! It prints a Markdown table of nanoseconds per element for each batch function.

use core::hint::black_box;
use std::io::Write;
use std::time::Instant;

use ricemath_steam::{BatchError, Error};
use ricemath_steam::{b23_pressure, b23_pressure_batch, b23_temperature, b23_temperature_batch};
use ricemath_steam::{saturation_pressure, saturation_pressure_batch};
use ricemath_steam::{saturation_temperature, saturation_temperature_batch};

type Scalar = fn(f64) -> Result<f64, Error>;
type Batch = fn(&[f64], &mut [Result<f64, Error>]) -> Result<(), BatchError>;
type Case = (&'static str, Scalar, Batch, f64, f64);

const SIZES: [u32; 3] = [64, 1_000, 100_000];
/// Elements processed for each measurement, so that small sizes repeat.
const WORK: u32 = 4_000_000;

fn inputs(lo: f64, hi: f64, n: u32) -> Vec<f64> {
    let step = (hi - lo) / (f64::from(n) + 1.0);
    (1..=n).map(|i| lo + step * f64::from(i)).collect()
}

/// Best of three runs, in nanoseconds per element.
fn measure(n: u32, mut run: impl FnMut()) -> f64 {
    let reps = (WORK / n).max(1);
    let mut best = f64::MAX;
    for _ in 0..3 {
        let start = Instant::now();
        for _ in 0..reps {
            run();
        }
        let per = start.elapsed().as_secs_f64() * 1e9 / (f64::from(reps) * f64::from(n));
        best = best.min(per);
    }
    best
}

fn main() {
    let cases: [Case; 4] = [
        (
            "b23_pressure_batch",
            b23_pressure,
            b23_pressure_batch,
            623.2,
            863.0,
        ),
        (
            "b23_temperature_batch",
            b23_temperature,
            b23_temperature_batch,
            16.6,
            99.9,
        ),
        (
            "saturation_pressure_batch",
            saturation_pressure,
            saturation_pressure_batch,
            273.2,
            647.0,
        ),
        (
            "saturation_temperature_batch",
            saturation_temperature,
            saturation_temperature_batch,
            0.001,
            22.0,
        ),
    ];
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "kernel: {}", ricemath_steam::batch_kernel());
    let _ = writeln!(
        out,
        "| function | elements | scalar loop ns | batch scalar kernel ns | batch simd kernel ns |"
    );
    let _ = writeln!(out, "|---|---|---|---|---|");
    for (name, scalar, batch, lo, hi) in cases {
        for n in SIZES {
            let input = inputs(lo, hi, n);
            let mut result = vec![Ok(0.0); input.len()];
            let looped = measure(n, || {
                for (x, r) in black_box(&input).iter().zip(result.iter_mut()) {
                    *r = scalar(*x);
                }
                black_box(&result);
            });
            #[cfg(feature = "simd")]
            ricemath_steam::batch::force_scalar_kernel(true);
            let plain = measure(n, || {
                let _ = batch(black_box(&input), &mut result);
                black_box(&result);
            });
            #[cfg(feature = "simd")]
            ricemath_steam::batch::force_scalar_kernel(false);
            let fast = measure(n, || {
                let _ = batch(black_box(&input), &mut result);
                black_box(&result);
            });
            let _ = writeln!(
                out,
                "| {name} | {n} | {looped:.1} | {plain:.1} | {fast:.1} |"
            );
        }
    }
}
