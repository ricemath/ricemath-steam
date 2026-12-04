# Excel XLL

## Status

The XLL supports **64-bit Excel for Windows only**. It is not signed and not published.
Owner decision D55: the XLL is never code-signed. The gate builds and tests it without
installing it in Excel; installation and checks in the Excel host are owner steps.

## Which route

Use the [Office.js add-in](excel.md) where its required host features exist: Excel on
the web, Mac and Windows. Use the XLL for Windows desktop Excel when a local add-in
without a web server is preferred. The native route is intended to be faster on large
sheets; comparative performance has not been measured here.
Both routes register the same `STEAM.<ID>` names, so load only one route at a time.

## Functions

All inputs and results are double precision. The table lists arguments in call order;
use IF97 units (MPa and kJ). The C column names functions in the
[C library](c-api.md); the XLL supplies their output and detail arguments.

State functions return a row of ten cells: `p, t, rho, v, u, h, s, cp, cv, w`, with units
MPa, K, kg/m³, m³/kg, kJ/kg, kJ/kg, kJ/(kg K), kJ/(kg K), kJ/(kg K), m/s.
Thermal coefficients return `[alpha, kappa, mu]` in 1/K, 1/MPa, K/MPa.
`WET_PROPERTIES_PX` returns `[v, u, h, s]` in m³/kg, kJ/kg, kJ/kg, kJ/(kg K).
Use Excel spill support or select the output row and enter an array formula in older Excel.
Other functions return one cell. Pressure results use MPa; temperature K; pressure slope
MPa/K; temperature slope K/MPa; vaporization enthalpy kJ/kg; conductivity W/(m K);
surface tension N/m; viscosity Pa s. Quality is a dimensionless vapor mass fraction.
`REGION_OF` returns the enum numbers 1 (liquid), 2 (vapor), 3 (dense fluid) or
5 (high-temperature vapor), corresponding to `RM_STEAM_REGION_1`, `_2`, `_3`, `_5`.

| Excel name | Arguments, units and ranges | C function |
| --- | --- | --- |
| `STEAM.B23_PRESSURE` | `t`: Temperature in K, 623.15 <= t <= 863.15. | `rm_steam_b23_pressure` |
| `STEAM.B23_TEMPERATURE` | `p`: Pressure in MPa, 16.5291643 <= p <= 100. | `rm_steam_b23_temperature` |
| `STEAM.THERMAL_CONDUCTIVITY_BACKGROUND` | `rho`: Finite density in kg/m^3, rho >= 0; `t`: Temperature in K, 273.15 <= t <= 1173.15. | `rm_steam_thermal_conductivity_background` |
| `STEAM.REGION1` | `p`: Pressure in MPa, 0 < p <= 100; `t`: Temperature in K, 273.15 <= t <= 623.15. | `rm_steam_region1` |
| `STEAM.REGION2` | `p`: Pressure in MPa, 0 < p <= 100; `t`: Temperature in K, 273.15 <= t <= 1073.15. | `rm_steam_region2` |
| `STEAM.SATURATION_PRESSURE` | `t`: Temperature in K, 273.15 <= t <= 647.096. | `rm_steam_saturation_pressure` |
| `STEAM.SATURATION_PRESSURE_SLOPE` | `t`: Temperature in K, 273.15 <= t <= 647.096. | `rm_steam_saturation_pressure_slope` |
| `STEAM.SATURATION_TEMPERATURE_SLOPE` | `p`: Pressure in MPa, 0.000611213 <= p <= 22.064. | `rm_steam_saturation_temperature_slope` |
| `STEAM.VAPORIZATION_ENTHALPY` | `t`: Temperature in K, 273.15 <= t <= 623.15. | `rm_steam_vaporization_enthalpy` |
| `STEAM.SATURATION_TEMPERATURE` | `p`: Pressure in MPa, 0.000611213 <= p <= 22.064. | `rm_steam_saturation_temperature` |
| `STEAM.REGION3` | `rho`: Finite density in kg/m^3, rho > 0; `t`: Temperature in K, 623.15 <= t <= 863.15. | `rm_steam_region3` |
| `STEAM.REGION3_PT` | `p`: Pressure in MPa, 0 < p <= 100 and p >= B23(t); `t`: Temperature in K, 647.096 <= t <= 863.15. | `rm_steam_region3_pt` |
| `STEAM.SATURATED_LIQUID_REGION3` | `t`: Temperature in K, 623.15 <= t <= 647.0. | `rm_steam_saturated_liquid_region3` |
| `STEAM.SATURATED_VAPOR_REGION3` | `t`: Temperature in K, 623.15 <= t <= 647.0. | `rm_steam_saturated_vapor_region3` |
| `STEAM.REGION5` | `p`: Pressure in MPa, 0 < p <= 50; `t`: Temperature in K, 1073.15 <= t <= 2273.15. | `rm_steam_region5` |
| `STEAM.REGION5_THERMAL_COEFFICIENTS` | `p`: Pressure in MPa, 0 < p <= 50; `t`: Temperature in K, 1073.15 <= t <= 2273.15. | `rm_steam_region5_thermal_coefficients` |
| `STEAM.REGION5_PH` | `p`: Pressure in MPa, 0 < p <= 50; `h`: Finite enthalpy in kJ/kg, between region5(p, 1073.15) and region5(p, 2273.15). | `rm_steam_region5_ph` |
| `STEAM.REGION5_PS` | `p`: Pressure in MPa, 0 < p <= 50; `s`: Finite entropy in kJ/(kg K), between region5(p, 1073.15) and region5(p, 2273.15). | `rm_steam_region5_ps` |
| `STEAM.REGION_OF` | `p`: Pressure in MPa, 0 < p <= 100; p <= 50 when t > 1073.15; `t`: Temperature in K, 273.15 <= t <= 2273.15. | `rm_steam_region_of` |
| `STEAM.STATE_PT` | `p`: Pressure in MPa, 0 < p <= 100; p <= 50 when t > 1073.15; `t`: Temperature in K, 273.15 <= t <= 2273.15. | `rm_steam_state_pt` |
| `STEAM.SATURATED_LIQUID` | `t`: Temperature in K, 273.15 <= t <= 623.15. | `rm_steam_saturated_liquid` |
| `STEAM.SATURATED_VAPOR` | `t`: Temperature in K, 273.15 <= t <= 623.15. | `rm_steam_saturated_vapor` |
| `STEAM.STATE_PH` | `p`: Pressure in MPa, 0 < p <= 100; `h`: Finite enthalpy in kJ/kg, within regions 1 or 2 at 273.15 <= t <= 1073.15 K. | `rm_steam_state_ph` |
| `STEAM.STATE_PS` | `p`: Pressure in MPa, 0 < p <= 100; `s`: Finite entropy in kJ/(kg K), within regions 1 or 2 at 273.15 <= t <= 1073.15 K. | `rm_steam_state_ps` |
| `STEAM.THERMAL_COEFFICIENTS_PT` | `p`: Pressure in MPa, 0 < p <= 100; `t`: Temperature in K, 273.15 <= t <= 1073.15; regions 1 and 2 only. | `rm_steam_thermal_coefficients_pt` |
| `STEAM.QUALITY_PH` | `p`: Pressure in MPa, saturation at 273.15 K through 623.15 K; `h`: Finite enthalpy in kJ/kg, between saturated liquid and vapor values. | `rm_steam_quality_ph` |
| `STEAM.QUALITY_PS` | `p`: Pressure in MPa, saturation at 273.15 K through 623.15 K; `s`: Finite entropy in kJ/(kg K), between saturated liquid and vapor values. | `rm_steam_quality_ps` |
| `STEAM.WET_PROPERTIES_PX` | `p`: Pressure in MPa, saturation at 273.15 K through 623.15 K; `x`: Dimensionless vapor mass fraction, 0 <= x <= 1. | `rm_steam_wet_properties_px` |
| `STEAM.SURFACE_TENSION` | `t`: Temperature in K, 273.15 <= t <= 647.096. | `rm_steam_surface_tension` |
| `STEAM.VISCOSITY` | `rho`: Finite density in kg/m^3, rho >= 0; `t`: Temperature in K, 273.15 <= t <= 1173.15. | `rm_steam_viscosity` |

The direct region functions do not check phase boundaries: region 1 does not check the saturation
side, region 2 checks neither saturation nor B23, and region 3 from density checks no phase boundary.
`STATE_PT` excludes region 3; use `REGION3` with density or `REGION3_PT` in its supercritical range.
`STATE_PH`, `STATE_PS` and `THERMAL_COEFFICIENTS_PT` cover regions 1 and 2 only; the region 5
inverse functions have separate names. Quality and wet properties use saturation through 623.15 K.
`VISCOSITY` uses the industrial form, with no critical enhancement. The background conductivity
also omits critical enhancement; the caller must choose a physically valid density and temperature.


## Errors

`#NUM!` means invalid input (including NaN, infinity or an invalid sign) or no finite
result. `#VALUE!` means out of range or another C boundary error. Excel performs
numeric argument coercion before calling the UDFs; host conversion errors can occur
before the XLL runs. The XLL returns an error cell rather than C error detail text.
Direct region functions check their numeric bounds, not every physical phase boundary.
Conductivity omits the critical enhancement; viscosity uses the industrial form.
See the C library and core function documents for limits and error details.

## Build

Run from the repository root with Rust, mingw-w64 (`x86_64-w64-mingw32-gcc`), the
`x86_64-pc-windows-gnu` Rust target, and Wine already installed:

```sh
nice -n 10 tools/gate.sh
```

The gate uses offline, locked Cargo builds with `-j 2`. Its XLL commands build the C
static library, obtain its native link libraries, then compile the XLL and harness:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-steam-capi
nice -n 10 cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-steam-capi --lib --crate-type staticlib -- --print native-static-libs
```

The gate passes the reported native libraries to mingw-w64. Its output is
`target/xll/ricemath_steam.xll`; the executable test host is `target/xll/harness.exe`.
Missing prerequisites cause explicit `SKIPPED` messages; a green gate with those
messages does not prove that the XLL ran. A complete gate ends with `GATE GREEN`.
There is no signing step or certificate placeholder in the build.

## Install and unblock

**Owner steps** on Windows; the gate never installs an add-in:

1. Copy `ricemath_steam.xll` to a trusted folder that you control.
2. The add-in is never signed (D55). Right-click the downloaded file, select
   **Properties**, tick **Unblock**, and select **Apply** or **OK** before adding it.
   If the checkbox is absent, the file may already be unblocked. Preserve the file
   only if you trust its origin; organization policy can still prevent loading it.
3. In 64-bit Excel, open **File > Options > Add-ins**. Select **Excel Add-ins** in
   the Manage list, select **Go**, then **Browse** and choose the XLL. Enable its checkbox.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Follow your
   organization's policy; Unblock does not override policy restrictions.
5. Enter `=STEAM.SATURATION_PRESSURE(373.15)` and check the example below. Check a
   state row and an error cell too. Unload the Office.js route before loading the XLL.

## The declarations

`excel-xll/src/xll_abi.h` contains our own declarations written from interoperability
facts in the public reference for the Excel C API, recorded in `PROVENANCE.md`.
These declarations are project text under MIT OR Apache-2.0, as declared for this
repository. No Microsoft SDK file is in the tree or fetched by the build; there is
no SDK source copied into these declarations.
The compile-time size checks pin 64-bit pointers, two-byte `XCHAR`, the `XLOPER12`
tag at offset 24 and total size 32. This deliberately supports only the required
64-bit ABI. Registration strings and callbacks are checked by the harness.

## Lint and tests

The gate's XLL steps are:

1. **XLL: capi static library (windows-gnu)**: build the Rust C boundary.
2. **XLL: cross build with -Werror**: compile `xll.c` and `tests/harness.c` with
   mingw-w64. The latter contains fixture replay and includes `docs.c` in one translation unit.
3. **XLL: clang-tidy and cppcheck**: use `excel-xll/.clang-tidy` with warnings as
   errors, and cppcheck with the win64 platform, C11, warning/style/performance/
   portability checks and `--error-exitcode=1`. Missing tools print `SKIPPED`.
4. **XLL: UDF harness under wine**: load the actual XLL, validate registrations,
   callback behavior, output shape, error mapping and lifecycle, replay the fixtures,
   and compare the example and function table with this document. The first differing
   example line is printed. Run from the repository root so the document path resolves.

The compiler flags are:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion
-Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align
-Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
-Icapi/include -Iexcel-xll/src
```

The XLL additionally uses `-static-libgcc -shared`. Exceptions use only
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
Never use a blanket lint suppression. The gate runs the harness as follows after
creating its native fixture result stream:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-steam-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_steam.xll target/xll/fixture_results.tsv tests/fixtures
```

Wine uses the isolated prefix `target/xll/wine`; the DLL overrides disable Mono and
MSHTML loading. The harness checks the ABI without Excel. Actual registration,
installation, array behavior and policy warnings in Excel remain owner checks.

## Example

The harness calls exported UDFs from three different modules (region4, surface and
viscosity), prints numeric results with 12 significant digits, and checks one `#NUM!`
case. These lines describe worksheet calls; enter each with a leading `=` in Excel.

<!-- expected output of the XLL harness example -->
```text
STEAM.SATURATION_PRESSURE(373.15) = 0.101417977921
STEAM.SURFACE_TENSION(300) = 0.0716859625272
STEAM.VISCOSITY(1000, 300) = 0.00085313145248
STEAM.SATURATION_PRESSURE(-1) = #NUM!
```
