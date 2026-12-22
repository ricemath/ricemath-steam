# ricemath-steam C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md <<cut 1493 chars by kit>>

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that  <<cut 368 chars by kit>>

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout:

```sh
cargo build --release -p ricemath-steam-capi
```

This makes `target/release/libricemath_steam_capi.a` (static) and `target/release/libricemath_steam_capi.so` (shared).
Then compile and link your program on Linux:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_steam_capi.a -ldl -lpthread -lm
```

For the shared library, use `-L target/release -lricemath_steam_capi -lm` and set `LD_LIBRARY_PATH=target/release` to run the program.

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

Each archive has `include/ricemath_steam.h` and the libraries in `lib/`.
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

Each function also exists as `rm_steam_<name>_f32`, with `float` arguments and results. The f32 call calculates in f64 and rounds each result once to f32. Each function takes the arguments, then `out` (where the result goes), then `detail`  <<cut 141 chars by kit>>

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

### `region1`

- **In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.
- **Call:** `int32_t rm_steam_region1(double p, double t, rm_steam_state *out, rm_steam_error_detail *detail);` Single precision: `rm_steam_region1_f32`, when the header has it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | MPa | pressure | more than 0 and at most 100 |
| `t` | `double` | K | temperature | from 273.15 to 623.15 |

  `out` points to the result and must not be null. `detail` points to `rm_steam_error_detail`; it may be null. The caller owns both and the library allocates no memory. For `_f32`, the input type is `float`.

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state <<cut 112 chars by kit>>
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

- **Result:** `rm_steam_state` written to `out`: the `double` fields `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg), `s` (kJ/(kg K)), `cp` (kJ/(kg K)), `cv` (kJ/(kg K)), `w` (m/s). Single precision: `rm_steam_state <<cut 112 chars by kit>>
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

  `out` points to the result and must not be null. `detail` points to `r
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 61228 bytes)
