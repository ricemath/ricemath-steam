# Excel XLL

This page holds the install steps and the technical text of the XLL add-in for Excel. The [main Excel page](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) describes every function in plain words, with its inputs, errors and an example. Choose the XLL for 64-bit Excel for Windows. Choose the Office add-in on the main page for Excel on the web or on Mac.

## Which route

Use the [Office.js add-in](excel.md) where its required host features exist: Excel on the web, Mac and Windows. Use the XLL for Windows desktop Excel when a local add-in without a web server is preferred. The native route is intended to be faster on large sheets; comparative performance has not been measured here. Both routes register the same `STEAM.<ID>` names, so load only one route at a time.

## Functions

All inputs and results are double precision. The table lists arguments in call order; use IF97 units (MPa and kJ). The C column names functions in the [C library](c-api.md); the XLL supplies their output and detail arguments. State functions return a row of ten cells: `p, t, rho, v, u, h, s, cp, cv, w`, with units MPa, K, kg/m³, m³/kg, kJ/kg, kJ/kg, kJ/(kg K), kJ/(kg K), kJ/(kg K), m/s. Thermal coefficients return `[alpha, kappa, mu]` in 1/K, 1/MPa, K/MPa. `WET_PROPERTIES_PX` returns `[v, u, h, s]` in m³/kg, kJ/kg, kJ/kg, kJ/(kg K). Use Excel spill support or select the output row and enter an array formula in older Excel. Other functions return one cell. Pressure results use MPa; temperature K; pressure slope MPa/K; temperature slope K/MPa; vaporization enthalpy kJ/kg; conductivity W/(m K); surface tension N/m; viscosity Pa s. Quality is a dimensionless vapor mass fraction. `REGION_OF` returns the enum numbers 1 (liquid), 2 (vapor), 3 (dense fluid) or 5 (high-temperature vapor), corresponding to `RM_STEAM_REGION_1`, `_2`, `_3`, `_5`.

| Excel name | Arguments, units and ranges | C function |
| --- | --- | --- |
| `STEAM.B23_PRESSURE` | `t`: Temperature in K, 623.15 <= t <= 863.15. | `rm_steam_b23_pressure` |
| `STEAM.B23_TEMPERATURE` | `p`: Pressure in MPa, 16.5291643 <= p <= 100. | `rm_steam_b23_temperature` |
| `STEAM.THERMAL_CONDUCTIVITY_BACKGROUND` | `rho`: Finite density in kg/m^3, rho >= 0; `t`: Temperature in K, 273.15 <= t <= 1173.15. | `rm_steam_thermal_conductivity_background` |
| `STEAM.REGION1` | `p`: Pressure in MPa, 0 < p <= 100; `t`: Temperature in K, 273.15 <= t <= 623.15. | `rm_steam_region1` |
| `STEAM.REGION2` | `p`: Pressure in MPa, 0 < p <= 100; `t`: Temperature in K, 273.15 <= t <= 1073.15. | `rm_steam_region2` |
| `STEAM.SATURATION_PRESSURE` | `t`: Temperature in K, 273.15 <= t <= 647.096. | `rm_steam_saturation_pressure` |
| `STEAM.SATURATION_PRESSURE_SLOPE` | `t`: Temperature in K, 273.15 <= t <= 647.096. | `rm_steam_saturation_pressure_slope` |
| `STEAM.SATURATION_TEMPERATURE_SLOPE` | `p`: Pressure in MPa, 0.000611212 <= p <= 22.064. | `rm_steam_saturation_temperature_slope` |
| `STEAM.VAPORIZATION_ENTHALPY` | `t`: Temperature in K, 273.15 <= t <= 623.15. | `rm_steam_vaporization_enthalpy` |
| `STEAM.SATURATION_TEMPERATURE` | `p`: Pressure in MPa, 0.000611212 <= p <= 22.064. | `rm_steam_saturation_temperature` |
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
| `STEAM.THERMAL_CONDUCTIVITY` | `p`: MPa, 0 < p <= 100 through 1073.15 K or <= 50 above; `t`: K, 273.15 to 1173.15. Result: W/(m K), with critical enhancement. | `rm_steam_thermal_conductivity` |
| `STEAM.THERMAL_CONDUCTIVITY_RHO_T` | `rho`: kg/m^3, > 0; `t`: K, 623.15 to 863.15; finite region 3 properties required. Result: W/(m K). | `rm_steam_thermal_conductivity_rho_t` |
| `STEAM.REGION2_METASTABLE` | `p`: MPa, 0.000611657 to 10; `t`: K, from the 5% equilibrium moisture line through saturation. Result: a ten-cell state row in IF97 units. | `rm_steam_region2_metastable` |
| `STEAM.DIELECTRIC_CONSTANT` | `t`: K, 238 to 873; `rho`: kg/m^3, 0 to 1300. Result: relative permittivity, without units. | `rm_steam_dielectric_constant` |
| `STEAM.REFRACTIVE_INDEX` | `t`: K, 261.15 to 773.15; `rho`: kg/m^3, 0 to 1060; vacuum wavelength: micrometres, 0.2 to 1.1. Result: refractive index, without units. | `rm_steam_refractive_index` |
| `STEAM.STATE_PX` | `p`: Pressure in MPa; `x`: vapor mass fraction, 0 to 1. Result: 10 values (p, t, rho, v, u, h, s, cp, cv, w). | `rm_steam_state_px` |
| `STEAM.STATE_TX` | `t`: Temperature in K; `x`: vapor mass fraction, 0 to 1. Result: 10 values (p, t, rho, v, u, h, s, cp, cv, w). | `rm_steam_state_tx` |
| `STEAM.STATE_TV` | `t`: Temperature in K; `v`: specific volume in m^3/kg. Result: 10 values (p, t, rho, v, u, h, s, cp, cv, w). | `rm_steam_state_tv` |
| `STEAM.STATE_TRHO` | `t`: Temperature in K; `rho`: density in kg/m^3. Result: 10 values (p, t, rho, v, u, h, s, cp, cv, w). | `rm_steam_state_trho` |
| `STEAM.STATE_PV` | `p`: Pressure in MPa; `v`: specific volume in m^3/kg. Result: 10 values (p, t, rho, v, u, h, s, cp, cv, w). | `rm_steam_state_pv` |
| `STEAM.STATE_HS` | `h`: enthalpy in kJ/kg; `s`: entropy in kJ/(kg K). Result: 10 values (p, t, rho, v, u, h, s, cp, cv, w). | `rm_steam_state_hs` |
| `STEAM.STATE_TS` | `t`: Temperature in K; `s`: entropy in kJ/(kg K). A pair with two pressures gives an error; use `STEAM.PRESSURES_TS`. Result: 10 values (p, t, rho, v, u, h, s, cp, cv, w). | `rm_steam_state_ts` |
| `STEAM.PRESSURES_TS` | `t`: Temperature in K; `s`: entropy in kJ/(kg K). Result: two pressures in MPa; the second is NaN when there is one root. | `rm_steam_pressures_ts` |
| `STEAM.IONIZATION_PKW` | `t`: Temperature in K; `rho`: density in kg/m^3. Result: pKw, dimensionless. | `rm_steam_ionization_pkw` |
| `STEAM.IONIZATION_PKW_PT` | `p`: Pressure in MPa; `t`: Temperature in K. Result: pKw, dimensionless. | `rm_steam_ionization_pkw_pt` |
| `STEAM.IONIZATION_PKW_SATURATED_LIQUID` | `t`: Temperature in K. Result: pKw of saturated liquid, dimensionless. | `rm_steam_ionization_pkw_saturated_liquid` |
| `STEAM.NEUTRAL_PH` | `p`: Pressure in MPa; `t`: Temperature in K. Result: neutral pH, dimensionless. | `rm_steam_neutral_ph` |

The direct region functions do not check phase boundaries: region 1 does not check the saturation side, region 2 checks neither saturation nor B23, and region 3 from density checks no phase boundary. `STATE_PT` excludes region 3; use `REGION3` with density or `REGION3_PT` in its supercritical range. `STATE_PH`, `STATE_PS` and `THERMAL_COEFFICIENTS_PT` cover regions 1 and 2 only; the region 5 inverse functions have separate names. Quality and wet properties use saturation through 623.15 K. `VISCOSITY` uses the industrial form, with no critical enhancement. The background conductivity also omits critical enhancement; the caller must choose a physically valid density and temperature.

The C bulk calls and merge operations are excluded from the worksheet API. `call_batch` requires caller-owned pointer arrays and mutable result and status buffers. `call_batch_stats` and `stats_merge` require statistics records with pointer-backed histogram and group buffers. `summary_merge` requires a summary record with private integer state. Worksheet cells cannot pass these C records or writable buffers. Use the scalar UDFs for each row. The technical reasons are registered in [language coverage](language-coverage.md).
Not in this language: call_batch, call_batch_f32, call_batch_stats, merge_statistics

### Property lookup and catalogue

| Excel name | Arguments and result | C function |
| --- | --- | --- |
| `STEAM.PROPERTY` | `output`, `input1`, `value1`, `input2`, `value2`: property codes and values in IF97 units; returns one number. | `rm_steam_property` |
| `STEAM.PROPERTY_TEXT` | Same order as `PROPERTY`, with text property names instead of codes. For example `=STEAM.PROPERTY_TEXT("density","p",3,"t",300)`. | `rm_steam_property_text` |
| `STEAM.FUNCTION_COUNT` | No arguments; returns the number of functions in the bulk catalogue. | `rm_steam_function_count` |
| `STEAM.FUNCTION_ID` | A function name such as `"region1"`; returns its bulk catalogue id. Unknown names give `#VALUE!`. | `rm_steam_function_id` |
| `STEAM.FUNCTION_SHAPE` | A catalogue id; returns a two-cell row: number of inputs, number of outputs. Invalid ids give `#VALUE!`. | `rm_steam_function_shape` |
| `STEAM.VERSION` | No arguments; returns the version text of the native library. | `rm_steam_version` |

Property codes are 0 temperature, 1 pressure, 2 enthalpy, 3 entropy, 4 specific volume, 5 density, 6 internal energy, 7 cp, 8 cv, 9 speed of sound, 10 quality, 11 viscosity, 12 thermal conductivity, 13 surface tension and 14 Prandtl number. Codes must be nonnegative integers. Malformed worksheet arguments, fractional or negative codes give `#VALUE!`. Unknown property names and unsupported property codes give the C invalid-input result, `#NUM!`. Text names are ASCII, at most 255 characters. Numerical property errors use the mapping below. Catalogue ids describe C bulk functions; they are separate from property codes.

## Errors

`#NUM!` means invalid input (including NaN, infinity or an invalid sign) or no finite result. `#VALUE!` means out of range or another C boundary error. Excel performs numeric argument coercion before calling the UDFs; host conversion errors can occur before the XLL runs. The XLL returns an error cell rather than C error detail text. Direct region functions check their numeric bounds, not every physical phase boundary. Conductivity omits the critical enhancement; viscosity uses the industrial form. See the C library and core function documents for limits and error details.

## Uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md) says when to use this, what `std_dev` means and how a warning looks.

Existing formulas do not change: the name, the arguments and the result of every function above stay as they are.

A cell holds one number, so the same name cannot take a value and a standard deviation. Each function in the table below has the name of the plain function with `_U` at the end. The arguments are the inputs in the same order as the plain function, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0 (an exact input). The result is a row of three cells for each output: value, std_dev and note. The value has the same bits as the plain result. The note cell is empty, or has the near_limit warning as text. An output that is unavailable has #N/A in the first two cells and the reason in the note cell. A standard deviation that is negative, infinite or not a number gives `#NUM!`, the error for bad input. An XLL error cell cannot hold text, so the reason of an error is in the [C library](c-api.md) detail only.

Plain call and uncertain call, side by side:

```excel
=STEAM.SATURATION_PRESSURE(300)
=STEAM.SATURATION_PRESSURE_U(300, 0.5)
```

The functions that have no uncertain form: `STEAM.REGION_OF` (it returns a region code).

| Excel name | Arguments and result | C function |
| --- | --- | --- |
| `STEAM.B23_PRESSURE_U` | The inputs of `STEAM.B23_PRESSURE` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_b23_pressure_propagate` |
| `STEAM.B23_TEMPERATURE_U` | The inputs of `STEAM.B23_TEMPERATURE` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_b23_temperature_propagate` |
| `STEAM.THERMAL_CONDUCTIVITY_BACKGROUND_U` | The inputs of `STEAM.THERMAL_CONDUCTIVITY_BACKGROUND` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_thermal_conductivity_background_propagate` |
| `STEAM.REGION1_U` | The inputs of `STEAM.REGION1` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_region1_propagate` |
| `STEAM.REGION2_U` | The inputs of `STEAM.REGION2` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_region2_propagate` |
| `STEAM.SATURATION_PRESSURE_U` | The inputs of `STEAM.SATURATION_PRESSURE` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_saturation_pressure_propagate` |
| `STEAM.SATURATION_PRESSURE_SLOPE_U` | The inputs of `STEAM.SATURATION_PRESSURE_SLOPE` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_saturation_pressure_slope_propagate` |
| `STEAM.SATURATION_TEMPERATURE_SLOPE_U` | The inputs of `STEAM.SATURATION_TEMPERATURE_SLOPE` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_saturation_temperature_slope_propagate` |
| `STEAM.VAPORIZATION_ENTHALPY_U` | The inputs of `STEAM.VAPORIZATION_ENTHALPY` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_vaporization_enthalpy_propagate` |
| `STEAM.SATURATION_TEMPERATURE_U` | The inputs of `STEAM.SATURATION_TEMPERATURE` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_saturation_temperature_propagate` |
| `STEAM.REGION3_U` | The inputs of `STEAM.REGION3` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_region3_propagate` |
| `STEAM.REGION3_PT_U` | The inputs of `STEAM.REGION3_PT` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_region3_pt_propagate` |
| `STEAM.SATURATED_LIQUID_REGION3_U` | The inputs of `STEAM.SATURATED_LIQUID_REGION3` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_saturated_liquid_region3_propagate` |
| `STEAM.SATURATED_VAPOR_REGION3_U` | The inputs of `STEAM.SATURATED_VAPOR_REGION3` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_saturated_vapor_region3_propagate` |
| `STEAM.REGION5_U` | The inputs of `STEAM.REGION5` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_region5_propagate` |
| `STEAM.REGION5_THERMAL_COEFFICIENTS_U` | The inputs of `STEAM.REGION5_THERMAL_COEFFICIENTS` in the same order, then one standard deviation for each input in the same order. Result: 3 rows of value, std_dev, note. | `rm_steam_region5_thermal_coefficients_propagate` |
| `STEAM.REGION5_PH_U` | The inputs of `STEAM.REGION5_PH` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_region5_ph_propagate` |
| `STEAM.REGION5_PS_U` | The inputs of `STEAM.REGION5_PS` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_region5_ps_propagate` |
| `STEAM.STATE_PT_U` | The inputs of `STEAM.STATE_PT` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_state_pt_propagate` |
| `STEAM.SATURATED_LIQUID_U` | The inputs of `STEAM.SATURATED_LIQUID` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_saturated_liquid_propagate` |
| `STEAM.SATURATED_VAPOR_U` | The inputs of `STEAM.SATURATED_VAPOR` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_saturated_vapor_propagate` |
| `STEAM.STATE_PH_U` | The inputs of `STEAM.STATE_PH` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_state_ph_propagate` |
| `STEAM.STATE_PS_U` | The inputs of `STEAM.STATE_PS` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_state_ps_propagate` |
| `STEAM.THERMAL_COEFFICIENTS_PT_U` | The inputs of `STEAM.THERMAL_COEFFICIENTS_PT` in the same order, then one standard deviation for each input in the same order. Result: 3 rows of value, std_dev, note. | `rm_steam_thermal_coefficients_pt_propagate` |
| `STEAM.QUALITY_PH_U` | The inputs of `STEAM.QUALITY_PH` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_quality_ph_propagate` |
| `STEAM.QUALITY_PS_U` | The inputs of `STEAM.QUALITY_PS` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_quality_ps_propagate` |
| `STEAM.WET_PROPERTIES_PX_U` | The inputs of `STEAM.WET_PROPERTIES_PX` in the same order, then one standard deviation for each input in the same order. Result: 4 rows of value, std_dev, note. | `rm_steam_wet_properties_px_propagate` |
| `STEAM.SURFACE_TENSION_U` | The inputs of `STEAM.SURFACE_TENSION` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_surface_tension_propagate` |
| `STEAM.VISCOSITY_U` | The inputs of `STEAM.VISCOSITY` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_viscosity_propagate` |
| `STEAM.THERMAL_CONDUCTIVITY_U` | The inputs of `STEAM.THERMAL_CONDUCTIVITY` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_thermal_conductivity_propagate` |
| `STEAM.THERMAL_CONDUCTIVITY_RHO_T_U` | The inputs of `STEAM.THERMAL_CONDUCTIVITY_RHO_T` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_thermal_conductivity_rho_t_propagate` |
| `STEAM.REGION2_METASTABLE_U` | The inputs of `STEAM.REGION2_METASTABLE` in the same order, then one standard deviation for each input in the same order. Result: 10 rows of value, std_dev, note. | `rm_steam_region2_metastable_propagate` |
| `STEAM.DIELECTRIC_CONSTANT_U` | The inputs of `STEAM.DIELECTRIC_CONSTANT` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_dielectric_constant_propagate` |
| `STEAM.REFRACTIVE_INDEX_U` | The inputs of `STEAM.REFRACTIVE_INDEX` in the same order, then one standard deviation for each input in the same order. Result: 1 row of value, std_dev, note. | `rm_steam_refractive_index_propagate` |

## Build

Run from the repository root with Rust, mingw-w64 (`x86_64-w64-mingw32-gcc`), the `x86_64-pc-windows-gnu` Rust target, and Wine already installed. Builds use offline, locked Cargo with `-j 2`. They build the C static library for `x86_64-pc-windows-gnu`, obtain native libraries with `cargo rustc -- --print native-static-libs`, then link with mingw-w64. Outputs are `target/xll/ricemath_steam.xll` and `target/xll/harness.exe`. There is no signing step or certificate placeholder.

## Install and unblock

The XLL supports **64-bit Excel for Windows only**. It is not signed and not published. The add-in is never code-signed. It is built and tested without Excel; you do the installation and the checks in the Excel host yourself.

Do these steps by hand on Windows:

1. Copy `ricemath_steam.xll` to a trusted folder that you control.
2. The add-in is never code-signed. Right-click the downloaded file, select **Properties**, tick **Unblock**, and select **Apply** or **OK** before adding it. If the checkbox is absent, the file may already be unblocked. Preserve the file only if you trust its origin; organization policy can still prevent loading it.
3. In 64-bit Excel, open **File > Options > Add-ins**. Select **Excel Add-ins** in the Manage list, select **Go**, then **Browse** and choose the XLL. Enable its checkbox.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Follow your organization's policy; Unblock does not override policy restrictions.
5. Enter `=STEAM.SATURATION_PRESSURE(373.15)` and check the example below. Check a state row and an error cell too. Unload the Office.js route before loading the XLL.

## The declarations

`excel-xll/src/xll_abi.h` contains our own declarations written from interoperability facts in the public reference for the Excel C API, recorded in `PROVENANCE.md`. These declarations are project text under MIT OR Apache-2.0, as declared for this repository. No Microsoft SDK file is in the tree or fetched by the build; there is no SDK source copied into these declarations. The compile-time size checks pin 64-bit pointers, two-byte `XCHAR`, the `XLOPER12` tag at offset 24 and total size 32. This deliberately supports only the required 64-bit ABI. Registration strings and callbacks are checked by the harness.

## Example

The harness calls exported UDFs from three different modules (region4, surface and viscosity), prints numeric results with 12 significant digits, and checks one `#NUM!` case. These lines describe worksheet calls; enter each with a leading `=` in Excel.
<!-- expected output of the XLL harness example -->
```text
STEAM.SATURATION_PRESSURE(373.15) = 0.101417977921
STEAM.SURFACE_TENSION(300) = 0.0716859625272
STEAM.VISCOSITY(1000, 300) = 0.00085313145248
STEAM.SATURATION_PRESSURE(-1) = #NUM!
```

## New property examples

Enter the plain call first. These outputs are checked by the XLL harness.

```text
=STEAM.THERMAL_CONDUCTIVITY(20, 620) -> 0.481485195101999
=STEAM.THERMAL_CONDUCTIVITY_RHO_T(222, 647.35) -> 0.366879411034815
=STEAM.REGION2_METASTABLE(1, 450) -> enthalpy 2768.81115111692 kJ/kg in the sixth cell
=STEAM.DIELECTRIC_CONSTANT(300, 997) -> 77.7840616258177
=STEAM.REFRACTIVE_INDEX(273.15, 999.84, 0.589) -> 1.33434342009622
```

Each function returns `#NUM!` for nonfinite or invalid-sign inputs, and `#VALUE!`
for an input outside its stated bounds. A nonfinite result gives `#NUM!`.
Metastable vapor is an explicit equation choice; equilibrium calls keep their behavior.

The property-by-name calls `rm_steam_property` and `rm_steam_property_text` have no worksheet function: they take property codes or text names, and the worksheet functions above already name each pair. Use the pair functions in Excel.

## Technical notes

### Build in the gate

Run `nice -n 10 tools/gate.sh`. The gate uses offline, locked Cargo builds with `-j 2`. Missing prerequisites print `SKIPPED`; this does not prove the XLL ran. A complete gate ends with `GATE GREEN`.

### Lint and tests

1. **XLL: capi static library (windows-gnu)**: build the Rust C boundary.
2. **XLL: cross build with -Werror**: compile `xll.c` and `tests/harness.c` with mingw-w64. The latter contains fixture replay and includes `docs.h` in one translation unit.
3. **XLL: clang-tidy and cppcheck**: use `excel-xll/.clang-tidy` with warnings as errors, and cppcheck with the win64 platform, C11, warning/style/performance/ portability checks and `--error-exitcode=1`. Missing tools print `SKIPPED`.
4. **XLL: UDF harness under wine**: load the actual XLL, validate registrations, callback behavior, output shape, error mapping and lifecycle, replay the fixtures, and compare the example and function table with this document. The first differing example line is printed. Run from the repository root so the document path resolves.

Compiler flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src`.
The XLL additionally uses `-static-libgcc -shared`. Exceptions use only `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`. Never use a blanket lint suppression. The gate runs the harness as follows after creating its native fixture result stream:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-steam-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_steam.xll target/xll/fixture_results.tsv tests/fixtures
```
Wine uses the isolated prefix `target/xll/wine`; the DLL overrides disable Mono and MSHTML loading. The harness checks the ABI without Excel. Actual registration, installation, array behavior and policy warnings in Excel remain owner checks.
