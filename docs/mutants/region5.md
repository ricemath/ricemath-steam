# cargo-mutants result: src/region5.rs

Run: the whole-crate idle-work run `cargo mutants` at c6a123b1894c (2026-12-07 17:16-19:32 UTC, not partial); src/region5.rs is the same at a28d0b1a44df. cargo-mutants 27.1.0, Rust 1.100.1.

Bar: detected / (detected + missed) >= 90%, where detected = caught + timeout. Unviable mutants (they do not compile) are not counted.

| Caught | Missed | Timeout | Unviable | Score | Bar met |
| --- | --- | --- | --- | --- | --- |
| 102 | 1 | 0 | 21 | 99.0% | yes |

## Missed mutants

No new test: each missed mutant below is equivalent (no input tells it apart from the code), with the reason on its line.

- `src/region5.rs:146:16: replace / with * in gibbs`: equivalent: IEEE division by 1.0 and multiplication by 1.0 both return `p` exactly (docs/mutants/3-region4-float.md, line 146).

## Timeouts

None.
