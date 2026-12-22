# ricemath.steam, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md <<cut 1493 chars by kit>>

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that  <<cut 368 chars by kit>>

This page is for the MATLAB and Octave package `ricemath.steam`. It lists every function with its call, inputs, result, errors and an example.

## Install

The package is in this repository. It is not in a package registry, and it has no File Exchange upload. You build it from a checkout of the repository.

- **Supported:** Octave 8 or later on Linux (the checks run there), or MATLAB on Linux with a C compiler. Other systems need their own compiler options.
- **Needed:** Cargo (the Rust tool), a C compiler, Python 3 and, for Octave, `mkoctfile`.
- **Import line:** none. Add the folders to the path with `addpath`, then call `ricemath.steam.<function>`.

### Build with Octave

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

### Build with MATLAB

Build the release C library as above. On Linux, in MATLAB from the repository root:

```matlab
mex('-R2018a', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', '-Imatlab/src', ...
    '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_steam_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_steam_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```


## Quick start

A complete program that gets a result. Pressure is in MPa and temperature is in K.

```matlab
water = ricemath.steam.state_pt(3, 300);
fprintf('h %.12g kJ/kg\n', water.h);
```

Printed result:

```text
h 115.331273021 kJ/kg
```

A complete program that shows an error. Pressure `-1` is not valid, so the call throws an error. The error identifier tells you the cause.

```matlab
try
    ricemath.steam.region1(-1, 300);
catch err
    fprintf('%s\n', err.identifier);
end
```

Printed result:

```text
ricemath:steam:invalid_input
```

Run both programs after the `addpath` line of the install steps.

## Functions

Every function uses the namespace `ricemath.steam`. Click a name to go to its section.

[`b23_pressure`](#b23_pressure) | [`b23_temperature`](#b23_temperature) | [`thermal_conductivity_background`](#thermal_conductivity_background) | [`region1`](#region1) | [`region2`](#region2) | [`saturation_pressure`](#saturation_pressure)  <<cut 989 chars by kit>>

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

### `b23_pressure`

**In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.

- **Call:** `r = ricemath.steam.b23_pressure(t)` or `[r, err] = ricemath.steam.b23_pressure(t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 623.15 <= t <= 863.15 |

**Result:** Number, in MPa. It has the shape of the inputs.

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.b23_pressure(623.15);
fprintf('%.12g\n', r);
```

Printed result:

```text
16.5291642526
```

**Method:** Evaluates the IF97 equation of the region 2 and region 3 boundary (B23).

### `b23_temperature`

**In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.

- **Call:** `r = ricemath.steam.b23_temperature(p)` or `[r, err] = ricemath.steam.b23_temperature(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 16.5291643 <= p <= 100 |

**Result:** Number, in K. It has the shape of the inputs.

**Errors:**

- `p` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.b23_temperature(20);
fprintf('%.12g\n', r);
```

Printed result:

```text
649.784702501
```

**Method:** Evaluates the inverse of the IF97 B23 boundary equation.

### `thermal_conductivity_background`

**In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.

- **Call:** `r = ricemath.steam.thermal_conductivity_background(rho, t)` or `[r, err] = ricemath.steam.thermal_conductivity_background(rho, t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | real `double` or `single` array (scalars broadcast) | kg/m³ | Finite density in kg/m³ | rho >= 0 |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 273.15 <= t <= 1173.15 |

**Result:** Number, in W/(m K). It has the shape of the inputs.

**Errors:**

- `rho` or `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `rho` or `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.thermal_conductivity_background(998, 300);
fprintf('%.12g\n', r);
```

Printed result:

```text
0.611300069296
```

**Method:** Evaluates the IAPWS industrial thermal conductivity formula without the critical enhancement.

### `region1`

**In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.

- **Call:** `r = ricemath.steam.region1(p, t)` or `[r, err] = ricemath.steam.region1(p, t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 0 < p <= 100 |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 273.15 <= t <= 623.15 |

**Result:** A struct. Each field is a number or an array with the shape of the inputs:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume 
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 58626 bytes)
