# X54: dielectric constant and refractive index (expansion record)

Task STEAM-X54-DIELECTRIC-CONSTANT-REFRACTI-RS. This record answers step 1 of the task: search `src/`
for each named function, build only what is missing, and if a recorded decision or licence forbids it, say so
with the evidence here. No code, test, spec or fixture was changed by this task.

## Functions named in the task text

| Function named | Status at head | Evidence |
|---|---|---|
| dielectric constant of water and steam | left out (not built) | see reasons below |
| refractive index of water and steam | left out (not built) | see reasons below |

The task text also names "IAPWS-08 seawater (THERMO-6 `ricemath-teos10`)". That item is not one of the two
functions above. It is a separate row for another crate and is not built here.

## Search of the head

- `grep -rniE "dielectric|refractive|permittiv|refract" src/ tests/ docs/` finds no public function. The
  only hits in `src/` and `tests/` are none; the hits are in `docs/sverif/` (the validation record of D1.11,
  which lists these items as not implemented) and in `docs/sverif/expansion.md` (row 12, "no draft; decide:
  owner crate").
- `PLAN.md` lines 188 to 192 ("Later, not in 0.1") name both items. `PLAN.md` line 192 also names the
  seawater item.

## Reasons they are left out

1. **Recorded scope decision.** `PLAN.md` "Later, not in 0.1" lists "dielectric constant and refractive
   index" as later work. The scope decisions of `PLAN.md` are owner decisions. The task text says that when
   a recorded decision forbids a function, the record is written and nothing else changes.
2. **No source is available to this run.** Both functions are in the IAPWS releases R8-97 (dielectric
   constant) and R9-97 (refractive index). Neither release is in `PROVENANCE.md`. Under `AGENTS.md` section 1
   a source must be added to `PROVENANCE.md` with a licence check before any agent reads it, and under
   section 2 coefficients may be copied only from a stub doc of the module. No stub doc exists for these
   functions, and this run is offline. Coefficients typed from memory would break the fixture and citation
   rules, so no formula or coefficient is written here.
3. **No independent reference values.** The task asks for reference values from mpmath or a published table,
   each with its source. No such table is in `tests/data/` or `tests/fixtures/`, and the fixture rule forbids
   typing fixture values by hand.

## What is needed to build them later

- An owner decision that moves the two items from "Later" into release scope (`PLAN.md`), and the same
  decision for the seawater item (`docs/sverif/expansion.md` row 12 asks for an owner-crate decision).
- Rows in `PROVENANCE.md` for IAPWS R8-97 and R9-97, with the licence check and the read state.
- A stub doc per function that gives the signatures, the input rules, the method and the coefficients, from
  which the coefficients are copied.
- Oracle definitions in `tools/oracle/formulas.py` and generated fixtures (`tools/oracle/gen_fixtures.py`).

If the owner approves, each function becomes its own row (one module, test and spec file each). If two
published methods differ, each gets its own name with the method abbreviation, as the task text asks.

## Public API change

None. This record adds no public function, changes no `src/`, `tests/`, `spec/` or `tools/` file.

For the C ABI (capi/) and the wasm/JavaScript/TypeScript exports of this part: no function is listed as built in this record, so none is exported and this task adds no binding.

Python (ctypes and pyo3): no function is listed as built in this record, so this part adds no Python binding.

Python (ctypes and pyo3): no function is listed as built in this record, so this part adds no Python binding.

For the Ada and Perl bindings of this part (task STEAM-X54-DIELECTRIC-CONSTANT-REFRACTI-ADAPL): no function is listed as built in this record, so no Ada or Perl binding is added.

For MATLAB/Octave and Office.js (Excel) support of this part: no function is listed as built in this record, so no MATLAB/Octave or Office.js binding is added.

Go (go/): no function of this part is built, so no Go binding is added; the Go port is not started for dielectric constant or refractive index.
