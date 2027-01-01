# ricemath.steam, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that point. Engineers use it for boilers, turbines, pipes and heating plants. Scientists use it for models and checks. For example, you ask what water is like at 3 MPa and 300 K. The library says the water is liquid and gives its density and its energy. The library uses the standard equations of IAPWS (the International Association for the Properties of Water and Steam).

This page is for the MATLAB and Octave package `ricemath.steam`. It lists every function with its call, inputs, result, errors and an example.

## Install

The package is in this repository. It is not in a package registry, and it has no File Exchange upload. You build it from a checkout of the repository.

- **Supported:** Octave 8 or later on Linux (the checks run there), or MATLAB on Linux with a C compiler. Other systems need their own compiler options.
- **Needed:** Cargo (the Rust tool), a C compiler, Python 3 and, for Octave, `mkoctfile`.
- **Import line:** none. Add the folders to the path with `addpath`, then call `ricemath.steam.<function>`.

### Build with Octave

Install Octave 8 or later, its development tools (`mkoctfile`), Cargo, Python 3 (for the
package function index), and a C compiler. From the repository root on Linux, use:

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

[`b23_pressure`](#b23_pressure) | [`b23_temperature`](#b23_temperature) | [`thermal_conductivity_background`](#thermal_conductivity_background) | [`region1`](#region1) | [`region2`](#region2) | [`saturation_pressure`](#saturation_pressure) | [`saturation_pressure_slope`](#saturation_pressure_slope) | [`saturation_temperature_slope`](#saturation_temperature_slope) | [`vaporization_enthalpy`](#vaporization_enthalpy) | [`saturation_temperature`](#saturation_temperature) | [`region3`](#region3) | [`region3_pt`](#region3_pt) | [`saturated_liquid_region3`](#saturated_liquid_region3) | [`saturated_vapor_region3`](#saturated_vapor_region3) | [`region5`](#region5) | [`region5_thermal_coefficients`](#region5_thermal_coefficients) | [`region5_ph`](#region5_ph) | [`region5_ps`](#region5_ps) | [`region_of`](#region_of) | [`state_pt`](#state_pt) | [`saturated_liquid`](#saturated_liquid) | [`saturated_vapor`](#saturated_vapor) | [`state_ph`](#state_ph) | [`state_ps`](#state_ps) | [`thermal_coefficients_pt`](#thermal_coefficients_pt) | [`quality_ph`](#quality_ph) | [`quality_ps`](#quality_ps) | [`wet_properties_px`](#wet_properties_px) | [`surface_tension`](#surface_tension) | [`viscosity`](#viscosity) | [`version`](#version)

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
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.region1(3, 300);
fprintf('h %.12g kJ/kg, rho %.12g kg/m^3, w %.12g m/s\n', r.h, r.rho, r.w);
```

Printed result:

```text
h 115.331273021 kJ/kg, rho 997.852940098 kg/m^3, w 1507.73920967 m/s
```

**Method:** Evaluates the IF97 region 1 equation and its derivatives.

### `region2`

**In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.

- **Call:** `r = ricemath.steam.region2(p, t)` or `[r, err] = ricemath.steam.region2(p, t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 0 < p <= 100 |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 273.15 <= t <= 1073.15 |

**Result:** A struct. Each field is a number or an array with the shape of the inputs:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.region2(3, 500);
fprintf('h %.12g kJ/kg, rho %.12g kg/m^3, w %.12g m/s\n', r.h, r.rho, r.w);
```

Printed result:

```text
h 2776.2895908 kJ/kg, rho 15.4453355262 kg/m^3, w 493.929718951 m/s
```

**Method:** Evaluates the IF97 region 2 equation and its derivatives.

### `saturation_pressure`

**In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.

- **Call:** `r = ricemath.steam.saturation_pressure(t)` or `[r, err] = ricemath.steam.saturation_pressure(t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 273.15 <= t <= 647.096 |

**Result:** Number, in MPa. It has the shape of the inputs.

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.saturation_pressure(300);
fprintf('%.12g\n', r);
```

Printed result:

```text
0.00353658941301
```

**Method:** Evaluates the IF97 saturation equation.

### `saturation_pressure_slope`

**In plain words:** Tells you how fast the boiling pressure rises with temperature, when you know the temperature.

- **Call:** `r = ricemath.steam.saturation_pressure_slope(t)` or `[r, err] = ricemath.steam.saturation_pressure_slope(t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 273.15 <= t <= 647.096 |

**Result:** Number, in MPa/K. It has the shape of the inputs.

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.saturation_pressure_slope(300);
fprintf('%.12g\n', r);
```

Printed result:

```text
0.000207883881342
```

**Method:** Differentiates the IF97 saturation pressure equation.

### `saturation_temperature_slope`

**In plain words:** Tells you how fast the boiling temperature rises with pressure, when you know the pressure.

- **Call:** `r = ricemath.steam.saturation_temperature_slope(p)` or `[r, err] = ricemath.steam.saturation_temperature_slope(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 0.000611212 <= p <= 22.064 |

**Result:** Number, in K/MPa. It has the shape of the inputs.

**Errors:**

- `p` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.saturation_temperature_slope(1);
fprintf('%.12g\n', r);
```

Printed result:

```text
43.4553897489
```

**Method:** Differentiates the IF97 saturation temperature equation.

### `vaporization_enthalpy`

**In plain words:** Tells you the heat that one kilogram of boiling water needs to become steam, when you know the temperature.

- **Call:** `r = ricemath.steam.vaporization_enthalpy(t)` or `[r, err] = ricemath.steam.vaporization_enthalpy(t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 273.15 <= t <= 623.15 |

**Result:** Number, in kJ/kg. It has the shape of the inputs.

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.vaporization_enthalpy(373.15);
fprintf('%.12g\n', r);
```

Printed result:

```text
2256.47287422
```

**Method:** Takes the difference of the saturated vapor and saturated liquid enthalpies.

### `saturation_temperature`

**In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.

- **Call:** `r = ricemath.steam.saturation_temperature(p)` or `[r, err] = ricemath.steam.saturation_temperature(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 0.000611212 <= p <= 22.064 |

**Result:** Number, in K. It has the shape of the inputs.

**Errors:**

- `p` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.saturation_temperature(0.1);
fprintf('%.12g\n', r);
```

Printed result:

```text
372.755918611
```

**Method:** Evaluates the IF97 inverse saturation equation.

### `region3`

**In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.

- **Call:** `r = ricemath.steam.region3(rho, t)` or `[r, err] = ricemath.steam.region3(rho, t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | real `double` or `single` array (scalars broadcast) | kg/m³ | Finite density in kg/m³ | rho > 0 |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 623.15 <= t <= 863.15 |

**Result:** A struct. Each field is a number or an array with the shape of the inputs:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `rho` or `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `rho` or `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.region3(500, 650);
fprintf('h %.12g kJ/kg, rho %.12g kg/m^3, w %.12g m/s\n', r.h, r.rho, r.w);
```

Printed result:

```text
h 1863.43018983 kJ/kg, rho 500 kg/m^3, w 502.005553758 m/s
```

**Method:** Evaluates the IF97 region 3 equation and its derivatives.

### `region3_pt`

**In plain words:** Tells you the full state of dense water above the critical point, when you know its pressure and temperature.

- **Call:** `r = ricemath.steam.region3_pt(p, t)` or `[r, err] = ricemath.steam.region3_pt(p, t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 0 < p <= 100 and p >= B23(t) |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 647.096 <= t <= 863.15 |

**Result:** A struct. Each field is a number or an array with the shape of the inputs:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.region3_pt(25, 650);
fprintf('h %.12g kJ/kg, rho %.12g kg/m^3, w %.12g m/s\n', r.h, r.rho, r.w);
```

Printed result:

```text
h 1876.35912252 kJ/kg, rho 488.875052079 kg/m^3, w 478.980254655 m/s
```

**Method:** Finds the density in region 3 that matches the pressure, then evaluates the IF97 region 3 equation.

### `saturated_liquid_region3`

**In plain words:** Tells you the state of boiling liquid water close to the critical point, when you know the temperature.

- **Call:** `r = ricemath.steam.saturated_liquid_region3(t)` or `[r, err] = ricemath.steam.saturated_liquid_region3(t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 623.15 <= t <= 647.0 |

**Result:** A struct. Each field is a number or an array with the shape of the inputs:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.saturated_liquid_region3(640);
fprintf('h %.12g kJ/kg, rho %.12g kg/m^3, w %.12g m/s\n', r.h, r.rho, r.w);
```

Printed result:

```text
h 1841.98403689 kJ/kg, rho 481.612172212 kg/m^3, w 409.348579991 m/s
```

**Method:** Solves the IF97 region 3 equation for the saturated liquid density.

### `saturated_vapor_region3`

**In plain words:** Tells you the state of dry steam close to the critical point, when you know the temperature.

- **Call:** `r = ricemath.steam.saturated_vapor_region3(t)` or `[r, err] = ricemath.steam.saturated_vapor_region3(t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 623.15 <= t <= 647.0 |

**Result:** A struct. Each field is a number or an array with the shape of the inputs:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.saturated_vapor_region3(640);
fprintf('h %.12g kJ/kg, rho %.12g kg/m^3, w %.12g m/s\n', r.h, r.rho, r.w);
```

Printed result:

```text
h 2394.41643509 kJ/kg, rho 177.40124275 kg/m^3, w 380.127891343 m/s
```

**Method:** Solves the IF97 region 3 equation for the saturated vapor density.

### `region5`

**In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.

- **Call:** `r = ricemath.steam.region5(p, t)` or `[r, err] = ricemath.steam.region5(p, t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 0 < p <= 50 |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 1073.15 <= t <= 2273.15 |

**Result:** A struct. Each field is a number or an array with the shape of the inputs:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.region5(1, 1500);
fprintf('h %.12g kJ/kg, rho %.12g kg/m^3, w %.12g m/s\n', r.h, r.rho, r.w);
```

Printed result:

```text
h 5218.86289277 kJ/kg, rho 1.44453918225 kg/m^3, w 917.234620796 m/s
```

**Method:** Evaluates the IF97 region 5 equation and its derivatives.

### `region5_thermal_coefficients`

**In plain words:** Tells you how the very hot steam changes with temperature and pressure, when you know its pressure and temperature.

- **Call:** `r = ricemath.steam.region5_thermal_coefficients(p, t)` or `[r, err] = ricemath.steam.region5_thermal_coefficients(p, t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 0 < p <= 50 |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 1073.15 <= t <= 2273.15 |

**Result:** Numbers `[alpha, kappa, mu]` in 1/K, 1/MPa and K/MPa. A call with scalar inputs gives a row vector of 3 numbers. With array inputs, the last dimension holds the 3 numbers.

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.region5_thermal_coefficients(1, 1500);
fprintf('%.12g ', r);
fprintf('\n');
```

Printed result:

```text
0.000668410655509 1.00003745695 0.691736126507 
```

**Method:** Evaluates the derivatives of the IF97 region 5 equation.

### `region5_ph`

**In plain words:** Tells you the full state of very hot steam, when you know its pressure and enthalpy.

- **Call:** `r = ricemath.steam.region5_ph(p, h)` or `[r, err] = ricemath.steam.region5_ph(p, h)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 0 < p <= 50 |
| `h` | real `double` or `single` array (scalars broadcast) | kJ/kg | Finite enthalpy in kJ/kg | between region5(p, 1073.15) and region5(p, 2273.15) |

**Result:** A struct. Each field is a number or an array with the shape of the inputs:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `h` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `h` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.region5_ph(1, 5500);
fprintf('h %.12g kJ/kg, rho %.12g kg/m^3, w %.12g m/s\n', r.h, r.rho, r.w);
```

Printed result:

```text
h 5500 kJ/kg, rho 1.34878902399 kg/m^3, w 947.074138515 m/s
```

**Method:** Solves the IF97 region 5 equation for the temperature that matches the enthalpy.

### `region5_ps`

**In plain words:** Tells you the full state of very hot steam, when you know its pressure and entropy.

- **Call:** `r = ricemath.steam.region5_ps(p, s)` or `[r, err] = ricemath.steam.region5_ps(p, s)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 0 < p <= 50 |
| `s` | real `double` or `single` array (scalars broadcast) | kJ/(kg K) | Finite entropy in kJ/(kg K) | between region5(p, 1073.15) and region5(p, 2273.15) |

**Result:** A struct. Each field is a number or an array with the shape of the inputs:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `s` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `s` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.region5_ps(1, 9.8);
fprintf('h %.12g kJ/kg, rho %.12g kg/m^3, w %.12g m/s\n', r.h, r.rho, r.w);
```

Printed result:

```text
h 5983.4090269 kJ/kg, rho 1.21406824283 kg/m^3, w 995.063336907 m/s
```

**Method:** Solves the IF97 region 5 equation for the temperature that matches the entropy.

### `region_of`

**In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.

- **Call:** `r = ricemath.steam.region_of(p, t)` or `[r, err] = ricemath.steam.region_of(p, t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 0 < p <= 100; p <= 50 when t > 1073.15 |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 273.15 <= t <= 2273.15 |

**Result:** Number: the region code 1, 2, 3 or 5. It has the shape of the inputs. The unit is none.

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.region_of(3, 300);
fprintf('%d\n', r);
```

Printed result:

```text
1
```

**Method:** Compares the pressure and temperature with the IF97 region boundaries.

### `state_pt`

**In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.

- **Call:** `r = ricemath.steam.state_pt(p, t)` or `[r, err] = ricemath.steam.state_pt(p, t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 0 < p <= 100; p <= 50 when t > 1073.15 |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 273.15 <= t <= 2273.15 |

**Result:** A struct. Each field is a number or an array with the shape of the inputs:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.state_pt(3, 300);
fprintf('h %.12g kJ/kg, rho %.12g kg/m^3, w %.12g m/s\n', r.h, r.rho, r.w);
```

Printed result:

```text
h 115.331273021 kJ/kg, rho 997.852940098 kg/m^3, w 1507.73920967 m/s
```

**Method:** Picks the IF97 region of the point, then evaluates that region equation.

### `saturated_liquid`

**In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.

- **Call:** `r = ricemath.steam.saturated_liquid(t)` or `[r, err] = ricemath.steam.saturated_liquid(t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 273.15 <= t <= 623.15 |

**Result:** A struct. Each field is a number or an array with the shape of the inputs:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.saturated_liquid(373.15);
fprintf('h %.12g kJ/kg, rho %.12g kg/m^3, w %.12g m/s\n', r.h, r.rho, r.w);
```

Printed result:

```text
h 419.099154998 kJ/kg, rho 958.354277286 kg/m^3, w 1545.09224919 m/s
```

**Method:** Evaluates the IF97 saturation equation, then the region 1 equation at that point.

### `saturated_vapor`

**In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.

- **Call:** `r = ricemath.steam.saturated_vapor(t)` or `[r, err] = ricemath.steam.saturated_vapor(t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 273.15 <= t <= 623.15 |

**Result:** A struct. Each field is a number or an array with the shape of the inputs:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.saturated_vapor(373.15);
fprintf('h %.12g kJ/kg, rho %.12g kg/m^3, w %.12g m/s\n', r.h, r.rho, r.w);
```

Printed result:

```text
h 2675.57202922 kJ/kg, rho 0.598135992526 kg/m^3, w 472.255949239 m/s
```

**Method:** Evaluates the IF97 saturation equation, then the region 2 equation at that point.

### `state_ph`

**In plain words:** Tells you the full state of liquid water or steam, when you know its pressure and enthalpy.

- **Call:** `r = ricemath.steam.state_ph(p, h)` or `[r, err] = ricemath.steam.state_ph(p, h)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 0 < p <= 100 |
| `h` | real `double` or `single` array (scalars broadcast) | kJ/kg | Finite enthalpy in kJ/kg | within regions 1 or 2 at 273.15 <= t <= 1073.15 K |

**Result:** A struct. Each field is a number or an array with the shape of the inputs:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `h` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `h` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.state_ph(3, 500);
fprintf('h %.12g kJ/kg, rho %.12g kg/m^3, w %.12g m/s\n', r.h, r.rho, r.w);
```

Printed result:

```text
h 500 kJ/kg, rho 945.589039946 kg/m^3, w 1529.30483153 m/s
```

**Method:** Solves the IF97 region 1 or region 2 equation for the temperature that matches the enthalpy.

### `state_ps`

**In plain words:** Tells you the full state of liquid water or steam, when you know its pressure and entropy.

- **Call:** `r = ricemath.steam.state_ps(p, s)` or `[r, err] = ricemath.steam.state_ps(p, s)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 0 < p <= 100 |
| `s` | real `double` or `single` array (scalars broadcast) | kJ/(kg K) | Finite entropy in kJ/(kg K) | within regions 1 or 2 at 273.15 <= t <= 1073.15 K |

**Result:** A struct. Each field is a number or an array with the shape of the inputs:
- `p`: pressure, MPa
- `t`: temperature, K
- `rho`: density, kg/m³
- `v`: volume of one kilogram, m³/kg
- `u`: internal energy, kJ/kg
- `h`: enthalpy, kJ/kg
- `s`: entropy, kJ/(kg K)
- `cp`: heat capacity at fixed pressure, kJ/(kg K)
- `cv`: heat capacity at fixed volume, kJ/(kg K)
- `w`: speed of sound, m/s

**Errors:**

- `p` or `s` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `s` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.state_ps(3, 1.5);
fprintf('h %.12g kJ/kg, rho %.12g kg/m^3, w %.12g m/s\n', r.h, r.rho, r.w);
```

Printed result:

```text
h 495.846792524 kJ/kg, rho 946.369499807 kg/m^3, w 1530.68310581 m/s
```

**Method:** Solves the IF97 region 1 or region 2 equation for the temperature that matches the entropy.

### `thermal_coefficients_pt`

**In plain words:** Tells you how liquid water or steam changes with temperature and pressure, when you know its pressure and temperature.

- **Call:** `r = ricemath.steam.thermal_coefficients_pt(p, t)` or `[r, err] = ricemath.steam.thermal_coefficients_pt(p, t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | 0 < p <= 100 |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 273.15 <= t <= 1073.15; regions 1 and 2 only |

**Result:** Numbers `[alpha, kappa, mu]` in 1/K, 1/MPa and K/MPa. A call with scalar inputs gives a row vector of 3 numbers. With array inputs, the last dimension holds the 3 numbers.

**Errors:**

- `p` or `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.thermal_coefficients_pt(3, 300);
fprintf('%.12g ', r);
fprintf('\n');
```

Printed result:

```text
0.000277354533427 0.000446382122802 -0.220168608597 
```

**Method:** Evaluates the derivatives of the IF97 region 1 or region 2 equation.

### `quality_ph`

**In plain words:** Tells you which part of a wet mixture is steam, when you know the pressure and the enthalpy.

- **Call:** `r = ricemath.steam.quality_ph(p, h)` or `[r, err] = ricemath.steam.quality_ph(p, h)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | saturation at 273.15 K through 623.15 K |
| `h` | real `double` or `single` array (scalars broadcast) | kJ/kg | Finite enthalpy in kJ/kg | between saturated liquid and vapor values |

**Result:** Number, in dimensionless. It has the shape of the inputs.

**Errors:**

- `p` or `h` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `h` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.quality_ph(0.1, 1500);
fprintf('%.12g\n', r);
```

Printed result:

```text
0.479538075682
```

**Method:** Interpolates the enthalpy between the saturated liquid and saturated vapor values.

### `quality_ps`

**In plain words:** Tells you which part of a wet mixture is steam, when you know the pressure and the entropy.

- **Call:** `r = ricemath.steam.quality_ps(p, s)` or `[r, err] = ricemath.steam.quality_ps(p, s)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | saturation at 273.15 K through 623.15 K |
| `s` | real `double` or `single` array (scalars broadcast) | kJ/(kg K) | Finite entropy in kJ/(kg K) | between saturated liquid and vapor values |

**Result:** Number, in dimensionless. It has the shape of the inputs.

**Errors:**

- `p` or `s` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `s` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.quality_ps(0.1, 4);
fprintf('%.12g\n', r);
```

Printed result:

```text
0.445397960732
```

**Method:** Interpolates the entropy between the saturated liquid and saturated vapor values.

### `wet_properties_px`

**In plain words:** Tells you the properties of a wet mixture of water and steam, when you know the pressure and the steam fraction.

- **Call:** `r = ricemath.steam.wet_properties_px(p, x)` or `[r, err] = ricemath.steam.wet_properties_px(p, x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | real `double` or `single` array (scalars broadcast) | MPa | Pressure in MPa | saturation at 273.15 K through 623.15 K |
| `x` | real `double` or `single` array (scalars broadcast) | dimensionless | Dimensionless vapor mass fraction | 0 <= x <= 1 |

**Result:** Numbers `[v, u, h, s]` in m³/kg, kJ/kg, kJ/kg and kJ/(kg K). A call with scalar inputs gives a row vector of 4 numbers. With array inputs, the last dimension holds the 4 numbers.

**Errors:**

- `p` or `x` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `p` or `x` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.wet_properties_px(0.1, 0.5);
fprintf('%.12g ', r);
fprintf('\n');
```

Printed result:

```text
0.847532835371 1461.43977979 1546.19306332 4.33068340742 
```

**Method:** Mixes the saturated liquid and saturated vapor values by the vapor mass fraction.

### `surface_tension`

**In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.

- **Call:** `r = ricemath.steam.surface_tension(t)` or `[r, err] = ricemath.steam.surface_tension(t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 273.15 <= t <= 647.096 |

**Result:** Number, in N/m. It has the shape of the inputs.

**Errors:**

- `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.surface_tension(300);
fprintf('%.12g\n', r);
```

Printed result:

```text
0.0716859625272
```

**Method:** Evaluates the IAPWS surface tension formula.

### `viscosity`

**In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.

- **Call:** `r = ricemath.steam.viscosity(rho, t)` or `[r, err] = ricemath.steam.viscosity(rho, t)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | real `double` or `single` array (scalars broadcast) | kg/m³ | Finite density in kg/m³ | rho >= 0 |
| `t` | real `double` or `single` array (scalars broadcast) | K | Temperature in K | 273.15 <= t <= 1173.15 |

**Result:** Number, in Pa s. It has the shape of the inputs.

**Errors:**

- `rho` or `t` is NaN, infinite or has an invalid sign: `ricemath:steam:invalid_input`. Give a finite number that is inside the limits.
- `rho` or `t` is outside its limits: `ricemath:steam:out_of_range`. Give a number that is inside the limits in the table.
- The result is not a finite number: `ricemath:steam:no_value`. Move the inputs away from the edge of the valid range.
- An input is not a real `double` or `single` array, or the shapes differ: `ricemath:steam:invalid_input`. Pass real numeric arrays of one shape (or scalars).

**Example:**

```matlab
r = ricemath.steam.viscosity(998, 300);
fprintf('%.12g\n', r);
```

Printed result:

```text
0.000853465964633
```

**Method:** Evaluates the IAPWS industrial viscosity formula, without the critical enhancement.

### `version`

**In plain words:** Tells you the version of the library that the package uses.

- **Call:** `v = ricemath.steam.version()`.

**Inputs:** none.

**Result:** Character vector, for example `0.1.2`. The unit is none.

**Errors:** none in normal use.

**Example:**

```matlab
fprintf('%s\n', ricemath.steam.version());
```

Printed result:

```text
0.1.2
```

**Method:** Returns the version text of the native C library.

### `thermal_conductivity`

- **In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.
- **Call:** `r = ricemath.steam.thermal_conductivity(20.0, 620.0)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `p` in MPa, greater than 0 and at most 100 through 1073.15 K, or at most 50 above it; `t` in K, from 273.15 to 1173.15.
- **Result:** A double or single array in W/(m K).
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or invalid signs, `ricemath:steam:out_of_range` outside the stated bounds, and `ricemath:steam:no_value` for a nonfinite result.
- **Example:**

```matlab
r = ricemath.steam.thermal_conductivity(20.0, 620.0);
fprintf('%.15g\n', r);
```

Printed result:
```text
0.481485195101999
```

- **Method:** Evaluates the IAPWS R15-11 industrial equation, including the critical enhancement. Region 5 uses the background value.

### `thermal_conductivity_rho_t`

- **In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).
- **Call:** `r = ricemath.steam.thermal_conductivity_rho_t(222.0, 647.35)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `rho` in kg/m³, greater than 0; `t` in K, from 623.15 to 863.15. The state must yield finite region 3 properties.
- **Result:** A double or single array in W/(m K).
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or invalid signs, `ricemath:steam:out_of_range` outside the stated bounds, and `ricemath:steam:no_value` for a nonfinite result.
- **Example:**

```matlab
r = ricemath.steam.thermal_conductivity_rho_t(222.0, 647.35);
fprintf('%.15g\n', r);
```

Printed result:
```text
0.366879411034815
```

- **Method:** Evaluates the IAPWS R15-11 industrial equation with a region 3 state from density and temperature.

### `region2_metastable`

- **In plain words:** Tells you the state of single-phase metastable vapor below saturation.
- **Call:** `r = ricemath.steam.region2_metastable(1.0, 450.0)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `p` in MPa, from 0.000611657 to 10; `t` in K, from the 5% equilibrium moisture line to saturation at that pressure. Bounds are inclusive.
- **Result:** An struct, with the same fields and units as `region2`. The example prints enthalpy in kJ/kg.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or invalid signs, `ricemath:steam:out_of_range` outside the stated bounds, and `ricemath:steam:no_value` for a nonfinite result.
- **Example:**

```matlab
r = ricemath.steam.region2_metastable(1.0, 450.0);
fprintf('%.15g\n', r.h);
```

Printed result:
```text
2768.81115111692
```

- **Method:** Evaluates the IF97 supplementary metastable vapor equation. Use `state_pt` for equilibrium states.

### `dielectric_constant`

- **In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.
- **Call:** `r = ricemath.steam.dielectric_constant(300.0, 997.0)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `t` in K, from 238 to 873; `rho` in kg/m³, from 0 to 1300.
- **Result:** A double or single array: relative permittivity, without units.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or invalid signs, `ricemath:steam:out_of_range` outside the stated bounds, and `ricemath:steam:no_value` for a nonfinite result.
- **Example:**

```matlab
r = ricemath.steam.dielectric_constant(300.0, 997.0);
fprintf('%.15g\n', r);
```

Printed result:
```text
77.7840616258177
```

- **Method:** Evaluates the IAPWS R8-97 dielectric equation. Pass mass density directly; IF97 density can differ slightly from the IAPWS-95 density used by the release.

### `refractive_index`

- **In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.
- **Call:** `r = ricemath.steam.refractive_index(273.15, 999.84, 0.589)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `t` in K, from 261.15 to 773.15; `rho` in kg/m³, from 0 to 1060; vacuum `wavelength` in micrometres, from 0.2 to 1.1.
- **Result:** A double or single array: refractive index relative to vacuum, without units.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or invalid signs, `ricemath:steam:out_of_range` outside the stated bounds, and `ricemath:steam:no_value` for a nonfinite result.
- **Example:**

```matlab
r = ricemath.steam.refractive_index(273.15, 999.84, 0.589);
fprintf('%.15g\n', r);
```

Printed result:
```text
1.33434342009622
```

- **Method:** Evaluates the IAPWS R9-97 Lorentz-Lorenz equation. Pass mass density directly; IF97 density can differ slightly from the IAPWS-95 density used by the release.

## Numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md) says when to use this, what `std_dev` means and how a warning looks.

Each function above also accepts a scalar struct with the fields `value` and `std_dev` for any argument, mixed with plain numbers. The plain call does not change: same signature, same error messages, same return type and same result bits.

| | Plain call | Call with an uncertain number |
|---|---|---|
| Call | `r = ricemath.steam.state_pt(10, 500)` | `r = ricemath.steam.state_pt(struct('value', 10, 'std_dev', 0.1), struct('value', 500, 'std_dev', 1))` |
| `rho` | `r.rho` is the number `838.033574` | `r.rho` is a struct with `value` `838.033574`, `std_dev` `1.312901` and `gradient` `[0.884270 -1.309919]` |

The inputs count as independent. The call takes the correlation as the identity matrix: the variance is the sum over `i` of `(gradient(i) * std_dev(i))^2`. When your inputs are not independent, use the `gradient` of the result and add the cross terms yourself: variance = sum over `i`, `j` of `gradient(i) * gradient(j) * std_dev(i) * std_dev(j) * r(i,j)`, where `r` is your correlation matrix.

A function with one output returns the struct `value`, `std_dev`, `gradient`. A function with several outputs returns a struct of such structs by output name (`p t rho v u h s cp cv w`, `alpha kappa mu` or `v u h s`). A `std_dev` of 0 is exact; when all inputs are exact the `std_dev` is 0. The `value` has the same bits as the plain result. A plain number next to a struct must be a scalar. A single-precision input selects the single-precision calculation.

- A `std_dev` that is negative, infinite or NaN gives an error with the identifier `ricemath:steam:invalid_std_dev` and a message that names `std_dev`.
- An array of structs gives an error. Only a scalar struct is in scope.
- A nominal value outside the input range gives the error of the plain call.
- `near_limit`: the nominal value plus or minus 2 standard deviations leaves the input range. The call gives the full result, adds the field `near_limit` (the input name) and calls `warning` with the identifier `ricemath:steam:near_limit` and a message that names the input.
- `unavailable`: when the formula jumps within 2 standard deviations, the output is left out and the field `unavailable` maps the output name to the reason. Other outputs are normal. A function with no output left gives an error.
- An RiceMath `Uncertain` value is a handle stored in a plain `double`. MATLAB cannot tell it from a number, so these functions cannot recognize it. Pass a struct and use the `gradient`.

The batch and Fourier transform helpers do not exist in MATLAB, so no function has a `_u` form.

Plain calls do not change.

## Bulk call for a column

`ricemath_steam_bulk` also takes optional name and value pairs after the input columns that ask for the statistics of the results: `'Summary', true`, `'Limits', [..]`, `'Histogram', [low high bins]`, `'Groups', ids`, `'Values', false` (keep no result column), `'Column'` and `'FirstRow'`. The library calculates them inside the same one call. The third result is a struct `stats` with the fields `summary` (`count`, `failed`, `mean`, `variance`, `std_dev`, `min_row`, `min`, `max_row`, `max`; NaN when not defined), `limits`, `histogram` and `groups`. `ricemath_steam_stats_merge(a, b)` joins the statistics of two parts of equal shape. A call with no pair works as before.

```matlab
[outs, status, stats] = ricemath_steam_bulk('saturation_pressure', t, 'Summary', true);
stats.summary.mean
```

`[outs, status] = ricemath_steam_bulk('saturation_pressure', t)` runs a function on a whole column with
one call into the C library; `outs` is a cell of column vectors and `status` an `int32` column (0 good,
1, 2 or 3 for a failed row, which has NaN results). See [docs/guide/bulk-data.md](guide/bulk-data.md).

## Errors

- A call with one output (`r = ...`) throws a MATLAB error when the library reports an error. Catch it with `try` and `catch err`. The field `err.identifier` holds the identifier.
- A call with two outputs (`[r, err] = ...`) does not throw. On success `err` is `[]`. On failure `r` is `[]` for the whole call, also when only one array element fails. `err` is a struct with the fields `status`, `kind_name`, `code`, `set`, `field`, `reason` and `message`.
- The identifiers are `ricemath:steam:invalid_input` (a number that cannot be used, or a wrong type, shape or complex input), `ricemath:steam:out_of_range` (a number outside the limits), `ricemath:steam:no_value` (the result is not a finite number), `ricemath:steam:null_pointer`, `ricemath:steam:panic` and `ricemath:steam:unknown_error`.
- A wrong type, shape, count or complex input always throws `ricemath:steam:invalid_input`, also in the two-output form.
- **MATLAB and Octave:** the calls and the identifiers are the same in both. They differ in the build step: Octave uses `mkoctfile` and can install a local package with `pkg`. MATLAB uses `mex` and `addpath`. The checks of this repository run in Octave. They do not run MATLAB.

## Number types

- Inputs must be real `double` or `single` arrays. Complex numbers, text and integers give `ricemath:steam:invalid_input`.
- A scalar works with any shape. Arrays must all have the same shape. The result has that shape. An empty array gives an empty result.
- If any input is `single`, the library rounds all inputs to single, and the result is `single`. Otherwise the result is `double`.
- The calculation always runs in double precision. A single result is rounded once at the end.
- Units: `p` in MPa, `t` in K, `rho` in kg/m³, `h` and `u` in kJ/kg, `s` in kJ/(kg K), `x` without unit.

## Accuracy

The library compares its results with an independent calculation at 60 digits. It also checks the printed IAPWS verification values. The Rust core does all the work. The MATLAB layer only passes numbers and gives the same bits as the core. The largest compared error is 2.22e+6 for double numbers and 0.485 for single numbers. These numbers count units of the rounding step of the number type. They are not a relative error. The comparison does not cover 15 functions. Other tests of the core check them. Region 3 near the critical point is hard to calculate. See the [validation report](https://github.com/ricemath/ricemath-steam/blob/main/docs/validation-report.json).

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: b23_pressure_batch, b23_temperature_batch, saturation_pressure_batch, saturation_temperature_batch, batch_kernel

Conductivity with the critical enhancement, metastable vapor, dielectric constant and refractive index are available for double and single inputs.

## Release notes

- **Unreleased:** plain-language pages for every function.
- **0.1.1 (2026-12-13):** the MATLAB and Octave package is in this repository. It is not in a package registry. Build it from a checkout.
- **0.1.0 (2026-12-08):** first release of the core. The functions of this page are the functions of the core: states of regions 1, 2, 3 and 5, saturation, the B23 boundary, region selection, viscosity, thermal conductivity and surface tension.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-steam/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-steam/issues).

### `state_px`

- **In plain words:** Gives the full state at a pressure and a vapor fraction (wet steam on the saturation line).
- **Call:** `r = ricemath.steam.state_px(p, x)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `p` in MPa, `x` in vapor fraction, no unit.
- **Result:** A struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or an unknown code, `ricemath:steam:out_of_range` outside the valid range, and `ricemath:steam:no_value` when no value exists. An ambiguous result reports both roots in the error text.

### `state_tx`

- **In plain words:** Gives the full state at a temperature and a vapor fraction (wet steam on the saturation line).
- **Call:** `r = ricemath.steam.state_tx(t, x)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `t` in K, `x` in vapor fraction, no unit.
- **Result:** A struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or an unknown code, `ricemath:steam:out_of_range` outside the valid range, and `ricemath:steam:no_value` when no value exists. An ambiguous result reports both roots in the error text.

### `state_tv`

- **In plain words:** Gives the full state at a temperature and a specific volume.
- **Call:** `r = ricemath.steam.state_tv(t, v)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `t` in K, `v` in m³/kg.
- **Result:** A struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or an unknown code, `ricemath:steam:out_of_range` outside the valid range, and `ricemath:steam:no_value` when no value exists. An ambiguous result reports both roots in the error text.

### `state_trho`

- **In plain words:** Gives the full state at a temperature and a density.
- **Call:** `r = ricemath.steam.state_trho(t, rho)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `t` in K, `rho` in kg/m³.
- **Result:** A struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or an unknown code, `ricemath:steam:out_of_range` outside the valid range, and `ricemath:steam:no_value` when no value exists. An ambiguous result reports both roots in the error text.

### `state_pv`

- **In plain words:** Gives the full state at a pressure and a specific volume.
- **Call:** `r = ricemath.steam.state_pv(p, v)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `p` in MPa, `v` in m³/kg.
- **Result:** A struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or an unknown code, `ricemath:steam:out_of_range` outside the valid range, and `ricemath:steam:no_value` when no value exists. An ambiguous result reports both roots in the error text.

### `state_hs`

- **In plain words:** Gives the full state at an enthalpy and an entropy.
- **Call:** `r = ricemath.steam.state_hs(h, s)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `h` in kJ/kg, `s` in kJ/(kg K).
- **Result:** A struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or an unknown code, `ricemath:steam:out_of_range` outside the valid range, and `ricemath:steam:no_value` when no value exists. An ambiguous result reports both roots in the error text.

### `state_ts`

- **In plain words:** Gives the full state at a temperature and an entropy.
- **Call:** `r = ricemath.steam.state_ts(t, s)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `t` in K, `s` in kJ/(kg K).
- **Result:** A struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or an unknown code, `ricemath:steam:out_of_range` outside the valid range, and `ricemath:steam:no_value` when no value exists. An ambiguous result reports both roots in the error text.

### `pressures_ts`

- **In plain words:** Gives the pressures that match a temperature and an entropy; the last dimension has 2 values.
- **Call:** `r = ricemath.steam.pressures_ts(t, s)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `t` in K, `s` in kJ/(kg K).
- **Result:** An array with the input shape and a last dimension of 2, in MPa.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or an unknown code, `ricemath:steam:out_of_range` outside the valid range, and `ricemath:steam:no_value` when no value exists. An ambiguous result reports both roots in the error text.

### `ionization_pkw`

- **In plain words:** Gives pKw, the negative decimal logarithm of the ionization constant of water (IAPWS).
- **Call:** `r = ricemath.steam.ionization_pkw(t, rho)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `t` in K, `rho` in kg/m³.
- **Result:** A double or single array, without unit.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or an unknown code, `ricemath:steam:out_of_range` outside the valid range, and `ricemath:steam:no_value` when no value exists. An ambiguous result reports both roots in the error text.

### `ionization_pkw_pt`

- **In plain words:** Gives pKw at a pressure and a temperature.
- **Call:** `r = ricemath.steam.ionization_pkw_pt(p, t)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `p` in MPa, `t` in K.
- **Result:** A double or single array, without unit.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or an unknown code, `ricemath:steam:out_of_range` outside the valid range, and `ricemath:steam:no_value` when no value exists. An ambiguous result reports both roots in the error text.

### `ionization_pkw_saturated_liquid`

- **In plain words:** Gives pKw of saturated liquid water at a temperature.
- **Call:** `r = ricemath.steam.ionization_pkw_saturated_liquid(t)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `t` in K.
- **Result:** A double or single array, without unit.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or an unknown code, `ricemath:steam:out_of_range` outside the valid range, and `ricemath:steam:no_value` when no value exists. An ambiguous result reports both roots in the error text.

### `neutral_ph`

- **In plain words:** Gives the neutral pH, which is half of pKw, at a pressure and a temperature.
- **Call:** `r = ricemath.steam.neutral_ph(p, t)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `p` in MPa, `t` in K.
- **Result:** A double or single array, without unit.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or an unknown code, `ricemath:steam:out_of_range` outside the valid range, and `ricemath:steam:no_value` when no value exists. An ambiguous result reports both roots in the error text.

### `property`

- **In plain words:** Gives any property from any supported pair of inputs, by integer property code (0 to 14, order of the Rust enum). The text form with short names is not offered in MATLAB; the C export `rm_steam_property_text` takes a text, and MEX has no string path for it.
- **Call:** `r = ricemath.steam.property(output, input1, value1, input2, value2)`. Use `[r, err]` to receive an error instead of throwing it. Single inputs select single precision; arrays broadcast scalars.
- **Inputs:** `output`, `input1` and `input2` are integer property codes. `value1` and `value2` are in the unit of their code.
- **Result:** A double or single array in the unit of the output code.
- **Errors:** `ricemath:steam:invalid_input` for nonfinite inputs or an unknown code, `ricemath:steam:out_of_range` outside the valid range, and `ricemath:steam:no_value` when no value exists. An ambiguous result reports both roots in the error text.

## Technical notes

Create `target/matlab` first. Other platforms need their compiler's link options and library
filenames. MATLAB is not run by the gate: no MATLAB licence is available. `checkcode` in
MATLAB is an owner step (D54). Octave's package archive is for Octave; MATLAB uses `addpath`.

### API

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

### Bits

The gateway contains no thermodynamic equations. The Rust core computes in f64 for both
types and rounds once to f32 for single outputs. Matching input bits, precision and native
library build give the same output bits as Rust and C. Single and double results need
not equal each other. `test_replay.m` compares every fixture result, code and detail field
with Rust-generated result lines, including arrays and both precisions.

### Lint and tests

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

### Example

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

`ricemath_steam_function_count()` returns the number of functions in the C bulk registry. `ricemath_steam_stats_merge` merges summaries when both requests enable only `Summary`. The MEX generator excludes `rm_steam_steam_state`: its combined record has a different layout from the supported State struct; call the individual property functions.
