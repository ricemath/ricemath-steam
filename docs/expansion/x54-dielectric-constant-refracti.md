# X54: dielectric constant and refractive index (expansion record)

Task STEAM-DIELECTRIC-REFRACTIVE-FUNCTIONS-RS. Both functions are now built from the IAPWS releases
in `docs/sources/` (read directly; see `PROVENANCE.md`). The earlier record said they were left out;
that is no longer true.

| Function | Status at head | Module | Test |
|---|---|---|---|
| `dielectric_constant(t, rho)` | built | `src/dielectric.rs` | `tests/dielectric.rs` |
| `refractive_index(t, rho, wavelength)` | built | `src/refractive.rs` | `tests/refractive.rs` |

## Ranges

- Dielectric constant (IAPWS R8-97): 238 K to 873 K; density 0 to 1300 kg/m^3 (a crate bound that
  covers the 1000 MPa range of the release). Outside it the function returns `Error::OutOfRange`.
- Refractive index (IAPWS R9-97): -12 C to 500 C (261.15 K to 773.15 K), 0 to 1060 kg/m^3,
  0.2 um to 1.1 um. Outside it the function returns `Error::OutOfRange`.

Both take density, not pressure, because the releases name IAPWS-95 for the pressure to density
step. Use `state_pt` (IF97) for the density; the result then differs a little from the release
check values (the refractive test bound is 2e-5 for this reason).

## Still open

- Spec files: drafts are in `docs/spec-drafts/`. `tools/check_specs.py` lists the function modules in
  `MODULES`, and a function row may not edit `tools/`.
- Oracle data (route O, mpmath) needs a generator in `tools/oracle`; a function row may not edit it.
- `README.md` and `docs/pages/functions.md` document both Rust functions. C, Java, MATLAB, Octave and the Excel XLL now expose both functions with the binding precisions listed below. Native Go exposes them too (see below). Ada and WebAssembly
  remain separate work.

Binding precision: C and Java provide double and float; MATLAB and Octave provide double and single; the Excel XLL provides double only.

Native Go now exposes the functions in this note; see `go/README.md` and `go/additions_test.go`. Ada and WebAssembly additions remain pending.

Python, Perl and R now expose both functions, `thermal_conductivity_rho_t` and `region2_metastable` too (double and single precision).

COBOL reaches all four functions (`thermal_conductivity_rho_t`, `region2_metastable`, dielectric constant, refractive index) by `CALL STATIC` of the C library; see `cobol/README.md` and `cobol/tests/run_four.sh`.
