# X53: region 2 metastable vapor (not built)

Status: left out. No function was added. Nothing outside this file changed.

## Functions named by the request

| Function | Status | Reason and evidence |
|---|---|---|
| Metastable-vapor equation of region 2 (IF97 region 2 extended to metastable states) | left out | Recorded decision. `PLAN.md` line 52 (scope cut 5): "The metastable-vapor equation of region 2 is not in 0.1." `PLAN.md` line 191 repeats it in the later-work list. |

No public function of the crate implements a metastable-vapor equation. The only
`pub fn` in `src/region2.rs` is `region2` (line 208), the stable vapor state of IF97 region 2.

## Other related items found by search

- `src/region1.rs:72` and `src/region1.rs:78` mention metastable liquid only in the doc text of
  `region1`. They describe the behaviour of the stable liquid equation slightly below saturation. They
  are not a metastable-vapor equation.
- `docs/sverif/expansion.md` row 10 and `docs/sverif/dod.md` D1.11 record the same cut.

## Why nothing was built

The request's step 1 says to write the evidence and change nothing else when a recorded decision forbids
a function. `PLAN.md` scope cut 5 is that decision. The owner can lift it by changing `PLAN.md`; a later
task would then need a source for the equation (IAPWS R7-97(2012) is named in `docs/sverif/expansion.md`
row 10, but its text was not read for this task, so no coefficient or equation number is written here).

## Public functions

None added. Signatures for a future task: none defined yet.

Nothing is built for this part (x53 region 2 metastable vapor): no C ABI or wasm/TypeScript export was added, because no public function of this part exists.

Go (go/): no X53 region 2 metastable-vapor function is built, so no Go port was added for this part.

Nothing is built for this part (x53 region 2 metastable vapor): no Python (ctypes or pyo3) binding was added, because no public function of this part exists.

Nothing is built for this part (x53 region 2 metastable vapor): no Ada port or Perl binding was added, because no public function of this part exists.

Nothing is built for this part (x53 region 2 metastable vapor) in MATLAB/Octave, Office.js or Excel XLL either: no MATLAB, Office.js or XLL function was added, because no public function of this part exists.
