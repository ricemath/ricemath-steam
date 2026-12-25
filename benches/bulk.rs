//! Bulk benchmark without a dependency. Run: `cargo bench --offline --locked --bench bulk`.
//! It prints one line for each case: function, rows, ns for each row of the Rust loop and of the
//! bulk call.

use core::hint::black_box;
use std::io::Write;
use std::time::Instant;

use ricemath_steam::bulk::{call_batch, find};
use ricemath_steam::saturation_pressure;

const ROWS: [u32; 2] = [1_000, 100_000];
/// Rows processed for each measurement, so that small sizes repeat.
const WORK: u32 = 4_000_000;

/// Best of five runs, in nanoseconds for each row.
fn measure(n: u32, mut run: impl FnMut()) -> f64 {
    let reps = (WORK / n).max(1);
    let mut best = f64::MAX;
    for _ in 0..5 {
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
    let id = find("saturation_pressure").map_or(0, |f| f.id);
    for n in ROWS {
        let step = 370.0 / (f64::from(n) + 1.0);
        let t: Vec<f64> = (1..=n).map(|i| 275.0 + step * f64::from(i)).collect();
        let mut p = vec![0.0; n as usize];
        let mut status = vec![0_i32; n as usize];
        let lp = measure(n, || {
            for (x, out) in t.iter().zip(p.iter_mut()) {
                *out = saturation_pressure(black_box(*x)).unwrap_or(f64::NAN);
            }
            black_box(&p);
        });
        let bulk = measure(n, || {
            let r = call_batch(id, &[black_box(&t)], &mut [&mut p], &mut status);
            black_box(r.is_ok());
            black_box(&p);
        });
        let mut out = std::io::stdout().lock();
        let _ = writeln!(
            out,
            "saturation_pressure {n} rust_loop {lp:.1} rust_bulk {bulk:.1}"
        );
    }
}
