Mutants not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

Command: `CARGO_NET_OFFLINE=true cargo mutants -p ricemath-steam -f src/float.rs -f src/region3.rs -f src/region5.rs -f src/series.rs --no-shuffle -j 4 -o target/mutants-float-region3` (cargo-mutants 27.1.0).
Line numbers are those of the task list; find each place by its function and operator.
The same code facts are listed in `docs/mutants/4-region3-float.md`; `tests/mutants_6_float_region3.rs` pins them, so a later change that breaks one is seen.

## Equivalent mutants

| Location | Mutation | Why no test can tell |
| --- | --- | --- |
| src/float.rs line 47 `<impl Float for f32>::from_f64`, `0x7f80_0000 \| if ...` | `\|` to `^` | The right operand is at most `0x007f_ffff` (`fraction >> 29` has 23 bits), so it shares no bit with `0x7f80_0000`. |
| src/float.rs line 64 `from_f64`, `(1_u64 << 52) \| fraction` | `\|` to `^` | `fraction` is masked to bits 0 to 51, so it never has bit 52. |
| src/float.rs line 72 `from_f64`, `sign \| magnitude` | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7f80_0000`, so they share no bit. |
| src/region3.rs line 365 `saturated_liquid_region3`, `lo < 322.0` | `<` to `<=` | `lo` starts at 763 and steps by 2, so it is odd and never equals 322. |
| src/region3.rs line 365 `saturated_liquid_region3`, `lo < 322.0` | `<` to `==` | The guard acts only on the no-root path; for every `t` in range the root is found at a density above 323 first. |
| src/region3.rs line 415 `saturated_vapor_region3`, `lo < 322.0` | `<` to `<=` | The pass at `lo = 322` is reached only when no sign change exists below 322, and the vapor root is below 322 for every `t` in range. |
| src/region5.rs line 146 `gibbs`, `p / 1.0` | `/` to `*` | IEEE division and multiplication by 1.0 both return `p` exactly. |
| src/series.rs line 41 `powi`, `n < 0` | `<` to `<=` | For `n = 0` the result is `1.0 / 1.0`, which is 1.0 like `acc`. |

## Loops that run more than 120 seconds

None of these loops has an iteration counter; each ends only by its comparison. The code is not changed in this row.

| Location | Mutation | Iteration limit? |
| --- | --- | --- |
| src/region3.rs line 416 `saturated_vapor_region3` | `lo + 1.0` to `lo * 1.0` | No: `lo` stays at 40, so the `while` loop has no end. |
| src/series.rs line 34 `powi` | `e > 0` to `e == 0` | No: with `n = 0`, `e` stays 0 and the loop has no end. |
| src/series.rs line 34 `powi` | `e > 0` to `e >= 0` | No: `e` is a `u32`, so the condition is always true and the loop has no end. |
