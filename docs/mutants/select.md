# cargo-mutants result: src/select.rs

Run: `nice -n 19 cargo mutants --file src/select.rs -j 4` at a28d0b1a44df (2026-12-08, session). cargo-mutants 27.1.0, Rust 1.100.1.

Bar: detected / (detected + missed) >= 90%, where detected = caught + timeout. Unviable mutants (they do not compile) are not counted.

| Caught | Missed | Timeout | Unviable | Score | Bar met |
| --- | --- | --- | --- | --- | --- |
| 146 | 1 | 0 | 131 | 99.3% | yes |

## Missed mutants

- `src/select.rs:500:18: replace < with <= in wet_phases`

## Timeouts

None.
