# Exact numbers in Rust

An exact number has no measurement in it: an integer, a fraction of integers in a
formula, a number defined by a standard, or a mathematical constant. Round it to
the float type once. This rule follows the owner decision supplied with this task;
this change corrects no existing library number.

The arithmetic rule has seven parts:

- a. Write a fraction as two integers and one division in the float type:
  `1.0 / 3.0`, rather than rounded decimal text.
- b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes `3/2`.
- c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
  otherwise multiply by one constant.
- d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and `cbrt`
  for `1/3`. Use `pow` with one constant for another fixed `p/q`.
- e. Take mathematical constants from `core::f64::consts` (or `f32`), or write
  one constant with 17 significant digits and its exact formula in a comment.
  Write every digit of a number defined by a standard.
- f. Write a power of ten as `1eN` with `N >= 0`. Divide for a negative power:
  `x / 1e7`.
- g. Measured, fitted, or chosen numbers are not exact. Write them as the source
  prints them and mark them `cited`.

## Gate check and marks

`python3 -I tools/check_exact_numbers.py` reads `tools/exact_scope.txt`, one path
per line. Empty lines are ignored. A missing file is an error. The checker scans
Rust code before a line `#[cfg(test)]`, ignoring comments (including nested block
comments), strings, raw strings, and character literals. Lifetimes remain code.
Integer literals, radix literals, tuple indices, ranges, and integer method calls
are not decimal literals.

A decimal token has a point, exponent, or float suffix. Underscores and suffixes
do not change its value. The checker uses exact rational arithmetic: an integer
value or a rational with a power-of-two denominator passes without a mark. Thus
`0.125` and `1e3` pass. Other values require one of these line-comment marks:

- `// cited: <source>` permits measured, fitted, or chosen numbers on that line.
  Give the citation used in the number's documentation.
- `// cited-begin: <source>` through `// cited-end` permits a cited block.
- `// exact-ok: <reason>` permits an algorithm tolerance or limit on that line.
  It must never exempt a formula number.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` permits only a table of
  mathematical constants under rule e. Give the exact formula or generator.

The mark must start the comment. `// note: cited: x` grants no exemption. A mark
with no source or reason fails even if the line contains no decimal token. The
checker recognizes marks syntactically; reviewers must check their stated use.
It does not prove factor simplification, exponent choice, or citation accuracy.
An unmarked refused token gives exit code 1 and this diagnostic:

```text
<file>:<line>: literal <literal> is not exact; use a fraction or mark
```

Success prints `check_exact_numbers: ok`. The gate part
`tools/gate.d/15-exact-numbers.sh` runs the in-memory self-test first, then the
scope check. The self-test exercises each required passing and failing form.

## Initial scope

There are **10** passing hand-written source files in the sorted scope:

- `src/batch.rs`
- `src/bulk.rs`
- `src/by_name.rs`
- `src/dual.rs`
- `src/error.rs`
- `src/float.rs`
- `src/lib.rs`
- `src/number.rs`
- `src/series.rs`
- `src/simd/mod.rs`

The inventory uses tracked `src/**/*.rs` paths. Files in a `generated` folder,
and files whose first comment says a tool writes them, stay outside the scope.
All 19 generated files in this inventory are in `src/generated/`. Of the 38
hand-written files, the following 28 remain outside the scope, with **541**
refused literals in total. Counts come from this checker before test code;
they are an inventory for later work, not permission to change these numbers.

| Source file | Refused literals |
|---|---:|
| `src/b23.rs` | 11 |
| `src/batch/kernel.rs` | 7 |
| `src/conductivity.rs` | 39 |
| `src/conductivity_critical.rs` | 47 |
| `src/conductivity_u.rs` | 21 |
| `src/dielectric.rs` | 21 |
| `src/ionization.rs` | 13 |
| `src/refractive.rs` | 18 |
| `src/region1.rs` | 39 |
| `src/region2.rs` | 54 |
| `src/region2_metastable.rs` | 24 |
| `src/region3.rs` | 47 |
| `src/region3_5_u.rs` | 8 |
| `src/region4.rs` | 20 |
| `src/region5.rs` | 20 |
| `src/region_u.rs` | 15 |
| `src/select.rs` | 20 |
| `src/simd/aarch64.rs` | 15 |
| `src/simd/x86_64.rs` | 15 |
| `src/state.rs` | 1 |
| `src/state_pairs.rs` | 18 |
| `src/steam_u.rs` | 17 |
| `src/steam_u/inverse.rs` | 3 |
| `src/steam_u/wet.rs` | 2 |
| `src/surface.rs` | 5 |
| `src/uncertain.rs` | 3 |
| `src/viscosity.rs` | 36 |
| `src/whole_task.rs` | 2 |

A task that adds a source file with new functions adds its path to
`tools/exact_scope.txt`.
