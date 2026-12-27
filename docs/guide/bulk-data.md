# Bulk data: one call for a whole column

You have a table with many rows, and you want one result for each row. You can call the
function one time for each row. In Python this loop costs much more than the formula. The
bulk call takes the whole column in one call and fills the result columns.
`docs/benchmarks.md` has the measured numbers.

The bulk call exists in Rust (`ricemath_steam::bulk::call_batch`), in C (`rm_steam_call_batch`)
in Python (`call_batch` and `call_array`), in R (`steam_bulk`), in MATLAB (`ricemath_steam_bulk`), in Fortran (`steam_bulk`), in Go (`steamcgo.Bulk`) and in JavaScript (`bulk` of the wasm module). It works for the 45 functions of the table
`ricemath_steam::bulk::FUNCTIONS`: the functions whose inputs and results are all real numbers.

## The rules

- You give one slice for each input and one output slice for each result. Each output has `n`
  rows. `row_status` has `n` rows.
- An input of length 1 is used for every row (a constant input).
- A bad row does not stop the call. Its results are NaN and its status is not 0: 1 for
  `invalid_input`, 2 for `out_of_range`, 3 for `no_value`. A good row has status 0.
- An error in the call itself (unknown function, wrong number of slices, other lengths) is found
  before any value is written. Nothing is written.
- Each value has the same bits as the plain call of the function.
- A bulk call has no formula of its own. Each row uses the plain function of the same name. The
  sources of that function are the sources of the row: see the "Sources" line of the function in
  [docs/pages/functions.md](../pages/functions.md).

## One column

```rust
use ricemath_steam::bulk::{call_batch, find};
use ricemath_steam::saturation_pressure;

let id = find("saturation_pressure").unwrap().id;
let t = [300.0, 400.0, 500.0];
let mut p = [0.0; 3];
let mut status = [0; 3];
call_batch(id, &[&t], &mut [&mut p], &mut status).unwrap();
assert_eq!(status, [0, 0, 0]);
// Each value has the bits of the plain call.
for (x, y) in t.iter().zip(&p) {
    assert_eq!(y.to_bits(), saturation_pressure(*x).unwrap().to_bits());
}
assert!((p[0] - 0.003537).abs() < 1e-6); // MPa
```

In Python, with the module `array` (no other package is needed):

```python
import array
from pyrmathsteam import call_batch

t = array.array("d", [300.0, 400.0, 500.0])
p = array.array("d", [0.0] * 3)
status = array.array("i", [0] * 3)
call_batch("saturation_pressure", [t], [p], status)
print([round(x, 6) for x in p], list(status))
```

```text
[0.003537, 0.245753, 2.638898] [0, 0, 0]
```

`call_array` takes lists, NumPy arrays and pandas columns and returns the result columns. It
needs NumPy, an optional extra: `pip install "pyrmathsteam[numpy]"`. Without NumPy, `call_array`
raises an `ImportError` that names the extra, and `call_batch` still works.

## One constant input

An input of length 1 is used for every row. Here the temperature is one value and the density is a
column:

```rust
use ricemath_steam::bulk::{call_batch, find};

let id = find("viscosity").unwrap().id;
let rho = [900.0, 950.0, 1000.0];
let mut mu = [0.0; 3];
let mut status = [0; 3];
call_batch(id, &[&rho, &[400.0]], &mut [&mut mu], &mut status).unwrap();
assert_eq!(status, [0, 0, 0]);
```

```python
import array
from pyrmathsteam import call_batch

rho = array.array("d", [900.0, 950.0, 1000.0])
temp = array.array("d", [400.0])
mu = array.array("d", [0.0] * 3)
status = array.array("i", [0] * 3)
call_batch("viscosity", [rho, temp], [mu], status)
print([f"{x:.3e}" for x in mu], list(status))
```

```text
['2.005e-04', '2.252e-04', '2.549e-04'] [0, 0, 0]
```

## Failed rows

A bad row gives NaN and a status that is not 0. The other rows are good.

```rust
use ricemath_steam::bulk::{call_batch, find};

let id = find("saturation_pressure").unwrap().id;
let t = [300.0, -1.0, 700.0, 450.0];
let mut p = [0.0; 4];
let mut status = [0; 4];
call_batch(id, &[&t], &mut [&mut p], &mut status).unwrap();
assert_eq!(status, [0, 1, 2, 0]);
assert!(p[1].is_nan() && p[2].is_nan());
```

```python
import array
from pyrmathsteam import call_batch

t = array.array("d", [300.0, -1.0, 700.0, 450.0])
p = array.array("d", [0.0] * 4)
status = array.array("i", [0] * 4)
call_batch("saturation_pressure", [t], [p], status)
print([round(x, 6) for x in p], list(status))
```

```text
[0.003537, nan, nan, 0.932041] [0, 1, 2, 0]
```

## Chunks of a large file

A file can be too large for the memory. Read it in chunks and make one bulk call for each chunk.
The result of a row does not depend on the chunk size.

```rust
use ricemath_steam::bulk::{call_batch, find};

let id = find("saturation_pressure").unwrap().id;
let t: Vec<f64> = (0..10).map(|i| 280.0 + 10.0 * f64::from(i)).collect();
let mut whole = vec![0.0; 10];
call_batch(id, &[&t], &mut [&mut whole], &mut [0; 10]).unwrap();

let mut joined = Vec::new();
for chunk in t.chunks(4) {
    let mut out = vec![0.0; chunk.len()];
    let mut status = vec![0; chunk.len()];
    call_batch(id, &[chunk], &mut [&mut out], &mut status).unwrap();
    joined.extend(out);
}
assert_eq!(joined, whole);
```

```python
import array
from pyrmathsteam import call_batch

t = array.array("d", [280.0 + 10.0 * i for i in range(10)])
whole = array.array("d", [0.0] * 10)
call_batch("saturation_pressure", [t], [whole], array.array("i", [0] * 10))
joined = array.array("d")
for start in range(0, 10, 4):
    chunk = t[start : start + 4]
    out = array.array("d", [0.0] * len(chunk))
    call_batch("saturation_pressure", [chunk], [out], array.array("i", [0] * len(chunk)))
    joined.extend(out)
print(joined == whole)
```

```text
True
```

## Statistics in the call (Rust)

`call_batch_stats` runs the same rows and records a `BulkStatistics` for each result column that
you name: summary, limits, histogram and group summaries. A column that is `None` in `outputs`
is not stored, and nothing is allocated. `first_row` is the row number of the first row of the
chunk, so the statistics continue over chunks. `merge_statistics` joins two values (chunks or
threads). A failed row is counted and left out. The statistics describe the results of the
formula, not the uncertainty of the inputs. `call_batch` is not changed.

## Threads

The functions have no shared state. Cut the rows into parts and run one call for each part on its
own thread. The Python call lets go of the interpreter lock, so the threads run at the same time.

```rust
use ricemath_steam::bulk::{call_batch, find};

let id = find("saturation_pressure").unwrap().id;
let t: Vec<f64> = (0..8).map(|i| 280.0 + 10.0 * f64::from(i)).collect();
let mut whole = vec![0.0; 8];
call_batch(id, &[&t], &mut [&mut whole], &mut [0; 8]).unwrap();

let mut parts = vec![0.0; 8];
std::thread::scope(|scope| {
    for (inp, out) in t.chunks(2).zip(parts.chunks_mut(2)) {
        scope.spawn(move || {
            let mut status = [0; 2];
            call_batch(id, &[inp], &mut [out], &mut status).unwrap();
        });
    }
});
assert_eq!(parts, whole);
```

```python
import array
from concurrent.futures import ThreadPoolExecutor
from pyrmathsteam import call_batch

t = array.array("d", [280.0 + 10.0 * i for i in range(8)])
whole = array.array("d", [0.0] * 8)
call_batch("saturation_pressure", [t], [whole], array.array("i", [0] * 8))


def part(k):
    out = array.array("d", [0.0] * 2)
    call_batch("saturation_pressure", [t[2 * k : 2 * k + 2]], [out], array.array("i", [0] * 2))
    return out


with ThreadPoolExecutor(max_workers=4) as pool:
    parts = list(pool.map(part, range(4)))
joined = array.array("d")
for x in parts:
    joined.extend(x)
print(joined == whole)
```

```text
True
```

## C

```c
int32_t id = rm_steam_function_id("saturation_pressure"); /* -4 for an unknown name */
const double *inputs[1] = { t };
const size_t input_lens[1] = { n };
double *outputs[1] = { p };
int32_t rc = rm_steam_call_batch(id, n, inputs, input_lens, outputs, status);
/* rc is 0 on success; status[i] is 0 for a good row */
```

The header is `ricemath_steam_bulk.h`. See [docs/c-api.md](../c-api.md).

## R

`steam_bulk(name, ...)` makes one call into the C library for the whole column. It takes numeric
vectors or data frame columns and returns a data frame with one column for each result and a column
`status` (0, 1, 2 or 3, the codes above). A failed row has `NA` in each result column.
`steam_bulk_calls()` counts the calls into the library. A state function names its columns `p`, `t`,
`rho`, `v`, `u`, `h`, `s`, `cp`, `cv`, `w`; a function with one result has the column `value`.

```r
t <- c(300, -1, 700, 450)
out <- steam_bulk("saturation_pressure", t)   # out$value is NA in rows 2 and 3
out$status                                    # 0 1 2 0
steam_bulk("viscosity", df$rho, 400)          # one constant input and one column
```

## MATLAB

`[outs, status] = ricemath_steam_bulk(name, x1, ...)` makes one call into the C library through the MEX
gateway. `outs` is a cell with one column vector for each result; `status` is an `int32` column. An
input of one element is used for every row; other lengths that differ throw
`ricemath:steam:invalid_input` and nothing is written.

```matlab
[outs, status] = ricemath_steam_bulk('saturation_pressure', [300; -1; 700; 450]);
% status is [0; 1; 2; 0]; outs{1}(2) and outs{1}(3) are NaN
```

## Fortran

`steam_bulk(name, inputs, input_lens, outputs, status)` of the module `ricemath_steam` makes one call
into the C library. `inputs(:, i)` is input `i` and `input_lens(i)` its length (the rows, or 1);
`outputs(:, k)` is result `k`; `status` has one code for each row. The result is 0, or -1 (unknown
function), -2 (wrong number of columns) or -3 (a length that is not the rows and not 1).

```fortran
code = steam_bulk("saturation_pressure", t, [4], p, status)
```

## Go

`steamcgo.Bulk(name, columns...)` of the package `ricemath.com/steam/cgo` makes one call into the C
library for the whole column. Each input is a `[]float64` of the rows, or of one value that is used
for every row. It returns `BulkResult`: `Outputs` has one `[]float64` for each result and `Status`
has one `int32` code for each row (the codes above). `BulkCalls()` counts the calls into the C
library. An unknown name, a wrong number of columns or a length that is not the rows and not 1
returns an error and writes nothing. The pure Go package `ricemath.com/steam` has no bulk call.

```go
out, err := steamcgo.Bulk("saturation_pressure", []float64{300, -1, 700, 450})
// err is nil; out.Status is [0 1 2 0]; out.Outputs[0][1] and out.Outputs[0][2] are NaN
mu, err := steamcgo.Bulk("viscosity", rho, []float64{400}) // one constant input and one column
```

## JavaScript

`steam.bulk(name, ...columns)` of the loaded wasm module (`load()` of `wasm/js/steam.js`) makes one
call into the module for the whole `Float64Array`. An input of one element is used for every row.
It returns `{outputs, status}`: `outputs` is an array with one `Float64Array` for each result and
`status` is an `Int32Array` with one code for each row. A call error (unknown name, wrong number of
columns, a length that is not the rows and not 1) throws a `SteamError` with status 100 and writes
nothing. `steam.exports.rm_steam_wasm_calculation_calls()` counts the calculation calls.

```js
const steam = await load();
const {outputs, status} = steam.bulk('saturation_pressure', Float64Array.of(300, -1, 700, 450));
// status is [0, 1, 2, 0]; outputs[0][1] and outputs[0][2] are NaN
```

## Java

`Steam.bulk(name, columns...)` of the package `com.ricemath.steam` makes one call into the C library
(through the foreign function interface) for the whole column. Each input is a `double[]` of the rows,
or of one value that is used for every row. It returns `BulkResult`: `outputs()` has one `double[]` for
each result and `status()` has one `int` code for each row (the codes above). `Steam.bulkCalls()` counts
the calls into the C library. An unknown name, a wrong number of columns or a length that is not the
rows and not 1 throws `IllegalArgumentException` and writes nothing.

```java
BulkResult out = Steam.bulk("saturation_pressure", new double[] {300, -1, 700, 450});
// out.status() is {0, 1, 2, 0}; out.outputs()[0][1] and out.outputs()[0][2] are NaN
BulkResult mu = Steam.bulk("viscosity", rho, new double[] {400}); // one constant input and one column
```

## C#

`Steam.Bulk(name, columns)` of the namespace `RiceMath.Steam` makes one call into the C library for the
whole column. Each input is a `double[]` of the rows, or of one value that is used for every row. It
returns `BulkResult`: `Outputs` has one `double[]` for each result and `Status` has one `int` code for
each row (the codes above). `Steam.BulkCalls` counts the calls into the C library. An unknown name, a
wrong number of columns or a length that is not the rows and not 1 throws `ArgumentException` and
writes nothing.

```csharp
BulkResult output = Steam.Bulk("saturation_pressure", new[] { 300.0, -1.0, 700.0, 450.0 });
// output.Status is { 0, 1, 2, 0 }; output.Outputs[0][1] and output.Outputs[0][2] are NaN
BulkResult mu = Steam.Bulk("viscosity", rho, new[] { 400.0 }); // one constant input and one column
```

## Statistics in the call

The library can record statistics of one result column while it makes the rows: the count of good
rows, the failed rows, the mean, the standard deviation, the smallest and the largest value with
their row, the rows below and at or above each limit, the bins of a histogram and one summary for
each group. A bad row is counted as failed and left out. Nothing is calculated in a Python loop.

- C: `rm_steam_call_batch_stats` has the arguments of `rm_steam_call_batch` and a last pointer to
  an `rm_steam_bulk_stats`, whose first field is its own size. NULL means none, and the call is then
  the call of `rm_steam_call_batch` with the same bits. `outputs[k]` may be NULL: that result is not
  stored. `rm_steam_stats_merge` and `rm_steam_summary_merge` join two structures.
- Python: the keywords `summary=True`, `limits=[...]`, `histogram=(low, high, bins)`, `groups=...`
  and `values=False` of `call_array` and `call_batch`. `call_array` then returns
  `(outputs, status, stats)`; with `values=False` `outputs` is None and no result array is made.
  `stats` has the fields `summary`, `limits`, `histogram`, `groups` and the method `merge`. With no
  such keyword the return value is as before. With no good row the mean, the deviation, the smallest
  and the largest value are None.
- R: `steam_bulk(name, ..., summary = TRUE, limits = , histogram = c(low, high, bins), groups = ,
  values = FALSE)`; the statistics are the attribute `"statistics"` of the data frame (fields
  `summary`, `limits`, `histogram`, `groups`), and `steam_stats_merge(a, b)` joins two of them.
- MATLAB: `[outs, status, stats] = ricemath_steam_bulk(name, x, 'Summary', true, 'Limits', ...,
  'Histogram', [low high bins], 'Groups', ids, 'Values', false)`; `stats` has the fields `summary`,
  `limits`, `histogram`, `groups`, and `ricemath_steam_stats_merge(a, b)` joins two of them.
- C#: `Steam.Bulk(name, columns, summary: true, limits: ..., histogram: (low, high, bins),
  groups: ..., values: false)`; `BulkResult.Statistics` has `Summary`, `Limits`, `Histogram`,
  `Groups` and the method `Merge`.
- JavaScript (wasm): `steam.bulk(name, ...columns, {summary: true, limits: [...], histogram: [low, high,
  bins], groups: [...], values: false, column, firstRow})`; the options are an object after the
  columns, and `result.statistics` has the fields `summary`, `limits`, `histogram`, `groups` and the
  method `merge` (`steam.statsMerge(a, b)` is the same function). An unknown key in the options
  object throws a `SteamError` of kind `bad_call` (the other languages refuse an unknown option as
  well: an unused argument in R and Python, an unknown name in MATLAB and C#).
- Fortran: `steam_bulk(name, inputs, input_lens, outputs, status, summary=.true., limits=lim,
  histogram=[low, high, bins], groups=ids, values=.false., stats=st)`; `st` is a `steam_statistics`
  with the fields `summary`, `limits`, `below`, `at_or_above`, `bin_counts`, `groups`, and
  `steam_stats_merge(a, b)` joins two of them. Statistics asked for with no `stats` argument give -4.
- Go: the second function `steamcgo.BulkStats(name, steamcgo.StatsOptions{Summary: true, Limits: ...,
  Histogram: &steamcgo.HistogramSpec{Low, High, Bins}, Groups: ids, NoValues: true, Column, FirstRow},
  columns...)`; `steamcgo.Bulk` does not change. The result has the fields of `Bulk` and `Stats` with
  `Summary`, `Limits`, `Histogram` and `Groups`, and `steamcgo.StatsMerge(a, b)` joins two of them.
- Java: the second method `Steam.bulkStats(name, BulkStatistics.Options.none().withSummary()
  .withLimits(...).withHistogram(low, high, bins).withGroups(ids).withValues(false), columns...)`;
  `Steam.bulk` does not change. `BulkStatsResult.statistics()` has `summary`, `limits`, `histogram`
  and `groups`, and the method `merge` joins two of them.

Go and Java have no optional or named parameters, so each has a second function that takes an options
value. In these seven languages a call with none of these options works as before. In R, MATLAB, C#,
JavaScript, Fortran, Go and Java the library makes every statistic in the one call; the language only copies
the result.

The running mean and variance use the update of Welford (1962) and the merge of Chan, Golub and
LeVeque (1983); see `spec/bulk_statistics_bindings.yml`.

Three plain statements hold for all the statistics:

- The statistics describe the results of the formula, not the uncertainty of the inputs. For the
  uncertainty of the inputs see [numbers with an uncertainty](numbers-with-an-uncertainty.md).
- A failed row is counted and left out. It is in `failed`, and not in the mean, the deviation, the
  limits or the histogram.
- A percentile from a histogram is a range between two bin edges, not one exact number.

### Example: the statistics only, in chunks

With a very large table you may want only the answer about the results, for example the
saturation pressure of a plant log. `values=False` makes no result array. `first_row` is the
row number of the first row of a chunk, so the row of the largest value is the row in the whole
file. The summary of the chunks, joined with `merge`, equals one pass over the stored results.

```python
import numpy
from pyrmathsteam import call_array

t = numpy.array([300.0, 400.0, -1.0, 500.0, 450.0, 350.0])
out, status = call_array("saturation_pressure", [t])
good = out[0][status == 0]
a = call_array("saturation_pressure", [t[:3]], summary=True, values=False, first_row=0)[2]
b = call_array("saturation_pressure", [t[3:]], summary=True, values=False, first_row=3)[2]
s = a.merge(b).summary
print(s.count, s.failed, s.max[0], s.max[1] == good.max())
print(abs(s.mean - good.mean()) < 1e-12, abs(s.std_dev - good.std(ddof=1)) < 1e-12)
```

```text
5 1 3 True
True True
```

## Speed

See [docs/benchmarks.md](../benchmarks.md) for the measured time of the loop and of the bulk call, and
`docs/bulk-facts.json` for the same numbers in one file.
