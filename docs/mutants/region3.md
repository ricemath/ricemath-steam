# cargo-mutants result: src/region3.rs

Run: the whole-crate idle-work run `cargo mutants` at c6a123b1894c (2026-12-07 17:16-19:32 UTC, not partial); src/region3.rs is the same at a28d0b1a44df. cargo-mutants 27.1.0, Rust 1.100.1.

Bar: detected / (detected + missed) >= 90%, where detected = caught + timeout. Unviable mutants (they do not compile) are not counted.

| Caught | Missed | Timeout | Unviable | Score | Bar met |
| --- | --- | --- | --- | --- | --- |
| 178 | 4 | 1 | 24 | 97.8% | yes |

## Missed mutants

No new test: each missed mutant below is equivalent (no input tells it apart from the code), with the reason on its line.

- `src/region3.rs:365:15: replace < with == in saturated_liquid_region3`: equivalent: the guard acts only on the no-root path, and for every `t` in 623.15..=647.0 K the scan finds `p - ps < 0` at an odd density above 322 first, so the guard never returns (docs/mutants/3-region4-float.md, line 365 `<` to `==`).
- `src/region3.rs:365:15: replace < with <= in saturated_liquid_region3`: equivalent: `lo` starts at 763 and steps down by 2, so it is always odd and never equals 322 (docs/mutants/3-region4-float.md, line 365 `<` to `<=`).
- `src/region3.rs:368:39: replace < with <= in saturated_liquid_region3`: equivalent: the result differs only if the pressure at an odd integer density equals `ps` bit for bit; a test cannot set `ps`, and no input is known that does it (docs/mutants/3-region4-float.md, line 368).
- `src/region3.rs:415:14: replace < with <= in saturated_vapor_region3`: equivalent: the extra pass at `lo = 322` is reached only when no sign change exists below 322, and for every `t` in range the vapor root is below 322 (docs/mutants/3-region4-float.md, line 415).

## Timeouts

- `src/region3.rs:416:21: replace + with * in saturated_vapor_region3`
