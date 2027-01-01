# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| IAPWS R7-97(2012), IAPWS-IF97 | 2012 revision | free document (IAPWS) | yes | the equations, coefficients and verification values; recalled by the seed author, not read (`read: none`) |
| IAPWS R12-08, viscosity | 2008 | free document (IAPWS) | yes | the industrial viscosity; recalled, not read |
| IAPWS R15-11, thermal conductivity | 2011 | free document (IAPWS) | yes | lambda0 and lambda1; recalled, not read |
| IAPWS R1-76(2014), surface tension | 2014 | free document (IAPWS) | yes | the surface tension; recalled, not read |
| IAPWS R15-11, Release on the IAPWS Formulation 2011 for the Thermal Conductivity of Ordinary Water Substance; https://iapws.org/documents/release/ThCond.download; fetched 2026-12-22; sha256 `08e0e6114fa2a4d66dd642b3c127acea541c5b09d73abc4a8c5260c2bbeb2f78`; file `docs/sources/iapws-thcond.pdf` (not in the published packages) | 2011 | first page: publication in whole or in part is allowed when attribution is given to IAPWS | yes | Eq. 15, 18 to 26, Tables 3 and 6 (critical enhancement), Tables 7 to 9 (verification); `read: direct` |
| mpmath | 1.4.1 (tests/data), 1.3.0 (tests/fixtures) | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 (tests/data), 2.3.5 (tests/fixtures) | BSD-3-Clause | documentation | the float mirror of the methods in the generator (tolerance factors) |
| iapws (Python) | any | GPL-3 | no | not read, not run, not installed |
| CoolProp, seuif97, if97, pyXSteam | any | various | no | not read, not run, not installed |
| IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 | 2012 revision; supplied PDF SHA-256 c92f887e989cbf074af1fa982083dc54195d57691eab4fbc950ef6098d4cf1f4 | Cover permits publication in whole or part with attribution to IAPWS | yes | Direct read of cover and verification tables 5, 15, 33 and 42; independent route T for regions 1, 2, 3 and 5; numerical rows extracted by tools/oracle/gen_release_tables.py, not recalled and not calculated by the core or oracle |
| rust-lang/libm | 0.2.16, locally cached dependency | MIT (LICENSE.txt checked) | yes | exp and pow evaluation for Go transport bit agreement with the Rust dependency; no thermodynamic code |

Earlier values: tests/data/*.tsv were made with mpmath 1.4.1 and numpy 2.5.5 (Python 3.14.4) in the oracle environment of
the owner. tests/fixtures/values.tsv and values_f32.tsv were made by tools/oracle/gen_fixtures.py with mpmath 1.3.0
and numpy 2.3.5 (Python 3.14.4); the owner keeps these values. The header line of each file names its versions. The generator
computes every reference value from the equations; no value of another library is in the fixtures.

The Rust code is written new from the equations: the Gibbs and Helmholtz forms of IF97, the thermodynamic
relations of the properties, the saturation equation, and the transport and surface equations of the
stub docs. No upstream code is ported.

Seed statement: the authors did not read, translate or run the source or tests of any steam property library
(GPL or other) while writing this repository, and did not read the IAPWS releases in the seed session.
Nothing was downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.

## Citations

The seed read state of each release. `none` means that the release document was not read in the seed session. The seed values were recalled and checked against each other. Direct reads for later additions are recorded below.

| Source | Quantity or method | Read | Locator |
|---|---|---|---|
| IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam | IAPWS-IF97 thermodynamic properties, saturation and B23 | `none` | `missing` |
| IAPWS R12-08, Release on the IAPWS Formulation 2008 for the Viscosity of Ordinary Water Substance | Industrial dynamic viscosity | `none` | `missing` |
| IAPWS R15-11, Release on the IAPWS Formulation 2011 for the Thermal Conductivity of Ordinary Water Substance | Background thermal conductivity | `none` | `missing` |
| IAPWS R1-76(2014), Revised Release on Surface Tension of Ordinary Water Substance | Water–vapor surface tension | `none` | `missing` |
| IAPWS R15-11 (docs/sources/iapws-thcond.pdf) | Critical enhancement lambda2: Eq. 15, 18 to 26, Table 3, Table 6; checks Tables 7 to 9 | `direct` | Eq. (15), (18) to (26), Tables 3, 6, 7, 8, 9 |
| IAPWS R8-97 (docs/sources/iapws-r8-97-dielectric.pdf) | Static dielectric constant: Eq. 3, 4, 5, 7, Tables 1, 2, 4 | `direct` | Eq. (3), (4), (5), (7), Tables 1, 2, 4 |
| IAPWS R9-97 (docs/sources/iapws-r9-97-refractive.pdf) | Refractive index: Eq. 1, Table 1, section 4, Table 3 | `direct` | Eq. (1), Table 1, section 4, Table 3 |

The NOTICE file also records mpmath and numpy (BSD-3-Clause), which the test generator uses, and `libm` (MIT OR Apache-2.0), the Rust dependency.
| https://iapws.org/documents/release/Dielec.download | 2026-12-22 | 7bdbfca0c607f1ccab17ef02feae91aece85fe100aefcec554d5669f17613c12 | docs/sources/iapws-r8-97-dielectric.pdf |
| https://iapws.org/documents/release/rindex.download | 2026-12-22 | ef7c8107d200f250b6db1802b3b5ea994526e5b875ac5cb2c72ec78bc9a06ba3 | docs/sources/iapws-r9-97-refractive.pdf |
| https://iapws.org/documents/release/IF97-Rev.download | 2026-12-22 | c92f887e989cbf074af1fa982083dc54195d57691eab4fbc950ef6098d4cf1f4 | docs/sources/iapws-if97-rev.pdf |

## Directly read release for metastable vapor

| Title | Address | Read date | SHA256 | Terms | Use |
|---|---|---|---|---|---|
| IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic Properties of Water and Steam | https://iapws.org/documents/release/IF97-Rev.download | 2026-12-22 | c92f887e989cbf074af1fa982083dc54195d57691eab4fbc950ef6098d4cf1f4 | Cover permits publication in whole or part with attribution to the International Association for the Properties of Water and Steam | Metastable vapor: equations (18), (19); table 10 including footnote; tables 12, 16, 17, 18; section 6.2 range; equations (1), (9). `read: direct`. Local file: docs/sources/iapws-if97-rev.pdf; excluded by Cargo.toml's package include list. |

The metastable-vapor files `tests/data/region2_metastable.tsv` and
`tests/data/region2_metastable_f32.tsv` were generated independently with mpmath 1.3.0
and numpy 2.3.5; their headers record the actual Python version and generation date.
| https://iapws.org/technical-guidance/release/Ionization | 2026-12-25 | 8946792e8b101893b0411b5e3d27c793df78370fb9ff7c5e3a7ac9ba8e0145cd | not kept: docs/sources/iapws-r11-24-ionization-constant.pdf |
| https://iapws.org/technical-guidance/release/Ionization.download | 2026-12-25 | 7e0dc09f7ed9e1927c904d44644a9f6664440d0e5e1f58799e683bcb341a278c | docs/sources/iapws-r11-24-ionization-constant-release.pdf |

KEEP, IAPWS R8-97 (docs/sources/iapws-r8-97-dielectric.pdf): page 1 reads "©1997 International Association for the Properties of Water and Steam. Publication in whole or in part is allowed in all countries provided that attribution is given to the International Association for the Properties of Water and Steam." Attribution: International Association for the Properties of Water and Steam (IAPWS), Release on the Static Dielectric Constant of Ordinary Water Substance (R8-97), 1997; the file is byte-identical (sha256 7bdbfca0c607f1ccab17ef02feae91aece85fe100aefcec554d5669f17613c12) to https://iapws.org/technical-guidance/release/Dielec.download.
IAPWS releases: publication in whole or in part is allowed in all countries provided that attribution is given to the International Association for the Properties of Water and Steam.

## Places read in IAPWS releases (2026-12-26)

The run read the working copies below (not in the commit of a package; the files in `docs/sources/` are excluded from the packages) and wrote the equation, table and page of each place in `docs/bibliography/functions.toml` with `read = "direct"`. No place is written from memory. The constants of `src/b23.rs`, `src/region1.rs`, `src/region2.rs`, `src/region3.rs`, `src/region4.rs`, `src/region5.rs`, `src/conductivity.rs` and `src/ionization.rs` were compared by digit string with the tables of the releases: no difference found, so no `differs` field is written. No formula or constant is changed.

| Title | Address | Read date | SHA256 | Use |
|---|---|---|---|---|
| IAPWS R7-97(2012), Revised Release on the IAPWS Industrial Formulation 1997 | https://iapws.org/documents/release/IF97-Rev.download | 2026-12-26 | c92f887e989cbf074af1fa982083dc54195d57691eab4fbc950ef6098d4cf1f4 | Section 2, Fig. 1; section 4 Eqs. (5), (6), Table 1; section 5.1 Eq. (7), Tables 2, 3; section 6.1 Eqs. (15) to (17), Tables 10 to 12; section 7 Eq. (28), Tables 30, 31; section 8 Eqs. (29) to (31), Table 34; section 9 Eqs. (32) to (34), Tables 37, 38. `read: direct` |
| IAPWS R15-11, Thermal Conductivity | https://iapws.org/documents/release/ThCond.download | 2026-12-26 | 08e0e6114fa2a4d66dd642b3c127acea541c5b09d73abc4a8c5260c2bbeb2f78 | Section 2.6 Eqs. (15) to (17), Tables 1, 2 (background lambda0, lambda1). `read: direct` |
| IAPWS R11-24, Revised Release on the Ionization Constant of H2O | https://iapws.org/technical-guidance/release/Ionization.download | 2026-12-26 | 7e0dc09f7ed9e1927c904d44644a9f6664440d0e5e1f58799e683bcb341a278c | Section 3 Eqs. (2) to (4), Table 1, Table 2. `read: direct` |

Gaps kept: `thermal_coefficients_pt` and `region5_thermal_coefficients` (the release has the Gibbs derivatives but no formula for alpha, kappa or the Joule-Thomson coefficient); the other release-based entries of surface tension and viscosity (R1-76, R12-08, not given to this run).
