# cargo-mutants result: src/region3.rs

Run: the whole-crate idle-work run `cargo mutants` at c6a123b1894c (2026-12-07 17:16-19:32 UTC, not partial); src/region3.rs is the same at a28d0b1a44df. cargo-mutants 27.1.0, Rust 1.100.1.

Bar: detected / (detected + missed) >= 90%, where detected = caught + timeout. Unviable mutants (they do not compile) are not counted.

| Caught | Missed | Timeout | Unviable | Score | Bar met |
| --- | --- | --- | --- | --- | --- |
| 178 | 4 | 1 | 24 | 97.8% | yes |

## Missed mutants

- `src/region3.rs:365:15: replace < with == in saturated_liquid_region3`
- `src/region3.rs:365:15: replace < with <= in saturated_liquid_region3`
- `src/region3.rs:368:39: replace < with <= in saturated_liquid_region3`
- `src/region3.rs:415:14: replace < with <= in saturated_vapor_region3`

## Timeouts

- `src/region3.rs:416:21: replace + with * in saturated_vapor_region3`
