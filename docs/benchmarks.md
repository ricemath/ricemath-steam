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
