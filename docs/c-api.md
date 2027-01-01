# ricemath-steam C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that point. Engineers use it for boilers, turbines, pipes and heating plants. Scientists use it for models and checks. For example, you ask what water is like at 3 MPa and 300 K. The library says the water is liquid and gives its density and its energy. The library uses the standard equations of IAPWS (the International Association for the Properties of Water and Steam).

## Install

The C library source is in this repository. Build it from a checkout:

```sh
cargo build --release -p ricemath-steam-capi
```

This makes `target/release/libricemath_steam_capi.a` (static) and `target/release/libricemath_steam_capi.so` (shared).
Then compile and link your program on Linux:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_steam_capi.a -ldl -lpthread -lm
```

For the shared library, use `-L target/release -lricemath_steam_capi -lm` and set `LD_LIBRARY_PATH=target/release` to run the program. A program finds the shared library through its name (Linux SONAME `libricemath_steam_capi.so`, macOS install name `@rpath/libricemath_steam_capi.dylib`), so an installed library needs no build folder: place it in a standard folder or link with an rpath (`-Wl,-rpath,<folder>`).

- Tools: a Rust toolchain (version 1.85 or later) and a C99 compiler.
- Platforms: Linux (tested), and a static library without `std` for bare-metal `thumbv7em-none-eabihf` (see Technical notes).
- Include line: `#include "ricemath_steam.h"` (the header is `capi/include/ricemath_steam.h`).
- The header also works in C++: it has the `extern "C"` guards.

## Prebuilt archives

Get the archives from <https://github.com/ricemath/ricemath-steam/releases>.
The file name is `ricemath-steam-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-steam-capi-<version>-<target>.zip`.

| Target | Platform |
| --- | --- |
| `x86_64-unknown-linux-gnu` | Linux, x86-64, glibc |
| `aarch64-unknown-linux-gnu` | Linux, Arm64, glibc |
| `x86_64-apple-darwin` | macOS, Intel |
| `aarch64-apple-darwin` | macOS, Apple silicon |
| `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC |
| `aarch64-pc-windows-msvc` | Windows, Arm64, MSVC |

### Archives for a fixed processor level

The normal archive (`baseline`) is the recommended one. It runs on every processor of its target.
The other archives are for Linux and Windows on x86-64 only. Their name ends with the level:
`ricemath-steam-capi-<version>-<target>-<level>`. They are built without fused multiply-add, so the results have the same bits as the normal archive.

| Level | Archive | Use |
| --- | --- | --- |
| `baseline` | `ricemath-steam-capi-<version>-<target>` | Normal, recommended, any processor |
| `x86-64-v3` | `ricemath-steam-capi-<version>-<target>-x86-64-v3` | AVX2 class processors |
| `x86-64-v4` | `ricemath-steam-capi-<version>-<target>-x86-64-v4` | AVX-512 class processors |

On Linux, run `/lib64/ld-linux-x86-64.so.2 --help` and read the lines `x86-64-v3 (supported, searched)` and `x86-64-v4`.
A program stops on a processor below the level of its archive.
When a release runner has no x86-64-v4, the archive is built and not run; the release text says so.

Each archive has every public header of `capi/include/` in `include/`: `ricemath_steam.h`, `ricemath_steam_bulk.h` and `ricemath_steam_uncertain.h`.
The archive step copies each header by pattern, and the archive check stops when a header is missing.
The libraries are in `lib/`.
It also has `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
Linux and macOS have shared and static libraries.
Windows has a DLL, its `.dll.lib` import library, and a `.lib` static library.

Download `SHA256SUMS.txt` and the archives to the same folder.
Run this command before you extract the files:

```sh
sha256sum -c SHA256SUMS.txt
```

The command checks all five archives.
If you download only one archive, missing files cause errors.
Use `sha256sum --ignore-missing -c SHA256SUMS.txt` to check only downloaded files.
A tag push for `v<version>` or `c-v<version>` uploads release assets.
A manual workflow run builds artifacts only.

## Quick start

This program gets a result. Each function returns a status code: 0 is success. The result goes to the `out` pointer.

```c
#include <stdio.h>
#include <stdint.h>
#include "ricemath_steam.h"

int main(void)
{
    rm_steam_state s;
    int32_t code = rm_steam_region1(3.0, 300.0, &s, NULL);
    printf("code %d, h %.15g, rho %.15g\n", (int)code, s.h, s.rho);
    return 0;
}
```

```text
code 0, h 115.331273021438, rho 997.852940098482
```

This program shows an error. The call returns a code that is not 0. The detail struct tells which argument is wrong.

```c
#include <stdio.h>
#include <stdint.h>
#include "ricemath_steam.h"

int main(void)
{
    rm_steam_state s;
    rm_steam_error_detail d;
    int32_t code = rm_steam_region1(-1.0, 300.0, &s, &d);
    printf("code %d, kind %s, argument %d, field %s\n", (int)code,
           rm_steam_error_kind_name(code), code / 256 - 1, d.field);
    return 0;
}
```

```text
code 257, kind invalid_input, argument 0, field p
```

## Functions

Each function also exists as `rm_steam_<name>_f32`, with `float` arguments and results. The f32 call calculates in f64 and rounds each result once to f32. Each function takes the arguments, then `out` (where the result goes), then `detail` (an optional error struct, or `NULL`). Every example below runs inside `main` with `<stdio.h>`, `<stdint.h>` and `ricemath_steam.h` included.

| Function | What it gives |
| --- | --- |
| [`rm_steam_region1`](#region1) | Tells you the full state of liquid water. |
| [`rm_steam_region2`](#region2) | Tells you the full state of steam. |
| [`rm_steam_region3`](#region3) | Tells you the full state of dense water near the critical point. |
| [`rm_steam_region3_pt`](#region3pt) | Tells you the state of dense water near the critical point. |
| [`rm_steam_region5`](#region5) | Tells you the full state of very hot steam. |
| [`rm_steam_region5_ph`](#region5ph) | Tells you the state of very hot steam. |
| [`rm_steam_region5_ps`](#region5ps) | Tells you the state of very hot steam. |
| [`rm_steam_region_of`](#regionof) | Tells you which IF97 zone holds a point. |
| [`rm_steam_state_pt`](#statept) | Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.. |
| [`rm_steam_state_ph`](#stateph) | Tells you the state of water. |
| [`rm_steam_state_ps`](#stateps) | Tells you the state of water. |
| [`rm_steam_saturated_liquid`](#saturatedliquid) | Tells you the state of liquid water at its boiling point. |
| [`rm_steam_saturated_vapor`](#saturatedvapor) | Tells you the state of steam at its boiling point. |
| [`rm_steam_saturated_liquid_region3`](#saturatedliquidregion3) | Tells you the state of liquid water at its boiling point near the critical point. |
| [`rm_steam_saturated_vapor_region3`](#saturatedvaporregion3) | Tells you the state of steam at its boiling point near the critical point. |
| [`rm_steam_saturation_pressure`](#saturationpressure) | Tells you at which pressure water boils. |
| [`rm_steam_saturation_temperature`](#saturationtemperature) | Tells you at which temperature water boils. |
| [`rm_steam_saturation_pressure_slope`](#saturationpressureslope) | Tells you how fast the boiling pressure grows with the temperature. |
| [`rm_steam_saturation_temperature_slope`](#saturationtemperatureslope) | Tells you how fast the boiling temperature grows with the pressure. |
| [`rm_steam_vaporization_enthalpy`](#vaporizationenthalpy) | Tells you how much heat turns one kilogram of boiling water into steam. |
| [`rm_steam_b23_pressure`](#b23pressure) | Tells you the pressure on the line between steam and dense water. |
| [`rm_steam_b23_temperature`](#b23temperature) | Tells you the temperature on the line between steam and dense water. |
| [`rm_steam_thermal_coefficients_pt`](#thermalcoefficientspt) | Tells you three thermal coefficients of water or steam. |
| [`rm_steam_region5_thermal_coefficients`](#region5thermalcoefficients) | Tells you three thermal coefficients of very hot steam. |
| [`rm_steam_quality_ph`](#qualityph) | Tells you the share of steam in a boiling mixture by mass. |
| [`rm_steam_quality_ps`](#qualityps) | Tells you the share of steam in a boiling mixture by mass. |
| [`rm_steam_wet_properties_px`](#wetpropertiespx) | Tells you the volume. |
| [`rm_steam_viscosity`](#viscosity) | Tells you how thick the water or steam is. |
| [`rm_steam_thermal_conductivity_background`](#thermalconductivitybackground) | Tells you how well water or steam carries heat. |
| [`rm_steam_surface_tension`](#surfacetension) | Tells you how strongly the surface of liquid water pulls. |

| [`rm_steam_thermal_conductivity`](#thermalconductivity) | Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa. |
| [`rm_steam_thermal_conductivity_rho_t`](#thermalconductivityrhot) | The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3). |
| [`rm_steam_region2_metastable`](#region2metastable) | Tells you the state of single-phase metastable vapor below saturation. |
| [`rm_steam_dielectric_constant`](#dielectricconstant) | Tells you how strongly water responds to a static electric field, compared with a vacuum. |
| [`rm_steam_refractive_index`](#refractiveindex) | Tells you how much light slows down in water or steam, compared with a vacuum. |

### `region1`

- **In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.
- **Call:** `int32_t rm_steam_region1(double p, double t, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_region1_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 100 |
| `t` | `double` | K | temperature | from 273.15 to 623.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state_f32` with `float` fields. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`). The function does not check that the water is really liquid.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_region1(3.0, 300.0, &s, NULL);
printf("code %d, rho %.15g, h %.15g, w %.15g\n", (int)code, s.rho, s.h, s.w);
```

```text
code 0, rho 997.852940098482, h 115.331273021438, w 1507.73920966903
```

- **Method:** Evaluates the IF97 region 1 equation and its derivatives.

### `region2`

- **In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.
- **Call:** `int32_t rm_steam_region2(double p, double t, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_region2_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 100 |
| `t` | `double` | K | temperature | from 273.15 to 1073.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state_f32` with `float` fields. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`). The function does not check that the water is really steam.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_region2(1.0, 450.0, &s, NULL);
printf("code %d, rho %.15g, h %.15g, w %.15g\n", (int)code, s.rho, s.h, s.w);
```

```text
code 0, rho 5.19502560554833, h 2768.74219654233, w 497.856026667274
```

- **Method:** Evaluates the IF97 region 2 equation and its derivatives.

### `region3`

- **In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.
- **Call:** `int32_t rm_steam_region3(double rho, double t, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_region3_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `double` | kg/m³ | density | more than 0 |
| `t` | `double` | K | temperature | from 623.15 to 863.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state_f32` with `float` fields. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`). The function does not check the zone boundaries.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_region3(500.0, 650.0, &s, NULL);
printf("code %d, rho %.15g, h %.15g, w %.15g\n", (int)code, s.rho, s.h, s.w);
```

```text
code 0, rho 500, h 1863.43018983341, w 502.005553757805
```

- **Method:** Evaluates the IF97 region 3 equation and its derivatives.

### `region3_pt`

- **In plain words:** Tells you the state of dense water near the critical point, when you know pressure and temperature. You need it when you have no density.
- **Call:** `int32_t rm_steam_region3_pt(double p, double t, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_region3_pt_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | at most 100, on the region 3 side of the B23 line |
| `t` | `double` | K | temperature | from 647.096 to 863.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state_f32` with `float` fields. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_region3_pt(25.0, 650.0, &s, NULL);
printf("code %d, rho %.15g, h %.15g, w %.15g\n", (int)code, s.rho, s.h, s.w);
```

```text
code 0, rho 488.875052079091, h 1876.35912251696, w 478.980254654899
```

- **Method:** Finds the density in region 3 for the given pressure, then evaluates the region 3 equation.

### `region5`

- **In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.
- **Call:** `int32_t rm_steam_region5(double p, double t, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_region5_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 50 |
| `t` | `double` | K | temperature | from 1073.15 to 2273.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state_f32` with `float` fields. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: an input is NaN, infinite or not more than 0 (`InvalidInput`), an input is outside its range (`OutOfRange`), or the result is not a finite number (`NoValue`).
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_region5(1.0, 1500.0, &s, NULL);
printf("code %d, rho %.15g, h %.15g, w %.15g\n", (int)code, s.rho, s.h, s.w);
```

```text
code 0, rho 1.44453918225173, h 5218.86289276962, w 917.23462079585
```

- **Method:** Evaluates the IF97 region 5 equation and its derivatives.

### `region5_ph`

- **In plain words:** Tells you the state of very hot steam, when you know its pressure and enthalpy. You need it when enthalpy is the known value.
- **Call:** `int32_t rm_steam_region5_ph(double p, double h, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_region5_ph_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 50 |
| `h` | `double` | kJ/kg | specific enthalpy | inside the region 5 range |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state_f32` with `float` fields. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_region5_ph(1.0, 5000.0, &s, NULL);
printf("code %d, rho %.15g, h %.15g, w %.15g\n", (int)code, s.rho, s.h, s.w);
```

```text
code 0, rho 1.53088672254707, h 5000, w 892.809749078567
```

- **Method:** Solves the region 5 equation for the temperature that gives the enthalpy.

### `region5_ps`

- **In plain words:** Tells you the state of very hot steam, when you know its pressure and entropy. You need it when entropy is the known value.
- **Call:** `int32_t rm_steam_region5_ps(double p, double s, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_region5_ps_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 50 |
| `s` | `double` | kJ/(kg K) | specific entropy | inside the region 5 range |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state_f32` with `float` fields. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_region5_ps(1.0, 10.0, &s, NULL);
printf("code %d, rho %.15g, h %.15g, w %.15g\n", (int)code, s.rho, s.h, s.w);
```

```text
code 0, rho 1.1298362073773, h 6353.416648698, w 1029.46941002481
```

- **Method:** Solves the region 5 equation for the temperature that gives the entropy.

### `region_of`

- **In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.
- **Call:** `int32_t rm_steam_region_of(double p, double t, int32_t *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_region_of_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 100 (at most 50 when `t` is above 1073.15) |
| `t` | `double` | K | temperature | from 273.15 to 2273.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** An `int32_t` written to `out`: 1 (`RM_STEAM_REGION_1`, liquid), 2 (`RM_STEAM_REGION_2`, steam), 3 (`RM_STEAM_REGION_3`, dense fluid) or 5 (`RM_STEAM_REGION_5`, high-temperature steam). The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - In detail: an input is NaN, infinite or not more than 0, or an input is outside its range.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
int32_t r;
int32_t code = rm_steam_region_of(3.0, 300.0, &r, NULL);
printf("code %d, region %d\n", (int)code, (int)r);
```

```text
code 0, region 1
```

- **Method:** Compares the point with the saturation line, the B23 boundary and the temperature limits.

### `state_pt`

- **In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.
- **Call:** `int32_t rm_steam_state_pt(double p, double t, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_state_pt_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 100 (at most 50 when `t` is above 1073.15) |
| `t` | `double` | K | temperature | from 273.15 to 2273.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state_f32` with `float` fields. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - In detail: an input is NaN, infinite or not more than 0, an input is outside its range, or the point is in region 3. Region 3 needs the density, so use `region3` for it.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_state_pt(3.0, 300.0, &s, NULL);
printf("code %d, rho %.15g, h %.15g, w %.15g\n", (int)code, s.rho, s.h, s.w);
```

```text
code 0, rho 997.852940098482, h 115.331273021438, w 1507.73920966903
```

- **Method:** Finds the zone with `region_of`, then calls the function of that zone.

### `state_ph`

- **In plain words:** Tells you the state of water, when you know its pressure and enthalpy. You do not need to know the zone first.
- **Call:** `int32_t rm_steam_state_ph(double p, double h, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_state_ph_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 100 |
| `h` | `double` | kJ/kg | specific enthalpy | inside the one-phase range |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state_f32` with `float` fields. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_state_ph(3.0, 500.0, &s, NULL);
printf("code %d, rho %.15g, h %.15g, w %.15g\n", (int)code, s.rho, s.h, s.w);
```

```text
code 0, rho 945.58903994612, h 500, w 1529.30483153296
```

- **Method:** Solves for the temperature that gives the enthalpy, then calls the function of that zone.

### `state_ps`

- **In plain words:** Tells you the state of water, when you know its pressure and entropy. You do not need to know the zone first.
- **Call:** `int32_t rm_steam_state_ps(double p, double s, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_state_ps_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 100 |
| `s` | `double` | kJ/(kg K) | specific entropy | inside the one-phase range |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state_f32` with `float` fields. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_state_ps(3.0, 6.5, &s, NULL);
printf("code %d, rho %.15g, h %.15g, w %.15g\n", (int)code, s.rho, s.h, s.w);
```

```text
code 0, rho 12.5993490110143, h 2970.91840495456, w 554.167308261428
```

- **Method:** Solves for the temperature that gives the entropy, then calls the function of that zone.

### `saturated_liquid`

- **In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.
- **Call:** `int32_t rm_steam_saturated_liquid(double t, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_saturated_liquid_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | from 273.15 to 623.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state_f32` with `float` fields. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - In detail: `t` is NaN, infinite or not more than 0, or `t` is outside its range.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_saturated_liquid(373.15, &s, NULL);
printf("code %d, rho %.15g, h %.15g, w %.15g\n", (int)code, s.rho, s.h, s.w);
```

```text
code 0, rho 958.35427728589, h 419.099154997703, w 1545.09224919387
```

- **Method:** Finds the saturation pressure, then evaluates the liquid equation at that point.

### `saturated_vapor`

- **In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.
- **Call:** `int32_t rm_steam_saturated_vapor(double t, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_saturated_vapor_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | from 273.15 to 623.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state_f32` with `float` fields. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - In detail: `t` is NaN, infinite or not more than 0, or `t` is outside its range.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_saturated_vapor(373.15, &s, NULL);
printf("code %d, rho %.15g, h %.15g, w %.15g\n", (int)code, s.rho, s.h, s.w);
```

```text
code 0, rho 0.598135992525704, h 2675.57202922083, w 472.255949238944
```

- **Method:** Finds the saturation pressure, then evaluates the steam equation at that point.

### `saturated_liquid_region3`

- **In plain words:** Tells you the state of liquid water at its boiling point near the critical point, when you know the temperature. You need it above 623.15 K, where `saturated_liquid` stops.
- **Call:** `int32_t rm_steam_saturated_liquid_region3(double t, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_saturated_liquid_region3_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | from 623.15 to 647.0 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state_f32` with `float` fields. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_saturated_liquid_region3(640.0, &s, NULL);
printf("code %d, rho %.15g, h %.15g, w %.15g\n", (int)code, s.rho, s.h, s.w);
```

```text
code 0, rho 481.612172212413, h 1841.9840368939, w 409.348579990879
```

- **Method:** Evaluates the IF97 region 3 equation on the saturation line.

### `saturated_vapor_region3`

- **In plain words:** Tells you the state of steam at its boiling point near the critical point, when you know the temperature. You need it above 623.15 K, where `saturated_vapor` stops.
- **Call:** `int32_t rm_steam_saturated_vapor_region3(double t, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_saturated_vapor_region3_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | from 623.15 to 647.0 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state_f32` with `float` fields. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_saturated_vapor_region3(640.0, &s, NULL);
printf("code %d, rho %.15g, h %.15g, w %.15g\n", (int)code, s.rho, s.h, s.w);
```

```text
code 0, rho 177.40124274999, h 2394.41643509038, w 380.127891343093
```

- **Method:** Evaluates the IF97 region 3 equation on the saturation line.

### `saturation_pressure`

- **In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.
- **Call:** `int32_t rm_steam_saturation_pressure(double t, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_saturation_pressure_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | from 273.15 to 647.096 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`, in MPa. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - In detail: `t` is NaN, infinite or not more than 0, or `t` is outside its range.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_saturation_pressure(373.15, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 0.10141797792131
```

- **Method:** Evaluates the IF97 saturation equation.

### `saturation_temperature`

- **In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.
- **Call:** `int32_t rm_steam_saturation_temperature(double p, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_saturation_temperature_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | from 0.000611212 to 22.064 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`, in K. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - In detail: `p` is NaN, infinite or not more than 0, or `p` is outside its range.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_saturation_temperature(0.1, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 372.755918611338
```

- **Method:** Solves the IF97 saturation equation for the temperature.

### `saturation_pressure_slope`

- **In plain words:** Tells you how fast the boiling pressure grows with the temperature, when you know the temperature. You need it to estimate the boiling pressure at a nearby temperature.
- **Call:** `int32_t rm_steam_saturation_pressure_slope(double t, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_saturation_pressure_slope_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | from 273.15 to 647.096 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`, in MPa/K. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_saturation_pressure_slope(300.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 0.000207883881341644
```

- **Method:** Evaluates the derivative of the IF97 saturation equation.

### `saturation_temperature_slope`

- **In plain words:** Tells you how fast the boiling temperature grows with the pressure, when you know the pressure. You need it to estimate the boiling point at a nearby pressure.
- **Call:** `int32_t rm_steam_saturation_temperature_slope(double p, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_saturation_temperature_slope_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | from 0.000611212 to 22.064 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`, in K/MPa. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_saturation_temperature_slope(1.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 43.4553897489188
```

- **Method:** Evaluates the derivative of the IF97 saturation equation, solved for the temperature.

### `vaporization_enthalpy`

- **In plain words:** Tells you how much heat turns one kilogram of boiling water into steam, when you know the temperature. You need it to size a boiler or a condenser.
- **Call:** `int32_t rm_steam_vaporization_enthalpy(double t, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_vaporization_enthalpy_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | from 273.15 to 623.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`, in kJ/kg. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_vaporization_enthalpy(300.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 2437.31801749492
```

- **Method:** Takes the difference of the saturated steam and saturated liquid enthalpies.

### `b23_pressure`

- **In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.
- **Call:** `int32_t rm_steam_b23_pressure(double t, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_b23_pressure_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | from 623.15 to 863.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`, in MPa. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_b23_pressure(623.15, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 16.5291642526216
```

- **Method:** Evaluates the IF97 B23 equation.

### `b23_temperature`

- **In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.
- **Call:** `int32_t rm_steam_b23_temperature(double p, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_b23_temperature_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | from 16.5291643 to 100 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`, in K. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: `p` is NaN, infinite or not more than 0, `p` is outside its range, or the result is not finite.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_b23_temperature(25.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 676.810485906927
```

- **Method:** Evaluates the inverse of the IF97 B23 equation.

### `thermal_coefficients_pt`

- **In plain words:** Tells you three thermal coefficients of water or steam, when you know pressure and temperature. You need them for expansion and throttling.
- **Call:** `int32_t rm_steam_thermal_coefficients_pt(double p, double t, double (*out)[3], rm_steam_error_detail *detail);` Single precision: `rm_steam_thermal_coefficients_pt_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 100 (at most 50 when `t` is above 1073.15) |
| `t` | `double` | K | temperature | from 273.15 to 2273.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double[3]` written to `out`: alpha, kappa, mu (the three thermal coefficients). The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double a[3];
int32_t code = rm_steam_thermal_coefficients_pt(3.0, 300.0, &a, NULL);
printf("code %d, %.15g %.15g %.15g\n", (int)code, a[0], a[1], a[2]);
```

```text
code 0, 0.000277354533426613 0.000446382122802194 -0.220168608596881
```

- **Method:** Finds the zone, then evaluates the derivatives of its equation.

### `region5_thermal_coefficients`

- **In plain words:** Tells you three thermal coefficients of very hot steam, when you know its pressure and temperature. You need them for expansion and throttling.
- **Call:** `int32_t rm_steam_region5_thermal_coefficients(double p, double t, double (*out)[3], rm_steam_error_detail *detail);` Single precision: `rm_steam_region5_thermal_coefficients_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 50 |
| `t` | `double` | K | temperature | from 1073.15 to 2273.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double[3]` written to `out`: alpha, kappa, mu (the three thermal coefficients). The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double a[3];
int32_t code = rm_steam_region5_thermal_coefficients(1.0, 1500.0, &a, NULL);
printf("code %d, %.15g %.15g %.15g\n", (int)code, a[0], a[1], a[2]);
```

```text
code 0, 0.000668410655509439 1.00003745695254 0.691736126507061
```

- **Method:** Evaluates the derivatives of the IF97 region 5 equation.

### `quality_ph`

- **In plain words:** Tells you the share of steam in a boiling mixture by mass, when you know pressure and enthalpy. You need it to see how wet steam is.
- **Call:** `int32_t rm_steam_quality_ph(double p, double h, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_quality_ph_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | from 0.000611212 to 22.064 |
| `h` | `double` | kJ/kg | specific enthalpy | between the saturated liquid and the saturated steam |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`, in kg/kg, from 0 to 1. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_quality_ph(1.0, 1500.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 0.366016543532429
```

- **Method:** Compares the enthalpy with the saturated liquid and steam enthalpies.

### `quality_ps`

- **In plain words:** Tells you the share of steam in a boiling mixture by mass, when you know pressure and entropy. You need it to see how wet steam is.
- **Call:** `int32_t rm_steam_quality_ps(double p, double s, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_quality_ps_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | from 0.000611212 to 22.064 |
| `s` | `double` | kJ/(kg K) | specific entropy | between the saturated liquid and the saturated steam |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`, in kg/kg, from 0 to 1. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_quality_ps(1.0, 5.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 0.643548405925001
```

- **Method:** Compares the entropy with the saturated liquid and steam entropies.

### `wet_properties_px`

- **In plain words:** Tells you the volume, energy, enthalpy and entropy of a boiling mixture, when you know pressure and steam share. You need it for wet steam.
- **Call:** `int32_t rm_steam_wet_properties_px(double p, double x, double (*out)[4], rm_steam_error_detail *detail);` Single precision: `rm_steam_wet_properties_px_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
| `x` | `double` | none | steam share by mass | no unit, from 0 to 1 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double[4]` written to `out`: v (m³/kg), u (kJ/kg), h (kJ/kg), s (kJ/(kg K)). The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double a[4];
int32_t code = rm_steam_wet_properties_px(1.0, 0.5, &a, NULL);
printf("code %d, %.15g %.15g %.15g %.15g\n", (int)code, a[0], a[1], a[2], a[3]);
```

```text
code 0, 0.0977380590363968 1672.16313197364 1769.90119101004 4.36170517362565
```

- **Method:** Mixes the saturated liquid and steam values by the steam share.

### `viscosity`

- **In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.
- **Call:** `int32_t rm_steam_viscosity(double rho, double t, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_viscosity_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `double` | kg/m³ | density | 0 or more |
| `t` | `double` | K | temperature | from 273.15 to 1173.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`, in Pa s. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: `rho` is NaN, infinite or negative, `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_viscosity(1000.0, 300.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 0.000853131452479611
```

- **Method:** Evaluates the IAPWS 2008 viscosity equation.

### `thermal_conductivity_background`

- **In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.
- **Call:** `int32_t rm_steam_thermal_conductivity_background(double rho, double t, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_thermal_conductivity_background_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `double` | kg/m³ | density | 0 or more |
| `t` | `double` | K | temperature | from 273.15 to 1173.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`, in W/(m K). The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NO_VALUE` (kind 3): the result is not a finite number. Move the input away from the edge of its range.
  - In detail: `rho` is NaN, infinite or negative, `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_thermal_conductivity_background(1000.0, 300.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 0.613784751507614
```

- **Method:** Evaluates the IAPWS conductivity equation without the critical enhancement.

### `surface_tension`

- **In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.
- **Call:** `int32_t rm_steam_surface_tension(double t, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_surface_tension_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | from 273.15 to 647.096 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`, in N/m. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - In detail: `t` is NaN, infinite or not more than 0, or `t` is outside its range.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_surface_tension(300.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 0.0716859625271626
```

- **Method:** Evaluates the IAPWS surface tension equation.

### `thermal_conductivity`

- **In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.
- **Call:** `int32_t rm_steam_thermal_conductivity(double p, double t, double *out, rm_steam_error_detail *detail);`
  Single precision: `rm_steam_thermal_conductivity_f32` uses `float` inputs and a `float` output. Computation uses f64 and rounds once.
- **Inputs:** `p` in MPa, greater than 0 and at most 100 through 1073.15 K, or at most 50 above it; `t` in K, from 273.15 to 1173.15. `out` points to one result and must not be null. `detail` may be null. The caller owns both buffers.
- **Result:** A `double` in W/(m K). Status 0 means success. The function writes `out` only on success.
- **Errors:** Nonfinite inputs or nonpositive pressure or temperature give `RM_STEAM_INVALID_INPUT`. Inputs outside the stated domain give `RM_STEAM_OUT_OF_RANGE`; a nonfinite result gives `RM_STEAM_NO_VALUE`. A null `out` gives `RM_STEAM_NULL_POINTER`. The code gives the C argument position; `detail` names the core input. Checks follow input order.
- **Example:**

```c
double x;
int32_t code = rm_steam_thermal_conductivity(20.0, 620.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 0.481485195101999
```

- **Method:** Evaluates the IAPWS R15-11 industrial equation, including the critical enhancement. Region 5 uses the background value.

### `thermal_conductivity_rho_t`

- **In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).
- **Call:** `int32_t rm_steam_thermal_conductivity_rho_t(double rho, double t, double *out, rm_steam_error_detail *detail);`
  Single precision: `rm_steam_thermal_conductivity_rho_t_f32` uses `float` inputs and a `float` output. Computation uses f64 and rounds once.
- **Inputs:** `rho` in kg/m³, greater than 0; `t` in K, from 623.15 to 863.15. The state must yield finite region 3 properties. `out` points to one result and must not be null. `detail` may be null. The caller owns both buffers.
- **Result:** A `double` in W/(m K). Status 0 means success. The function writes `out` only on success.
- **Errors:** Nonfinite inputs or nonpositive density or temperature give `RM_STEAM_INVALID_INPUT`. Inputs outside the stated domain give `RM_STEAM_OUT_OF_RANGE`; a nonfinite result gives `RM_STEAM_NO_VALUE`. A null `out` gives `RM_STEAM_NULL_POINTER`. The code gives the C argument position; `detail` names the core input. Checks follow input order.
- **Example:**

```c
double x;
int32_t code = rm_steam_thermal_conductivity_rho_t(222.0, 647.35, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 0.366879411034815
```

- **Method:** Evaluates the IAPWS R15-11 industrial equation with a region 3 state from density and temperature.

### `region2_metastable`

- **In plain words:** Tells you the state of single-phase metastable vapor below saturation.
- **Call:** `int32_t rm_steam_region2_metastable(double p, double t, rm_steam_state *out, rm_steam_error_detail *detail);`
  Single precision: `rm_steam_region2_metastable_f32` uses `float` inputs and `rm_steam_state_f32`. Computation uses f64 and rounds once.
- **Inputs:** `p` in MPa, from 0.000611657 to 10; `t` in K, from the 5% equilibrium moisture line to saturation at that pressure. Bounds are inclusive. `out` points to one result and must not be null. `detail` may be null. The caller owns both buffers.
- **Result:** An `rm_steam_state`, with the same fields and units as `region2`. The example prints enthalpy in kJ/kg. Status 0 means success. The function writes `out` only on success.
- **Errors:** Nonfinite inputs or nonpositive pressure or temperature give `RM_STEAM_INVALID_INPUT`. Inputs outside the stated domain give `RM_STEAM_OUT_OF_RANGE`; a nonfinite result gives `RM_STEAM_NO_VALUE`. A null `out` gives `RM_STEAM_NULL_POINTER`. The code gives the C argument position; `detail` names the core input. Checks follow input order.
- **Example:**

```c
rm_steam_state x;
int32_t code = rm_steam_region2_metastable(1.0, 450.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x.h);
```

```text
code 0, 2768.81115111692
```

- **Method:** Evaluates the IF97 supplementary metastable vapor equation. Use `state_pt` for equilibrium states.

### `dielectric_constant`

- **In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.
- **Call:** `int32_t rm_steam_dielectric_constant(double t, double rho, double *out, rm_steam_error_detail *detail);`
  Single precision: `rm_steam_dielectric_constant_f32` uses `float` inputs and a `float` output. Computation uses f64 and rounds once.
- **Inputs:** `t` in K, from 238 to 873; `rho` in kg/m³, from 0 to 1300. `out` points to one result and must not be null. `detail` may be null. The caller owns both buffers.
- **Result:** A `double`: relative permittivity, without units. Status 0 means success. The function writes `out` only on success.
- **Errors:** Nonfinite inputs, nonpositive temperature or negative density give `RM_STEAM_INVALID_INPUT`. Inputs outside the stated domain give `RM_STEAM_OUT_OF_RANGE`; a nonfinite result gives `RM_STEAM_NO_VALUE`. A null `out` gives `RM_STEAM_NULL_POINTER`. The code gives the C argument position; `detail` names the core input. Checks follow input order.
- **Example:**

```c
double x;
int32_t code = rm_steam_dielectric_constant(300.0, 997.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 77.7840616258177
```

- **Method:** Evaluates the IAPWS R8-97 dielectric equation. Pass mass density directly; IF97 density can differ slightly from the IAPWS-95 density used by the release.

### `refractive_index`

- **In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.
- **Call:** `int32_t rm_steam_refractive_index(double t, double rho, double wavelength, double *out, rm_steam_error_detail *detail);`
  Single precision: `rm_steam_refractive_index_f32` uses `float` inputs and a `float` output. Computation uses f64 and rounds once.
- **Inputs:** `t` in K, from 261.15 to 773.15; `rho` in kg/m³, from 0 to 1060; vacuum `wavelength` in micrometres, from 0.2 to 1.1. `out` points to one result and must not be null. `detail` may be null. The caller owns both buffers.
- **Result:** A `double`: refractive index relative to vacuum, without units. Status 0 means success. The function writes `out` only on success.
- **Errors:** Nonfinite inputs, nonpositive temperature or wavelength, or negative density give `RM_STEAM_INVALID_INPUT`. Inputs outside the stated domain give `RM_STEAM_OUT_OF_RANGE`; a nonfinite result gives `RM_STEAM_NO_VALUE`. A null `out` gives `RM_STEAM_NULL_POINTER`. The code gives the C argument position; `detail` names the core input. Checks follow input order.
- **Example:**

```c
double x;
int32_t code = rm_steam_refractive_index(273.15, 999.84, 0.589, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 1.33434342009622
```

- **Method:** Evaluates the IAPWS R9-97 Lorentz-Lorenz equation. Pass mass density directly; IF97 density can differ slightly from the IAPWS-95 density used by the release.

### `state_px`

- **In plain words:** Tells you the state of wet steam, when you know its pressure and its vapor mass fraction (quality).
- **Call:** `int32_t rm_steam_state_px(double p, double x, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_state_px_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most the critical pressure |
| `x` | `double` | 1 | vapor mass fraction | from 0 to 1 |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv`, `w` as for `state_ps`. Single precision: `rm_steam_state_f32`. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite, not a valid code or name, or a pair that is not supported. Give a finite number and a valid pair.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` (or a text argument) is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_state_px(1.0, 0.5, &s, NULL);
printf("code %d, t %.15g, rho %.15g, h %.15g\n", (int)code, s.t, s.rho, s.h);
```

```text
code 0, t 453.035632391467, rho 10.2314288810218, h 1769.90119101004
```

- **Method:** Calls the Rust function of the same name; the results are the same.

### `state_tx`

- **In plain words:** Tells you the state of wet steam, when you know its temperature and its vapor mass fraction (quality).
- **Call:** `int32_t rm_steam_state_tx(double t, double x, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_state_tx_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | from 273.15 to the critical temperature |
| `x` | `double` | 1 | vapor mass fraction | from 0 to 1 |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv`, `w` as for `state_ps`. Single precision: `rm_steam_state_f32`. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite, not a valid code or name, or a pair that is not supported. Give a finite number and a valid pair.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` (or a text argument) is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_state_tx(400.0, 0.5, &s, NULL);
printf("code %d, t %.15g, rho %.15g, h %.15g\n", (int)code, s.t, s.rho, s.h);
```

```text
code 0, t 400, rho 2.73450535333607, h 1624.3290377206
```

- **Method:** Calls the Rust function of the same name; the results are the same.

### `state_tv`

- **In plain words:** Tells you the state of water, when you know its temperature and specific volume.
- **Call:** `int32_t rm_steam_state_tv(double t, double v, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_state_tv_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | inside the range of the release |
| `v` | `double` | m³/kg | specific volume | more than 0 |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv`, `w` as for `state_ps`. Single precision: `rm_steam_state_f32`. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite, not a valid code or name, or a pair that is not supported. Give a finite number and a valid pair.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` (or a text argument) is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_state_tv(300.0, 0.001, &s, NULL);
printf("code %d, t %.15g, rho %.15g, h %.15g\n", (int)code, s.t, s.rho, s.h);
```

```text
code 0, t 300, rho 999.999999999918, h 119.772935482357
```

- **Method:** Calls the Rust function of the same name; the results are the same.

### `state_trho`

- **In plain words:** Tells you the state of water, when you know its temperature and density.
- **Call:** `int32_t rm_steam_state_trho(double t, double rho, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_state_trho_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | inside the range of the release |
| `rho` | `double` | kg/m³ | density | more than 0 |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv`, `w` as for `state_ps`. Single precision: `rm_steam_state_f32`. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite, not a valid code or name, or a pair that is not supported. Give a finite number and a valid pair.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` (or a text argument) is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_state_trho(300.0, 1000.0, &s, NULL);
printf("code %d, t %.15g, rho %.15g, h %.15g\n", (int)code, s.t, s.rho, s.h);
```

```text
code 0, t 300, rho 999.999999999918, h 119.772935482357
```

- **Method:** Calls the Rust function of the same name; the results are the same.

### `state_pv`

- **In plain words:** Tells you the state of water, when you know its pressure and specific volume.
- **Call:** `int32_t rm_steam_state_pv(double p, double v, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_state_pv_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 100 |
| `v` | `double` | m³/kg | specific volume | more than 0 |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv`, `w` as for `state_ps`. Single precision: `rm_steam_state_f32`. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite, not a valid code or name, or a pair that is not supported. Give a finite number and a valid pair.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` (or a text argument) is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_state_pv(1.0, 0.001, &s, NULL);
printf("code %d, t %.15g, rho %.15g, h %.15g\n", (int)code, s.t, s.rho, s.h);
```

```text
code 0, t 284.468099014877, rho 999.999999999981, h 48.5190807512154
```

- **Method:** Calls the Rust function of the same name; the results are the same.

### `state_hs`

- **In plain words:** Tells you the state of water, when you know its specific enthalpy and specific entropy.
- **Call:** `int32_t rm_steam_state_hs(double h, double s, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_state_hs_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | `double` | kJ/kg | specific enthalpy | inside the range of the release |
| `s` | `double` | kJ/(kg K) | specific entropy | inside the range of the release |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv`, `w` as for `state_ps`. Single precision: `rm_steam_state_f32`. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite, not a valid code or name, or a pair that is not supported. Give a finite number and a valid pair.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` (or a text argument) is null. Give a valid pointer.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_state_hs(2970.91840495456, 6.5, &s, NULL);
printf("code %d, t %.15g, rho %.15g, h %.15g\n", (int)code, s.t, s.rho, s.h);
```

```text
code 0, t 564.0369855439, rho 12.5993490110147, h 2970.91840495457
```

- **Method:** Calls the Rust function of the same name; the results are the same.

### `state_ts`

- **In plain words:** Tells you the state of water, when you know its temperature and specific entropy. Two pressures can fit; then the call fails with the kind `ambiguous` and `detail` holds both pressures.
- **Call:** `int32_t rm_steam_state_ts(double t, double s, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_state_ts_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | inside the range of the release |
| `s` | `double` | kJ/(kg K) | specific entropy | inside the range of the release |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv`, `w` as for `state_ps`. Single precision: `rm_steam_state_f32`. The function returns the status code (0 on success). `out` is written only on code 0.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite, not a valid code or name, or a pair that is not supported. Give a finite number and a valid pair.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` (or a text argument) is null. Give a valid pointer.
  - "ambiguous" (the code of the fault, with flags 8 and 16 set in `detail`): two pressures fit. `expected_value` and `found_value` of `detail` hold both pressures. Use `pressures_ts` and choose one.
- **Example:**

```c
rm_steam_state s;
int32_t code = rm_steam_state_ts(500.0, 6.5, &s, NULL);
printf("code %d, t %.15g, rho %.15g, h %.15g\n", (int)code, s.t, s.rho, s.h);
```

```text
code 0, t 500, rho 8.40152938497962, h 2853.38583809966
```

- **Method:** Calls the Rust function of the same name; the results are the same.

### `pressures_ts`

- **In plain words:** Tells you the pressures that fit a temperature and a specific entropy. The second place is NaN when there is one root.
- **Call:** `int32_t rm_steam_pressures_ts(double t, double s, double (*out)[2], rm_steam_error_detail *detail);` Single precision: `rm_steam_pressures_ts_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | inside the range of the release |
| `s` | `double` | kJ/(kg K) | specific entropy | inside the range of the release |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double[2]` written to `out`: both pressures in MPa. The second place is NaN when there is one root. The function returns the status code (0 on success).
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite, not a valid code or name, or a pair that is not supported. Give a finite number and a valid pair.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` (or a text argument) is null. Give a valid pointer.
  - "ambiguous" (the code of the fault, with flags 8 and 16 set in `detail`): two pressures fit. `expected_value` and `found_value` of `detail` hold both pressures. Use `pressures_ts` and choose one.
- **Example:**

```c
double x[2];
int32_t code = rm_steam_pressures_ts(500.0, 6.5, &x, NULL);
printf("code %d, %.15g\n", (int)code, x[0]);
```

```text
code 0, 1.77771523435052
```

- **Method:** Calls the Rust function of the same name; the results are the same.

### `steam_state`

- **In plain words:** Gives all properties of water or steam at a pressure and a temperature, with the phase, in one record. You do not need to join small functions.
- **Call:** `int32_t rm_steam_steam_state(double p, double t, rm_steam_whole_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_steam_state_f32` with `float` inputs and `rm_steam_whole_state_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 100 (at most 50 when `t` is above 1073.15) |
| `t` | `double` | K | temperature | from 273.15 to 1173.15 |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. The inputs are plain numbers; a caller with measured inputs uses `rm_steam_state_pt_u`, `rm_steam_saturation_temperature_u` and the other `_u` functions.

- **Result:** An `rm_steam_whole_state` written to `out`: `phase` (`RM_STEAM_PHASE_LIQUID` 1, `RM_STEAM_PHASE_VAPOR` 2 or `RM_STEAM_PHASE_SUPERCRITICAL` 3), `region` (1, 2, 3 or 5), `state` (an `rm_steam_state`), `saturation_temperature` (K), `saturation_pressure` (MPa), `difference_to_saturation` (K; above 0 is superheat), `viscosity` (Pa s) and `thermal_conductivity` (W/(m K)). A field that can be absent is the value, NaN when absent, with an `int32_t` flag `has_<field>` (1 when it has a value, else 0): `has_saturation_temperature`, `has_saturation_pressure`, `has_difference_to_saturation`, `has_thermal_conductivity`. The function returns the status code (0 on success) and writes `out` only on success.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite or not more than 0. The detail names `p` or `t`. Give a finite number.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits, or the point is in region 3 below 647.096 K (it needs the density). Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` is null. Give a valid pointer.
- **Example:**

```c
rm_steam_whole_state w;
int32_t code = rm_steam_steam_state(1.0, 300.0, &w, NULL);
printf("code %d, phase %d, region %d, %.9g, has_sat %d\n", (int)code, (int)w.phase, (int)w.region, w.state.rho, (int)w.has_saturation_temperature);
```

```text
code 0, phase 1, region 1, 996.96032, has_sat 1
```

- **Method:** Calls the Rust function `whole_task::steam_state`; the results are the same.

### `ionization_pkw`

- **In plain words:** Tells you the ionization constant of water as pKw, when you know temperature and density.
- **Call:** `int32_t rm_steam_ionization_pkw(double t, double rho, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_ionization_pkw_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | from 273.15 to 1273.15 |
| `rho` | `double` | kg/m³ | density | inside the density limits of the release |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`. Status 0 means success. The function writes `out` only on success.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite, not a valid code or name, or a pair that is not supported. Give a finite number and a valid pair.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` (or a text argument) is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_ionization_pkw(300.0, 1000.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 13.906672285188
```

- **Method:** Calls the Rust function of the same name; the results are the same.

### `ionization_pkw_pt`

- **In plain words:** Tells you the ionization constant of water as pKw, when you know pressure and temperature.
- **Call:** `int32_t rm_steam_ionization_pkw_pt(double p, double t, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_ionization_pkw_pt_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 1000 |
| `t` | `double` | K | temperature | from 273.15 to 1273.15 |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`. Status 0 means success. The function writes `out` only on success.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite, not a valid code or name, or a pair that is not supported. Give a finite number and a valid pair.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` (or a text argument) is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_ionization_pkw_pt(0.1, 300.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 13.933654504594
```

- **Method:** Calls the Rust function of the same name; the results are the same.

### `ionization_pkw_saturated_liquid`

- **In plain words:** Tells you the ionization constant of water as pKw, for saturated liquid at a temperature.
- **Call:** `int32_t rm_steam_ionization_pkw_saturated_liquid(double t, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_ionization_pkw_saturated_liquid_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `double` | K | temperature | from 273.15 to the critical temperature |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`. Status 0 means success. The function writes `out` only on success.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite, not a valid code or name, or a pair that is not supported. Give a finite number and a valid pair.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` (or a text argument) is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_ionization_pkw_saturated_liquid(300.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 13.9339927780336
```

- **Method:** Calls the Rust function of the same name; the results are the same.

### `neutral_ph`

- **In plain words:** Tells you the pH of neutral water, when you know pressure and temperature.
- **Call:** `int32_t rm_steam_neutral_ph(double p, double t, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_neutral_ph_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 1000 |
| `t` | `double` | K | temperature | from 273.15 to 1273.15 |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`. Status 0 means success. The function writes `out` only on success.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite, not a valid code or name, or a pair that is not supported. Give a finite number and a valid pair.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` (or a text argument) is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_neutral_ph(0.1, 300.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 6.96682725229701
```

- **Method:** Calls the Rust function of the same name; the results are the same.

### `property`

- **In plain words:** Gives any property of water from two inputs. Properties are integer codes: 0 temperature, 1 pressure, 2 enthalpy, 3 entropy, 4 volume, 5 density, 6 internal energy, 7 cp, 8 cv, 9 speed of sound, 10 quality, 11 viscosity, 12 thermal conductivity, 13 surface tension, 14 Prandtl number.
- **Call:** `int32_t rm_steam_property(int32_t output, int32_t input1, double value1, int32_t input2, double value2, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_property_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `output` | `int32_t` | 1 | code of the wanted property | 0 to 14 |
| `input1, input2` | `int32_t` | 1 | codes of the two known properties | a pair that the library supports |
| `value1, value2` | `double` | unit of the property | values of the two known properties | inside the limits of that pair |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`. Status 0 means success. The function writes `out` only on success.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite, not a valid code or name, or a pair that is not supported. Give a finite number and a valid pair.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` (or a text argument) is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_property(2, 1, 3.0, 0, 400.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 534.835435975498
```

- **Method:** Calls the Rust function of the same name; the results are the same.

### `property_text`

- **In plain words:** Gives any property of water from two inputs. Properties are given as text, for example `h`, `p`, `t`, `s` or a full name such as `enthalpy`. The case does not matter.
- **Call:** `int32_t rm_steam_property_text(const char *output, const char *input1, double value1, const char *input2, double value2, double *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_property_text_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `output` | `const char *` | text | name of the wanted property | a valid name |
| `input1, input2` | `const char *` | text | names of the two known properties | a pair that the library supports |
| `value1, value2` | `double` | unit of the property | values of the two known properties | inside the limits of that pair |

  `out` must not be null. `detail` may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** A `double` written to `out`. Status 0 means success. The function writes `out` only on success.
- **Errors:** the return value is the code `kind + 256 * (position + 1)`.
  - `RM_STEAM_INVALID_INPUT` (kind 1): an input is NaN, infinite, not a valid code or name, or a pair that is not supported. Give a finite number and a valid pair.
  - `RM_STEAM_OUT_OF_RANGE` (kind 2): an input is outside its limits. Give a value inside the limits of the Inputs table.
  - `RM_STEAM_NULL_POINTER` (kind 4): `out` (or a text argument) is null. Give a valid pointer.
- **Example:**

```c
double x;
int32_t code = rm_steam_property_text("h", "p", 3.0, "t", 400.0, &x, NULL);
printf("code %d, %.15g\n", (int)code, x);
```

```text
code 0, 534.835435975498
```

- **Method:** Calls the Rust function of the same name; the results are the same.

## Bulk call for a whole column

`rm_steam_call_batch` (header `ricemath_steam_bulk.h`) runs one function on a whole column of
rows. `rm_steam_function_id` gives the id of a function name (-4 for an unknown name),
`rm_steam_function_shape` gives its number of inputs and results. The Rust form is `call_batch`.
See the guide [bulk-data.md](guide/bulk-data.md).

`rm_steam_call_batch_stats` makes the bulk statistics in the same call (the Rust form is `call_batch_stats`): see the guide. They describe the results of the formula, not the uncertainty of the inputs; a failed row is counted and left out.

## Optional uncertainty header

`include/ricemath_steam_uncertain.h` is optional and includes the plain header, which is unchanged. It defines `rm_measured`, `rm_measured_out`, `rm_measured_f32` and `rm_measured_out_f32`, each in its own guard (`RM_MEASURED_DEFINED` and the like), so a header of another ricemath library can define the same type in either order. Frozen sizes: 16, 24, 8 and 12 bytes; `note` is at offset 16 and 8.

A note is 0 (nothing to report) or `kind + 256 * (input position + 1)`: kind 1 `near_limit`, kind 2 `unavailable` (value and `std_dev` are NaN). A call with a note returns status 0. `rm_steam_note_text(note)` returns a static text; never free it. New status kinds: 7 `invalid_std_dev`, 8 `uncertain_unsupported`; kinds 0 to 6 are unchanged.

Binding inventories list `rm_steam_note_text` as excluded, reason "uncertain call, next rows".

### Propagation calls

Each in-scope function has `rm_steam_<name>_propagate` and `rm_steam_<name>_propagate_f32` in `ricemath_steam_uncertain.h`. The arguments are `const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail`. The inputs keep the plain order (also for `_f32`: the arrays are doubles, rounded to float once). `corr` is NULL (identity) or n by n row-major; `out_grad` is NULL or outputs by n row-major (output by input). A state has 10 outputs in the order of `rm_steam_state`, thermal coefficients 3, wet properties 4, other calls 1. Outputs are written only on status 0. A negative, infinite or NaN `std_dev` gives kind 7 with the input position and its name in the detail; a bad correlation matrix gives kind 1 at position 2 with field `corr`; a call that leaves no output gives kind 3; plain input errors are the plain codes. An unavailable output has note kind 2 and NaN value, `std_dev` and gradient.

## Errors

Each function returns an `int32_t`. 0 is success. Any other value is `kind + 256 * (position + 1)`. The position is the zero-based position of the wrong argument. The code is the kind alone when no argument is at fault.

| Kind | Macro | Name |
| --- | --- | --- |
| 1 | `RM_STEAM_INVALID_INPUT` | `invalid_input` |
| 2 | `RM_STEAM_OUT_OF_RANGE` | `out_of_range` |
| 3 | `RM_STEAM_NO_VALUE` | `no_value` |
| 4 | `RM_STEAM_NULL_POINTER` | `null_pointer` |
| 5 | `RM_STEAM_PANIC` | `panic` |
| 6 | `RM_STEAM_UNKNOWN_ERROR` | `unknown_error` |

- `int32_t rm_steam_error_kind(int32_t code)` gives the kind.
- `rm_steam_error_kind_name(code)` gives its static name. Never free it.
- `rm_steam_version()` gives the version of the library as a static string.
- The struct `rm_steam_error_detail` has `field` (the name of the wrong argument, 32 bytes) and `reason` (a text, 128 bytes). All is zero on success. Use one struct for each call in progress.
- A panic does not cross the C boundary. It gives kind 5.

## Number types

C offers the plain `double` functions, `_f32` for `float` inputs and results,
`_ratio` for exact ratio inputs, and `_i64` for signed integer inputs.
An `int32_t` fits in `_i64` without loss. Use `_i64` because C silently converts an
`int64_t` to `double`, even when the integer is above 2^53 and loses a digit.
The library rejects an integer that `double` cannot hold exactly, including 2^53 + 1.

`rm_ratio` has two `int64_t` fields, `num` and `den`. The denominator must not be zero;
a negative denominator is allowed. Ratios are rounded once to `double` for these
rounded formulas. An integral ratio must also fit exactly in `double`.
Every ratio form currently in the index is rounded: its output keeps the plain C type,
including state records, region codes, and fixed-size output arrays. There are no exact
result formulas in the current index; no rounded result is advertised as an exact ratio.
The library allocates no memory for these forms. Existing error codes and caller-owned
details apply, and an error leaves the output unchanged.

For example, `rm_steam_region_of(3.0, 300.0, &region, NULL)`,
`rm_steam_region_of_f32(3.0f, 300.0f, &region, NULL)`,
`rm_steam_region_of_ratio((rm_ratio){3, 1}, (rm_ratio){300, 1}, &region, NULL)`,
and `rm_steam_region_of_i64(3, 300, &region, NULL)` each return status 0 and
write the region code `1`. The `_f32` region result is an integer classification;
functions with real results write `float` or a record of `float` fields.

```c
int32_t region = 0;
rm_steam_region_of(3.0, 300.0, &region, NULL);
printf("%d ", region);
rm_steam_region_of_f32(3.0f, 300.0f, &region, NULL);
printf("%d ", region);
rm_steam_region_of_ratio((rm_ratio){3, 1}, (rm_ratio){300, 1}, &region, NULL);
printf("%d ", region);
rm_steam_region_of_i64(3, 300, &region, NULL);
printf("%d\n", region);
```

```text
1 1 1 1
```

The following index entries have no C scalar forms:

- `batch_kernel`: selects the Rust kernel and has no real input.
- `force_scalar_kernel`: controls the Rust kernel and has no real input.
- `b23_pressure_batch`: Rust slice inputs and caller scratch are outside this C binding.
- `b23_temperature_batch`: Rust slice inputs and caller scratch are outside this C binding.
- `saturation_pressure_batch`: Rust slice inputs and caller scratch are outside this C binding.
- `saturation_temperature_batch`: Rust slice inputs and caller scratch are outside this C binding.
- `state_from`: use the existing C property selector calls for the desired state properties.
- `call_batch`: bulk records keep their declared float fields; use its existing `_f32` call.
- `call_batch_stats`: nested statistics and buffers keep their declared `double` fields.
- `status_code`: an integer status helper with no real input.
- `find`: a Rust lookup helper with no real input.
- `merge_statistics`: merges statistics records and has no scalar real input.

- `double` for the normal functions and `float` for `_f32`. `int32_t` for codes and the region.
- Units: pressure MPa, temperature K, density kg/m³, volume m³/kg, energy and enthalpy kJ/kg, entropy and heat capacity kJ/(kg K), speed of sound m/s, viscosity Pa s, conductivity W/(m K), surface tension N/m.
- The struct `rm_steam_state` has ten `double` fields in this order: `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv`, `w`. `rm_steam_state_f32` has `float` fields.
- A non-null pointer must be aligned, valid for one write, and must not overlap another argument. The library has no state: calls run at the same time when each uses its own `out` and `detail`.

## Accuracy

The C library has no formula of its own. It calls the Rust crate, and each result has the same bits as the Rust result. A test replays every row of the validation set (f64 and f32) through the C functions and compares the bits: the largest difference is zero.
The error of the formulas against high-precision reference values is in the [validation report](https://github.com/ricemath/ricemath-steam/blob/main/docs/validation-report.json). The report gives the largest error of each function.

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: b23_pressure_batch, b23_temperature_batch, saturation_pressure_batch, saturation_temperature_batch, batch_kernel, thermal_conductivity, thermal_conductivity_rho_t
Not in this language yet: `thermal_conductivity`.
Not in this language yet: `thermal_conductivity_rho_t`.

Not in this language: dielectric_constant, refractive_index

These electrical and optical functions are available through the Rust API. This binding does not expose them.

## Release notes

- **0.1.1 (2026-12-13):** build the C library from a checkout, as the Install section shows.

The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-steam/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-steam/issues).

## Technical notes

Bare-metal build without `std`:

```sh
cargo rustc --release -p ricemath-steam-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The library holds the panic handler, so firmware links one Rust static library only. The header is generated by `python3 -I tools/gen_capi.py`. Do not edit it by hand.

### Names

A function is `rm_steam_<function>` for f64 and `rm_steam_<function>_f32` for f32. The arguments are the
arguments of the Rust function in order, then `out`, then `detail`. The f32 calls calculate in f64 and round each
result once to f32. `rm_steam_error_kind`, `rm_steam_error_kind_name` and `rm_steam_version` have no `out` and no
`detail`.

### The struct `rm_steam_state`

Ten fields of type `double` (`rm_steam_state_f32` has `float`), in this order:

| Field | Meaning | Unit |
|---|---|---|
| `p` | pressure | MPa |
| `t` | temperature | K |
| `rho` | density | kg/m^3 |
| `v` | specific volume | m^3/kg |
| `u` | specific internal energy | kJ/kg |
| `h` | specific enthalpy | kJ/kg |
| `s` | specific entropy | kJ/(kg K) |
| `cp` | isobaric heat capacity | kJ/(kg K) |
| `cv` | isochoric heat capacity | kJ/(kg K) |
| `w` | speed of sound | m/s |

### Region codes

`rm_steam_region_of` writes one of these to an `int32_t`: 1 (`RM_STEAM_REGION_1`, liquid), 2
(`RM_STEAM_REGION_2`, steam), 3 (`RM_STEAM_REGION_3`, dense fluid), 5 (`RM_STEAM_REGION_5`, high-temperature steam).

### Functions

Each function also exists as `_f32`. The result is in `out`.

| Function | Arguments | Range | Result |
|---|---|---|---|
| `rm_steam_region1` | `p` MPa, `t` K | region 1 | `rm_steam_state` |
| `rm_steam_region2` | `p` MPa, `t` K | region 2 | `rm_steam_state` |
| `rm_steam_region3` | `rho` kg/m^3, `t` K | region 3 | `rm_steam_state` |
| `rm_steam_region5` | `p` MPa, `t` K | region 5 | `rm_steam_state` |
| `rm_steam_state_pt` | `p` MPa, `t` K | regions 1, 2, 3, 5 | `rm_steam_state` |
| `rm_steam_saturated_liquid` | `t` K | saturation line | `rm_steam_state` |
| `rm_steam_saturated_vapor` | `t` K | saturation line | `rm_steam_state` |
| `rm_steam_saturation_pressure` | `t` K | saturation line | pressure, MPa |
| `rm_steam_saturation_temperature` | `p` MPa | saturation line | temperature, K |
| `rm_steam_b23_pressure` | `t` K | B23 boundary | pressure, MPa |
| `rm_steam_b23_temperature` | `p` MPa | B23 boundary | temperature, K |
| `rm_steam_surface_tension` | `t` K | saturation line | N/m |
| `rm_steam_viscosity` | `rho` kg/m^3, `t` K | transport range | Pa s |
| `rm_steam_thermal_conductivity_background` | `rho` kg/m^3, `t` K | transport range | W/(m K) |
| `rm_steam_region_of` | `p` MPa, `t` K | regions 1, 2, 3, 5 | region code |
| `rm_steam_saturation_pressure_slope` | `t` K | saturation line | MPa/K |
| `rm_steam_saturation_temperature_slope` | `p` MPa | saturation line | K/MPa |
| `rm_steam_vaporization_enthalpy` | `t` K | saturation line | kJ/kg |
| `rm_steam_region3_pt` | `p` MPa, `t` K | region 3 | `rm_steam_state` |
| `rm_steam_saturated_liquid_region3` | `t` K | 623.15 K to 647.0 K | `rm_steam_state` |
| `rm_steam_saturated_vapor_region3` | `t` K | 623.15 K to 647.0 K | `rm_steam_state` |

| `rm_steam_region5_thermal_coefficients` | `p, t` | same as Rust | `double[3]`: alpha, kappa, mu |
| `rm_steam_region5_ph` | `p, h` | same as Rust | `rm_steam_state` |
| `rm_steam_region5_ps` | `p, s` | same as Rust | `rm_steam_state` |
| `rm_steam_state_ph` | `p, h` | same as Rust | `rm_steam_state` |
| `rm_steam_state_px` | `p, x` | same as Rust | `rm_steam_state` |
| `rm_steam_state_tx` | `t, x` | same as Rust | `rm_steam_state` |
| `rm_steam_state_tv` | `t, v` | same as Rust | `rm_steam_state` |
| `rm_steam_state_trho` | `t, rho` | same as Rust | `rm_steam_state` |
| `rm_steam_state_pv` | `p, v` | same as Rust | `rm_steam_state` |
| `rm_steam_state_hs` | `h, s` | same as Rust | `rm_steam_state` |
| `rm_steam_state_ts` | `t, s` | same as Rust | `rm_steam_state` |
| `rm_steam_pressures_ts` | `t, s` | same as Rust | `double[2]`: both pressures, NaN in the second place when there is one root |
| `rm_steam_ionization_pkw` | `t, rho` | same as Rust | `double` |
| `rm_steam_ionization_pkw_pt` | `p, t` | same as Rust | `double` |
| `rm_steam_ionization_pkw_saturated_liquid` | `t` | same as Rust | `double` |
| `rm_steam_neutral_ph` | `p, t` | same as Rust | `double` |
| `rm_steam_property` | `output, input1, value1, input2, value2 (codes 0 to 14)` | same as Rust | `double` |
| `rm_steam_property_text` | `output, input1, value1, input2, value2 (names as text)` | same as Rust | `double` |
| `rm_steam_state_ps` | `p, s` | same as Rust | `rm_steam_state` |
| `rm_steam_thermal_coefficients_pt` | `p, t` | same as Rust | `double[3]`: alpha, kappa, mu |
| `rm_steam_quality_ph` | `p, h` | same as Rust | vapor mass fraction |
| `rm_steam_quality_ps` | `p, s` | same as Rust | vapor mass fraction |
| `rm_steam_wet_properties_px` | `p, x` | same as Rust | `double[4]`: v, u, h, s |

Array outputs point to one complete array (`double (*out)[3]`, for example).

A call outside its range returns an error code. The exact range of each function is that of the Rust function of
the same name.

### Codes

Each function returns an `int32_t`: 0 for success, else `kind + 256 * (position + 1)`. The position is the
zero-based position of the argument at fault; the code is the kind alone for an unnamed argument.

| Kind | Name |
|---|---|
| 1 | `invalid_input` |
| 2 | `out_of_range` |
| 3 | `no_value` |
| 4 | `null_pointer` |
| 5 | `panic` |
| 6 | `unknown_error` |

`rm_steam_error_kind(code)` gives the kind. `rm_steam_error_kind_name(code)` gives its static name (`unknown` for
a code that is not a kind).

### The struct `rm_steam_error_detail`

The layout is size 208 with the offsets `code` 0, `set` 4, `expected` 8, `found` 16, `index` 24,
`expected_value` 32, `found_value` 40, `field` 48 (32 bytes), `reason` 80 (128 bytes). The `set` bits are
`RM_STEAM_DETAIL_EXPECTED`, `_FOUND`, `_INDEX`, `_EXPECTED_VALUE` and `_FOUND_VALUE`; no present steam error sets a
bit. The `field` is the name of the core argument (the code gives the C argument). The `reason` is the core text,
cut to 127 bytes. All is zero on success. `detail` may be null. Use one struct for each call in progress; it must
not overlap another argument.

### Rules

- Output: `out` is written only on code 0. A null `out` gives a `null_pointer` error (kind 4) with the position of
  `out`; a null `detail` is allowed.
- Pointers: non-null pointers must be aligned, valid for one write and not overlap.
- Panic: a panic does not cross the C boundary; it gives kind 5.
- Threads: the library has no state, so calls run at the same time when each uses its own `out` and `detail`.
- Strings are static. Never free them.
- `rm_steam_version()` gives the version of the library as a static string.

### Example of the gate

The program `capi/examples/example.c` is built and run by the gate with the static and the shared library. Its
output must equal the block below.

<!-- expected output of capi/examples/example.c -->
```text
state_pt(3, 300): code 0 rho 997.852940098482 h 115.331273021438 s 0.392294792402624 w 1507.73920966903
region_of(3, 300): code 0 region 1
saturation_pressure(373.15): code 0 0.10141797792131 MPa
saturated_vapor(373.15): code 0 h 2675.57202922083 kJ/kg
viscosity(1000, 300): code 0 0.000853131452479611 Pa s
region1_f32(3, 300): code 0 h 115.331 kJ/kg
state_pt(50, 700): code 258 kind out_of_range argument 0 field p
```

## Numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md) says when to use this, what `std_dev` means and how a warning looks.

The plain calls above are not changed. Use the calls in this section only when your inputs have a standard deviation. Include `ricemath_steam_uncertain.h`, which includes the plain header.

Each in-scope plain function has two measured calls: `rm_steam_<name>_u` for double and `rm_steam_<name>_f32_u` for float. The argument order is the plain order. Each real input becomes an `rm_measured` (a `value` and a `std_dev`). The result is an `rm_measured_out` (`value`, `std_dev` and `note`). A state becomes an `rm_steam_state_measured` with one `rm_measured_out` for each field. The arrays of the thermal coefficients and the wet properties become arrays of `rm_measured_out`. The `detail` pointer stays last. The inputs are independent.

| Plain call | Measured call |
|---|---|
| `rm_steam_viscosity(rho, t, &out, &detail)` | `rm_steam_viscosity_u(rho_m, t_m, &out_m, &detail)` |
| `rm_steam_state_pt(p, t, &state, &detail)` | `rm_steam_state_pt_u(p_m, t_m, &state_m, &detail)` |
| `rm_steam_region1_f32(p, t, &state, &detail)` | `rm_steam_region1_f32_u(p_m, t_m, &state_m, &detail)` |

The nominal value of a measured call has the same bits as the plain call. A call writes its result only when the status is 0. A `std_dev` that is negative, infinite or NaN gives status 7 (`RM_STEAM_INVALID_STD_DEV`), and the `field` of the detail names the input.

### Read the note

Always read `note` after a call with status 0. A note of 0 means there is nothing to report. A note with kind 1 (`near_limit`) means that the input named by the position is within 2 standard deviations of a limit, and the result can be less reliable. A note with kind 2 (`unavailable`) means that one field has no value: its `value` and `std_dev` are NaN, and the other fields are valid. Use `rm_steam_note_text(note)` to show a note.

```c
#include <stdio.h>
#include "ricemath_steam_uncertain.h"

int main(void) {
    rm_measured p = {3.0, 0.01}, t = {300.0, 0.5};
    rm_steam_state_measured s;
    rm_steam_error_detail detail;
    if (rm_steam_state_pt_u(p, t, &s, &detail) != 0) return 1;
    printf("h %g +- %g note %s\n", s.h.value, s.h.std_dev, rm_steam_note_text(s.h.note));
    return s.h.note != 0;
}
```

### The lower-level form

`rm_steam_<name>_propagate` and `rm_steam_<name>_propagate_f32` take arrays, an optional correlation matrix and an optional gradient. Use them when inputs are correlated or when you need the gradient. See "Propagation calls" above. The measured calls give the same values, deviations and notes as the lower-level form with the identity correlation.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Remaining Rust uncertainty forms

These measured-input forms are Rust APIs. No C ABI is added by this row.

| Rust function | C status |
|---|---|
| `property_u` | not exported, the C form comes with its own task |
| `property_text_u` | not exported, the C form comes with its own task |
| `ionization_pkw_u` | not exported, the C form comes with its own task |
| `ionization_pkw_pt_u` | not exported, the C form comes with its own task |
| `ionization_pkw_saturated_liquid_u` | not exported, the C form comes with its own task |
| `neutral_ph_u` | not exported, the C form comes with its own task |
| `state_from_u` | not exported, the C form comes with its own task |
| `state_px_u` | not exported, the C form comes with its own task |
| `state_tx_u` | not exported, the C form comes with its own task |
| `state_ts_u` | not exported, the C form comes with its own task |
| `state_tv_u` | not exported, the C form comes with its own task |
| `state_trho_u` | not exported, the C form comes with its own task |
| `state_pv_u` | not exported, the C form comes with its own task |
| `state_hs_u` | not exported, the C form comes with its own task |
