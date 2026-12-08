Mutants not caught before this row: 11; killed by this row: 0; listed as equivalent: 11.

Command: `CARGO_NET_OFFLINE=true cargo mutants -p ricemath-steam -f src/region3.rs -f src/float.rs -f src/region4.rs -f src/region5.rs -f src/select.rs -f src/series.rs --no-shuffle -j 4 -o target/mutants-region3-float` (cargo-mutants 27.1.0).
Line numbers are those of the list in the task (commit 0cf852c3ab); find each place by its function and operator.
Run in this row: 742 of the 1063 mutants were tested before the session time ended (all of float.rs, region3.rs, region4.rs, region5.rs and series.rs); the run reported the same 10 MISSED and 6 TIMEOUT mutants as the list for those files. The select.rs mutant is taken from the list.

Each of the 11 mutants changes no result on any input the public or crate API can give, so no test
can kill it. The tests in `tests/mutants_4_region3_float.rs` pin the code facts named below (the
region 3 scans find their root before the guard at 322 kg/m3 at both range ends and 47 points
between; the `from_f64` sign and magnitude fields share no bit, also at the carry to infinity and
for a NaN with all fraction bits set), so a later code change that breaks a fact is seen.

## Equivalent mutants

| Location | Mutation | Why no test can tell |
| --- | --- | --- |
| src/float.rs line 47 `<impl Float for f32>::from_f64`, `0x7f80_0000 \| if ...` | `\|` to `^` | The right operand is at most `0x007f_ffff` (`fraction >> 29` has 23 bits, and `0x0040_0000` is bit 22), so it shares no bit with `0x7f80_0000` and `^` equals `\|`. |
| src/float.rs line 64 `<impl Float for f32>::from_f64`, `(1_u64 << 52) \| fraction` | `\|` to `^` | `fraction` is masked with `0x000f_ffff_ffff_ffff` (bits 0 to 51), so it never has bit 52 and `^` equals `\|`. |
| src/float.rs line 72 `<impl Float for f32>::from_f64`, `sign \| magnitude` | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7f80_0000` (bits 0 to 30, also after the rounding carry), so `^` equals `\|`. |
| src/region3.rs line 365 `saturated_liquid_region3`, `lo < 322.0` | `<` to `<=` | `lo` starts at 763 and steps down by 2, so it is always odd and never equals 322. |
| src/region3.rs line 365 `saturated_liquid_region3`, `lo < 322.0` | `<` to `==` | The guard acts only on the no-root path, and for every `t` in 623.15..=647.0 K the scan finds `p - ps < 0` at an odd density above 322 first, so the guard never returns. |
| src/region3.rs line 368 `saturated_liquid_region3`, `p - ps < 0.0` | `<` to `<=` | The result differs only if the pressure at an odd integer density equals `ps` bit for bit; a test cannot set `ps`, and no input is known that does it. |
| src/region3.rs line 415 `saturated_vapor_region3`, `lo < 322.0` | `<` to `<=` | The extra pass at `lo = 322` is reached only when no sign change exists below 322, and for every `t` in range the vapor root is below 322. |
| src/region4.rs line 192 `Dd::decimal`, `fabs(x) * scale < 1e13` | `<` to `<=` | At equality `x * scale` rounds to `1e13`, so the next scale gives `m` ten times larger and an exact `fma` residual ten times larger, and `rest / scale` rounds the same real number. |
| src/region5.rs line 146 `gibbs`, `p / 1.0` | `/` to `*` | IEEE division by 1.0 and multiplication by 1.0 both return `p` exactly. |
| src/select.rs line 500 `wet_phases`, `p < 0.000_611_213` | `<` to `<=` | The two differ only at `p = 0.000611213` exactly, and there the bisection gives the same bits of `t` as `region4::saturation_temperature` (`select::tests::wet_phases_at_the_gap_limit_take_the_inverse_temperature` passes with both). |
| src/series.rs line 41 `powi`, `n < 0` | `<` to `<=` | For `n = 0` the loop does not run, `acc` is 1.0, and `1.0 / 1.0` is 1.0. |

## Loops that run more than 120 seconds

None of these loops has an iteration counter; each ends only by its comparison. The code is not
changed in this row; the locations are in the answer of the row.

| Location | Mutation | Iteration limit? |
| --- | --- | --- |
| src/region3.rs line 416 `saturated_vapor_region3` | `lo + 1.0` to `lo * 1.0` | No: the real loop ends because `lo` grows by 1 up to 322; with `lo * 1.0`, `lo` stays at 40 and the `while` loop has no end. |
| src/region4.rs line 192 `Dd::decimal` | `fabs(x) * scale` to `fabs(x) / scale` | No: the real loop ends when `fabs(x) * scale` reaches `1e13`; with `/` the left side falls toward 0 (and is 0 once `scale` is infinite), so the loop has no end. |
| src/region4.rs line 193 `Dd::decimal` | `scale *= 10.0` to `scale += 10.0` | No: the loop still ends, but `scale` grows by 10 per pass, so it needs about `1e12 / fabs(x)` passes. |
| src/region4.rs line 193 `Dd::decimal` | `scale *= 10.0` to `scale /= 10.0` | No: `scale` falls to 0, `fabs(x) * scale` stays below `1e13`, and the loop has no end. |
| src/series.rs line 34 `powi` | `e > 0` to `e == 0` | No: with `n = 0`, `e` stays 0 (`0 >> 1` is 0) and the loop has no end. |
| src/series.rs line 34 `powi` | `e > 0` to `e >= 0` | No: `e` is a `u32`, so `e >= 0` is always true and the loop has no end. |
