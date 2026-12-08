# cargo-mutants result: src/surface.rs

Run: the whole-crate idle-work run `cargo mutants` at c6a123b1894c (2026-12-07 17:16-19:32 UTC, not partial); src/surface.rs is the same at a28d0b1a44df. cargo-mutants 27.1.0, Rust 1.100.1.

Bar: detected / (detected + missed) >= 90%, where detected = caught + timeout. Unviable mutants (they do not compile) are not counted.

| Caught | Missed | Timeout | Unviable | Score | Bar met |
| --- | --- | --- | --- | --- | --- |
| 12 | 0 | 1 | 1 | 100.0% | yes |

## Missed mutants

None.

## Timeouts

- `src/surface.rs:94:15: replace * with / in surface_tension`
