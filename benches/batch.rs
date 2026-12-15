//! Batch benchmark without a dependency. Run: `cargo bench --features simd --bench batch`.
//! It prints a Markdown table of nanoseconds per element for each batch function.

use std::hint::black_box;
use std::io::Write;
use std::time::Instant;

use ricemath_steam::{BatchError, Error};
use ricemath_steam::{b23_pressure, b23_pressure_batch, b23_temperature, b23_temperature_batch};
use ricemath_steam::{saturation_pressure, saturation_pressure_batch};
use ricemath_steam::{saturation_temperature, saturation_temperature_batch};

type Scalar = fn(f64) -> Result<f64, Error>;
type Batch = fn(&[f64], &mut [Result<f64, Error>]) -> Result<(), BatchError>;

const SIZES: [usize; 3] = [64, 1_000, 100_000];
/// Elements processed for each measurement, so that small sizes repeat.
const WORK: usize = 4_000_000;

#[allow(clippy::cast_precision_loss)]
fn inputs(lo: f64, hi: f64, n: usize) -> Vec<f64> {
    let step = (hi - lo) / (n as f64 + 1.0);
    (1..=n).map(|i| lo + step * i as f64).collect()
}
