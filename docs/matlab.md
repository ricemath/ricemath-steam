# MATLAB and Octave functions

## Status

`ricemath.steam` calls the Rust C library through one MEX gateway. The functions and the
Octave package are not published. No File Exchange upload has been made.

## Build with Octave

Install Octave 8 or later, its development tools (`mkoctfile`), Cargo, Python 3 (for the
package function index), and a C compiler. From the repository root on Linux, the gate uses:

```sh
nice -n 10 cargo build --offline --locked --release -j 2 -p ricemath-steam-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_steam_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_steam_mex.mex
```

In Octave, from the repository root, use the build directly:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
water = ricemath.steam.region1(3, 300);
```

To build and install a local Octave package instead:

```matlab
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd(), 'target', 'matlab', 'ricemath_steam_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-steam');
water = ricemath.steam.region1(3, 300);
```

`build_pkg(out_dir, mex_file)` returns `out_dir/ricemath-steam-<version>.tar.gz` as an
absolute path. It stages below `out_dir`, removes staging on exit, and rejects an output
directory inside the checkout before creating it. The archive includes `matlab/src`, the
generated `+ricemath` namespace, the prebuilt MEX binary, `DESCRIPTION`, an `INDEX` from
`python3 -I tools/matlab/gen_mex.py --list`, and both licence files (MIT also as `COPYING`).
The version must equal `Cargo.toml`. The archive is specific to the Octave ABI, operating
system and architecture used to build the MEX file. Rebuild it for a different target.
`pkg uninstall -local ricemath-steam` removes the installed package.

## Build with MATLAB

Build the release C library as above. On Linux, in MATLAB from the repository root:

```matlab
mex('-R2018a', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', '-Imatlab/src', ...
    '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_steam_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_steam_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Create `target/matlab` first. Other platforms need their compiler's link options and library
filenames. MATLAB is not run by the gate: no MATLAB licence is available. `checkcode` in
MATLAB is an owner step (D54). Octave's package archive is for Octave; MATLAB uses `addpath`.

## API

Every function uses the namespace `ricemath.steam`. The table shows double C exports;
each numeric export also has an `_f32` variant selected when **any** argument is `single`.
Inputs must be real `double` or `single` arrays. Scalars broadcast; all nonscalar inputs
must have exactly the same shape. Outputs retain that shape and precision. Mixed inputs
are rounded to single before calling the `_f32` export. Empty arrays give empty outputs.

Units: `p` MPa, `t` K, `rho` kg/m³, `h` and `u` kJ/kg, `s` kJ/(kg K), `x` dimensionless.
A **State** is one struct containing arrays `p, t, rho, v, u, h, s, cp, cv, w`, with `v`
in m³/kg, `cp` and `cv` in kJ/(kg K), and `w` in m/s. **Coefficients** are ordered
`[alpha, kappa, mu]` in 1/K, 1/MPa, K/MPa. **Wet** values are `[v, u, h, s]` in those
units. For scalar inputs these tuples are row vectors; for arrays a final dimension of
3 or 4 holds the components. Region codes are numeric 1, 2, 3 or 5 in the chosen precision.
Ranges and physical limits follow the Rust functions; see the [C API](c-api.md).

| C export | MATLAB call | Arguments | Result fields or units |
|---|---|---|---|
| `rm_steam_b23_pressure` | `ricemath.steam.b23_pressure(t)` | `t` | MPa |
| `rm_steam_b23_temperature` | `ricemath.steam.b23_temperature(p)` | `p` | K |
| `rm_steam_quality_ph` | `ricemath.steam.quality_ph(p, h)` | `p, h` | vapor mass fraction |
| `rm_steam_quality_ps` | `ricemath.steam.quality_ps(p, s)` | `p, s` | vapor mass fraction |
| `rm_steam_region1` | `ricemath.steam.region1(p, t)` | `p, t` | State |
| `rm_steam_region2` | `ricemath.steam.region2(p, t)` | `p, t` | State |
| `rm_steam_region3` | `ricemath.steam.region3(rho, t)` | `rho, t` | State |
| `rm_steam_region3_pt` | `ricemath.steam.region3_pt(p, t)` | `p, t` | State |
| `rm_steam_region5` | `ricemath.steam.region5(p, t)` | `p, t` | State |
| `rm_steam_region5_ph` | `ricemath.steam.region5_ph(p, h)` | `p, h` | State |
| `rm_steam_region5_ps` | `ricemath.steam.region5_ps(p, s)` | `p, s` | State |
| `rm_steam_region5_thermal_coefficients` | `ricemath.steam.region5_thermal_coefficients(p, t)` | `p, t` | Coefficients |
| `rm_steam_region_of` | `ricemath.steam.region_of(p, t)` | `p, t` | region code |
| `rm_steam_saturated_liquid` | `ricemath.steam.saturated_liquid(t)` | `t` | State |
| `rm_steam_saturated_liquid_region3` | `ricemath.steam.saturated_liquid_region3(t)` | `t` | State |
| `rm_steam_saturated_vapor` | `ricemath.steam.saturated_vapor(t)` | `t` | State |
| `rm_steam_saturated_vapor_region3` | `ricemath.steam.saturated_vapor_region3(t)` | `t` | State |
| `rm_steam_saturation_pressure` | `ricemath.steam.saturation_pressure(t)` | `t` | MPa |
| `rm_steam_saturation_pressure_slope` | `ricemath.steam.saturation_pressure_slope(t)` | `t` | MPa/K |
| `rm_steam_saturation_temperature` | `ricemath.steam.saturation_temperature(p)` | `p` | K |
| `rm_steam_saturation_temperature_slope` | `ricemath.steam.saturation_temperature_slope(p)` | `p` | K/MPa |
| `rm_steam_state_ph` | `ricemath.steam.state_ph(p, h)` | `p, h` | State |
| `rm_steam_state_ps` | `ricemath.steam.state_ps(p, s)` | `p, s` | State |
| `rm_steam_state_pt` | `ricemath.steam.state_pt(p, t)` | `p, t` | State |
| `rm_steam_surface_tension` | `ricemath.steam.surface_tension(t)` | `t` | N/m |
| `rm_steam_thermal_coefficients_pt` | `ricemath.steam.thermal_coefficients_pt(p, t)` | `p, t` | Coefficients |
| `rm_steam_thermal_conductivity_background` | `ricemath.steam.thermal_conductivity_background(rho, t)` | `rho, t` | W/(m K) |
| `rm_steam_vaporization_enthalpy` | `ricemath.steam.vaporization_enthalpy(t)` | `t` | kJ/kg |
| `rm_steam_version` | `ricemath.steam.version()` | none | version text |
| `rm_steam_viscosity` | `ricemath.steam.viscosity(rho, t)` | `rho, t` | Pa s |
| `rm_steam_wet_properties_px` | `ricemath.steam.wet_properties_px(p, x)` | `p, x` | Wet |

`rm_steam_error_kind` and `rm_steam_error_kind_name` are used internally to report errors;
they have no separate MATLAB wrapper. `ricemath_steam_mex('functions')` lists the bound
numeric functions. `version()` returns the native library version without numeric inputs.

Use `r = ricemath.steam.region1(p, t)` to throw on a C error, or `[r, err] =
ricemath.steam.region1(p, t)` to receive it: success gives `err = []`, failure gives
`r = []` for the entire call, including arrays with a failing element. The error struct
contains `status` (full C code), `kind_name`, `code`, `set`, `field`, `reason`, and `message`.
Optional `expected`, `found`, `index`, `expected_value`, and `found_value` fields are present
only when the corresponding C detail bit is set; present steam errors set none of them.
The full code is `kind + 256 * (position + 1)`, with a zero-based C argument position;
`field` names the core argument. An unnamed error has the kind alone.

Thrown C errors use `ricemath:steam:<kind_name>`: `invalid_input`, `out_of_range`,
`no_value`, `null_pointer`, `panic`, or `unknown_error`. Structural argument errors
(wrong type, shape, count, complex input) always throw `ricemath:steam:invalid_input`,
even in the two-output form. Messages contain the core argument and reason where available.

## Bits

The gateway contains no thermodynamic equations. The Rust core computes in f64 for both
types and rounds once to f32 for single outputs. Matching input bits, precision and native
library build give the same output bits as Rust and C. Single and double results need
not equal each other. `test_replay.m` compares every fixture result, code and detail field
with Rust-generated result lines, including arrays and both precisions.

## Lint and tests

`tools/gate.sh` checks generated wrappers with `python3 -I tools/matlab/gen_mex.py --check`;
never edit `matlab/generated/` by hand. It runs `mh_style matlab`, `mh_lint matlab`, and
`mh_metric --ci matlab` (MISS_HIT), and gateway C checks with GCC, clang-tidy and cppcheck
when installed. MATLAB lint exceptions use only
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

The gate builds the MEX file and generates the native replay inputs with:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-steam-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_STEAM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs the `%!test` blocks in every `test_*.m` file. `test_docs.m`
compares the script and its captured output with this document and checks API coverage;
output mismatches name the line. `test_pkg.m` builds, installs, loads, calls and uninstalls
the package in a temporary prefix with a temporary package list, then restores the path
and removes its folders with `onCleanup`. Tests run in under one minute. The gate skips
Octave execution when Octave or `mkoctfile` is missing, and skips missing optional linters.

## Example

Run `matlab/examples/example.m` after the direct-build `addpath` setup above. Numeric text
uses `%.12g`, including one single-precision call and a two-output error.

```matlab
% Typical water and steam calculations; pressure in MPa and temperature in K.
% Copyright (c) 2026 Kevin J. Rice
water = ricemath.steam.state_pt(3, 300);
fprintf('state_pt(3, 300): h %.12g kJ/kg\n', water.h);
pressure = ricemath.steam.saturation_pressure(373.15);
fprintf('saturation_pressure(373.15): %.12g MPa\n', pressure);
mu = ricemath.steam.viscosity(1000, 300);
fprintf('viscosity(1000, 300): %.12g Pa s\n', mu);
sigma = ricemath.steam.surface_tension(single(300));
fprintf('surface_tension(single(300)): %.12g N/m\n', sigma);
[unused, err] = ricemath.steam.region1(-1, 300);
fprintf('region1(-1, 300): status %.12g kind %s field %s\n', ...
        err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
state_pt(3, 300): h 115.331273021 kJ/kg
saturation_pressure(373.15): 0.101417977921 MPa
viscosity(1000, 300): 0.00085313145248 Pa s
surface_tension(single(300)): 0.071685962379 N/m
region1(-1, 300): status 257 kind invalid_input field p
```
