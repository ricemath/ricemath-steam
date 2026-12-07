# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| IAPWS R7-97(2012), IAPWS-IF97 | 2012 revision | free document (IAPWS) | yes | the equations, coefficients and verification values; recalled by the seed author, not read (`read: none`) |
| IAPWS R12-08, viscosity | 2008 | free document (IAPWS) | yes | the industrial viscosity; recalled, not read |
| IAPWS R15-11, thermal conductivity | 2011 | free document (IAPWS) | yes | lambda0 and lambda1; recalled, not read |
| IAPWS R1-76(2014), surface tension | 2014 | free document (IAPWS) | yes | the surface tension; recalled, not read |
| mpmath | 1.4.1 (tests/data), 1.3.0 (tests/fixtures) | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 (tests/data), 2.3.5 (tests/fixtures) | BSD-3-Clause | documentation | the float mirror of the methods in the generator (tolerance factors) |
| iapws (Python) | any | GPL-3 | no | not read, not run, not installed |
| CoolProp, seuif97, if97, pyXSteam | any | various | no | not read, not run, not installed |

Values: tests/data/*.tsv were made with mpmath 1.4.1 and numpy 2.5.5 (Python 3.14.4) in the oracle environment of
the owner. tests/fixtures/values.tsv and values_f32.tsv were made by tools/oracle/gen_fixtures.py with mpmath 1.3.0
and numpy 2.3.5 (Python 3.14.4); the owner keeps these values. The header line of each file names its versions. The generator
computes every reference value from the equations; no value of another library is in the fixtures.

The Rust code is written new from the equations: the Gibbs and Helmholtz forms of IF97, the thermodynamic
relations of the properties, the saturation equation, and the transport and surface equations of the
stub docs. No upstream code is ported.

Statement: the authors did not read, translate or run the source or tests of any steam property library
(GPL or other) while writing this repository, and did not read the IAPWS releases in the seed session.
Nothing was downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.
