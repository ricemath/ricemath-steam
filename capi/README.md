# C library

Build and link instructions are in [the C API page](../docs/c-api.md).

## Number types

C offers the plain `double` functions, `_f32` for `float` inputs and results,
`_ratio` for exact ratio inputs, and `_i64` for signed integer inputs.
An `int32_t` fits in `_i64` without loss. Use `_i64` because C silently converts an
`int64_t` to `double`, even when the integer is above 2^53 and loses a digit.
The library rejects an integer that `double` cannot hold exactly, including 2^53 + 1.

`rm_ratio` has two `int64_t` fields, `num` and `den`. The denominator must not be zero;
a negative denominator is allowed. Ratios are rounded once to `double` for these
rounded formulas. An integral ratio must also fit exactly in `double`.
Every ratio form currently in the index is rounded: its output keeps the plain C type,
including state records, region codes, and fixed-size output arrays. There are no exact
result formulas in the current index; no rounded result is advertised as an exact ratio.
The library allocates no memory for these forms. Existing error codes and caller-owned
details apply, and an error leaves the output unchanged.

For example, `rm_steam_region_of(3.0, 300.0, &region, NULL)`,
`rm_steam_region_of_f32(3.0f, 300.0f, &region, NULL)`,
`rm_steam_region_of_ratio((rm_ratio){3, 1}, (rm_ratio){300, 1}, &region, NULL)`,
and `rm_steam_region_of_i64(3, 300, &region, NULL)` each return status 0 and
write the region code `1`. The `_f32` region result is an integer classification;
functions with real results write `float` or a record of `float` fields.

```c
int32_t region = 0;
rm_steam_region_of(3.0, 300.0, &region, NULL);
printf("%d ", region);
rm_steam_region_of_f32(3.0f, 300.0f, &region, NULL);
printf("%d ", region);
rm_steam_region_of_ratio((rm_ratio){3, 1}, (rm_ratio){300, 1}, &region, NULL);
printf("%d ", region);
rm_steam_region_of_i64(3, 300, &region, NULL);
printf("%d\n", region);
```

```text
1 1 1 1
```

The following index entries have no C scalar forms:

- `batch_kernel`: selects the Rust kernel and has no real input.
- `force_scalar_kernel`: controls the Rust kernel and has no real input.
- `b23_pressure_batch`: Rust slice inputs and caller scratch are outside this C binding.
- `b23_temperature_batch`: Rust slice inputs and caller scratch are outside this C binding.
- `saturation_pressure_batch`: Rust slice inputs and caller scratch are outside this C binding.
- `saturation_temperature_batch`: Rust slice inputs and caller scratch are outside this C binding.
- `state_from`: use the existing C property selector calls for the desired state properties.
- `call_batch`: bulk records keep their declared float fields; use its existing `_f32` call.
- `call_batch_stats`: nested statistics and buffers keep their declared `double` fields.
- `status_code`: an integer status helper with no real input.
- `find`: a Rust lookup helper with no real input.
- `merge_statistics`: merges statistics records and has no scalar real input.

