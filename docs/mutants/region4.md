# cargo-mutants result: src/region4.rs

Run: `nice -n 19 cargo mutants --file src/region4.rs -j 4` at a28d0b1a44df (2026-12-08, session). cargo-mutants 27.1.0, Rust 1.100.1.

Bar: detected / (detected + missed) >= 90%, where detected = caught + timeout. Unviable mutants (they do not compile) are not counted.

| Caught | Missed | Timeout | Unviable | Score | Bar met |
| --- | --- | --- | --- | --- | --- |
| 252 | 1 | 3 | 12 | 99.6% | yes |

## Missed mutants

- `src/region4.rs:192:37: replace < with <= in Dd::decimal`

## Timeouts

- `src/region4.rs:192:29: replace * with / in Dd::decimal`
- `src/region4.rs:193:19: replace *= with += in Dd::decimal`
- `src/region4.rs:193:19: replace *= with /= in Dd::decimal`
