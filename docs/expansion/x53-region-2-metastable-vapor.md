# X53: region 2 metastable vapor

Implemented in Rust as a separate explicit equation choice:

```text
pub fn region2_metastable<T: Float>(p: T, t: T) -> Result<State<T>, Error>
```

Available at the crate root and in `ricemath_steam::region2_metastable`.
The arguments are pressure in MPa and temperature in K; the result has every
`State` field with the same units as `region2`. Both f32 and f64 compute in f64
and round once. The function allocates nothing and supports no_std.

Range: 0.000611657 to 10 MPa, inclusive. At each pressure the temperature is
between the 5% equilibrium moisture line and saturation, inclusive. The lower
line solves h = hg - 0.05 (hg - hf), using equilibrium enthalpies at that pressure.
This can include temperatures below 273.16 K. Temperature bounds round to the
argument type. InvalidInput, OutOfRange and NoValue follow the existing error API;
arguments are checked in signature order.

Source: IAPWS R7-97(2012), International Association for the Properties of Water
and Steam; section 6.2, equations (18), (19), table 10 including footnote, tables
12, 16, 17 and 18, equations (1), (9). Read directly from the supplied PDF;
PROVENANCE.md records its hash and cover terms. Cargo.toml's package include list
excludes docs/sources/. No source text or coefficient of an existing module changed.

Validation: tests/region2_metastable.rs checks independent generated O/S values
for both float types, all 18 verification values in table 18, physical identities,
input errors and both temperature boundaries. tools/oracle/gen_region2_metastable.py
uses mpmath analytic derivatives at 60 digits and numerical derivatives at 100
digits; its float mirror sets the tolerances independently of the crate.
The original tests/fixtures files and oracle sources remain unchanged. Existing
stable region 2 fixtures are replayed through tests/common as a regression check.

Nothing from the requested Rust equation is left out. Automatic equilibrium region
selection still uses the existing equations. C, Java, MATLAB, Octave and the Excel XLL now expose this function with the binding precisions listed below. WebAssembly, Go,
Python, Ada, Perl, MATLAB/Octave, Office.js, R and Excel XLL bindings are separate
work and can use the signature above. The existing validation report
continues to cover its original functions; the new function has separate fixtures
and tests as named above.

Binding precision: C and Java provide double and float; MATLAB and Octave provide double and single; the Excel XLL provides double only.

Native Go now exposes the functions in this note; see `go/README.md` and `go/additions_test.go`. Ada and WebAssembly additions remain pending.
