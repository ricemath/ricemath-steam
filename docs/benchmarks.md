# Batch benchmarks

This document shows the measured cost of the batch functions.
The SIMD kernel gives no gain on the tested processor. It is slower than the scalar kernel for three of four functions.
The reason is that each lane must do the scalar operations in the same order, and `libm` calls stay scalar.
The results are the same bits in all three columns. Speed is the only difference.

- Processor family: Intel Xeon E5-2699 v4 (Broadwell, AVX2)
- Compiler: rustc 1.100.1 (20ddd0171 2026-11-25)
- Kernel of the SIMD column: avx2
- Unit: nanoseconds for each element, best of three runs. Lower is better.

Command to repeat:

```text
cargo bench --offline --locked --features simd --bench batch
```

Without the feature `simd`, the last two columns measure the scalar kernel.

| function | elements | scalar loop ns | batch scalar kernel ns | batch simd kernel ns |
|---|---|---|---|---|
| b23_pressure_batch | 64 | 13.9 | 12.5 | 13.5 |
| b23_pressure_batch | 1000 | 13.9 | 13.2 | 12.4 |
| b23_pressure_batch | 100000 | 11.8 | 10.4 | 12.4 |
| b23_temperature_batch | 64 | 10.9 | 10.8 | 16.6 |
| b23_temperature_batch | 1000 | 11.1 | 10.7 | 16.2 |
| b23_temperature_batch | 100000 | 11.5 | 11.5 | 19.8 |
| saturation_pressure_batch | 64 | 16.5 | 19.2 | 21.9 |
| saturation_pressure_batch | 1000 | 15.8 | 18.7 | 21.5 |
| saturation_pressure_batch | 100000 | 16.3 | 21.2 | 23.4 |
| saturation_temperature_batch | 64 | 25.3 | 29.9 | 39.1 |
| saturation_temperature_batch | 1000 | 32.9 | 33.0 | 32.9 |
| saturation_temperature_batch | 100000 | 25.6 | 31.2 | 35.8 |

The times vary by a few nanoseconds from run to run. Treat a difference of less than 10 percent as noise.
The NEON kernel is not measured here.


## Plain scalar calls before uncertainty support

The plain-call baseline uses `state_pt`, `saturation_pressure`, and
`saturation_temperature` as representative common entry points. No usage telemetry
is available to rank callers. Each measurement is the best of three runs of 100,000
successful f64 calls, with black-boxed inputs and outputs and the release profile.
The loop and result handling are included; compilation is excluded. There is no
benchmark dependency. These results describe the library sources at the current
plain API baseline (version 0.1.2); no library source was changed for the measurement.

```text
cargo bench --offline --locked -j 2 --bench plain_calls
```

Compiler: rustc 1.100.1 (20ddd0171 2026-11-25). Unit: nanoseconds per call.
Inputs: state_pt(3 MPa, 300 K), saturation_pressure(450 K),
saturation_temperature(1 MPa). Repeat on the same target when comparing changes.

| function | ns/call |
|---|---:|
| state_pt | 870.3 |
| saturation_pressure | 18.8 |
| saturation_temperature | 27.4 |

## Bulk call against a loop

This table compares a loop of plain calls with one bulk call (`call_batch`) on a column of rows.
The function is `saturation_pressure`. Unit: nanoseconds for each row, best of five runs. Lower is
better. The times of one run vary by a few tens of percent: treat a small difference as noise. The
Python loop calls the plain function from Python for each row, so the loop costs much more than the
formula. The bulk call makes one call for the whole column.

Commands to repeat (from the repository root):

```text
cargo build --offline --locked --release -p ricemath-steam-capi
cargo bench --offline --locked --bench bulk
PYTHONPATH=python RICEMATH_STEAM_LIB=target/release/libricemath_steam_capi.so \
python3 tools/bench/bench_bulk.py
```

| function | rows | Python loop ns | Python bulk call ns | Rust loop ns | Rust bulk call ns |
|---|---|---|---|---|---|
| saturation_pressure | 1000 | 6941.3 | 101.8 | 26.3 | 23.8 |
| saturation_pressure | 100000 | 9279.0 | 37.6 | 15.7 | 21.4 |

In Rust the plain call is already fast: the bulk call gives no gain there, and for a large column
it can be a little slower than the loop (it finds the function in a table for each call). The gain
is in Python, where each call from a loop costs far more than the formula. The same numbers are in
`docs/bulk-facts.json`. See [the guide](guide/bulk-data.md).
