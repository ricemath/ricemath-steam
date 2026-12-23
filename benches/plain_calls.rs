//! Scalar timing without dependencies. Run `cargo bench --offline --locked --bench plain_calls`.
#[path = "../tests/support/plain_api.rs"]
mod plain_api;
use core::hint::black_box;
use std::io::Write;
use std::time::Instant;

fn measure(mut call: impl FnMut()) -> f64 {
    let mut best = f64::INFINITY;
    for _ in 0..3 {
        let start = Instant::now();
        for _ in 0..100_000 {
            call();
        }
        best = best.min(start.elapsed().as_secs_f64() * 1e9 / 100_000.0);
    }
    best
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = std::io::stdout().lock();
    if std::env::args().any(|arg| arg == "--snapshot") {
        out.write_all(plain_api::render()?.as_bytes())?;
        return Ok(());
    }
    writeln!(out, "| function | ns/call |")?;
    writeln!(out, "|---|---:|")?;
    let state = measure(|| {
        let _ = black_box(ricemath_steam::state_pt(
            black_box(3.0_f64),
            black_box(300.0),
        ));
    });
    let pressure = measure(|| {
        let _ = black_box(ricemath_steam::saturation_pressure(black_box(450.0_f64)));
    });
    let temperature = measure(|| {
        let _ = black_box(ricemath_steam::saturation_temperature(black_box(1.0_f64)));
    });
    writeln!(
        out,
        "| state_pt | {state:.1} |\n| saturation_pressure | {pressure:.1} |\n| saturation_temperature | {temperature:.1} |"
    )?;
    Ok(())
}
