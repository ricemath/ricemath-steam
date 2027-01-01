# steam, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that point. Engineers use it for boilers, turbines, pipes and heating plants. Scientists use it for models and checks. For example, you ask what water is like at 3 MPa and 300 K, and you learn its density and enthalpy.

This package is the PHP version, with the package name `ricemath/steam` and the namespace `RiceMath\Steam`. It uses the C library of this project through the FFI extension of PHP. It needs PHP 8.2 or later and no other package. It was tested on PHP 8.2 to 8.5.

## Install

The package is not on Packagist. Build it from the source. You need the Rust tools, PHP with the extension `ffi`, and Composer.

```sh
git clone https://github.com/ricemath/ricemath-steam.git
cd ricemath-steam
cargo build --release -p ricemath-steam-capi
```

Copy the folder `php/` to your project (for example to `packages/steam`). Put the file `libricemath_steam_capi.so` (`.dylib` on macOS, `ricemath_steam_capi.dll` on Windows) from `target/release/` in the folder `packages/steam/lib/`. Then use a Composer path repository in the `composer.json` of your project:

```json
{
    "repositories": [{"type": "path", "url": "packages/steam"}],
    "require": {"ricemath/steam": "*"}
}
```

Then run `composer update ricemath/steam`.

The package looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_STEAM_LIB`.
2. The folder `lib/` of the package.
3. The system library path.

When none works, the error message names each place that was tried.

### The FFI extension

The extension `ffi` must be on, and `ffi.enable` must allow it. The command line allows FFI by default. For a program on the command line, you can set it with `php -d ffi.enable=1 your.php`. A web server (PHP-FPM or Apache) has the default `ffi.enable=preload`: FFI works only in a file that the server preloads. In `php.ini` set:

```ini
ffi.enable=preload
opcache.preload=/path/to/preload.php
```

and let `preload.php` do `require` on the file `vendor/autoload.php` and call `RiceMath\Steam\Steam::version()` one time. You can also set `ffi.enable=1` for a trusted server. Do not do this for code that you do not trust.

## Quick start

This program gets a result, shows an error and shows a result with a standard deviation. Run it from the folder of your project with `php -d ffi.enable=1`.

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\Steam\Measured;
use RiceMath\Steam\Steam;
use RiceMath\Steam\SteamException;
use RiceMath\Steam\Uncertain;

$s = Steam::region1(3.0, 300.0);
printf("rho = %.6f kg/m3, h = %.6f kJ/kg\n", $s->rho, $s->h);
try {
    Steam::region1(-1.0, 300.0);
} catch (SteamException $e) {
    echo $e->kind->name, ' ', $e->field, ': ', $e->reason, "\n";
}
$m = Uncertain::region1(new Measured(3.0, 0.01), new Measured(300.0, 0.5));
printf("rho = %.3f +- %.3f kg/m3, note %d\n", $m->rho->value, $m->rho->stdDev, $m->rho->note);
```

It prints:

```text
rho = 997.852940 kg/m3, h = 115.331273 kJ/kg
InvalidInput p: must be finite and greater than 0
rho = 997.853 +- 0.138 kg/m3, note 0
```

## Errors

Each function throws one exception class, `RiceMath\Steam\SteamException`. It has these fields: `kind` (an `ErrorKind`: `InvalidInput`, `OutOfRange`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, `InvalidStdDev` or `UncertainUnsupported`), `field` (the name of the input that is wrong), `reason` (the text), `position` (the place of the input, from 0, or null), and, when the library gives them, `expected`, `found`, `index`, `expectedValue` and `foundValue`. `getMessage()` gives the kind, the field and the reason. Read `field` and `reason` to see what to change. A library that cannot load the C library throws a `RuntimeException` that names each place that was tried.

## Functions

Every plain function is a static method of the class `Steam`. A method with `F32` at its end is the `float` form: the C library calculates in `double` and rounds each result one time to `float`. PHP numbers are always `double`, so the `F32` result is the rounded value as a PHP `float`. Write your numbers with a decimal point (`3.0`). A *state* is a `State` object with the fields `p` pressure (MPa), `t` temperature (K), `rho` density (kg/m³), `v` volume (m³/kg), `u` energy (kJ/kg), `h` enthalpy (kJ/kg), `s` entropy (kJ/(kg K)), `cp` and `cv` heat capacities (kJ/(kg K)) and `w` speed of sound (m/s). `regionOf` gives a `Region`. `steamState` gives a `WholeState`: a state and the saturation data (a field is null when the library has no value for it). `Steam::version()` gives the version of the C library.

The table has one line for each function of the C library. The words are the same as on the page [functions](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/functions.md).

<!-- functions:begin -->

| Function | Inputs and units | Result and unit | Other forms |
|---|---|---|---|
| `Steam::region1` | p MPa, t K | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::region1F32`, `Uncertain::region1`, `Uncertain::region1F32`, `Uncertain::region1Propagate` |
| `Steam::region2` | p MPa, t K | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::region2F32`, `Uncertain::region2`, `Uncertain::region2F32`, `Uncertain::region2Propagate` |
| `Steam::region3` | rho kg/m³, t K | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::region3F32`, `Uncertain::region3`, `Uncertain::region3F32`, `Uncertain::region3Propagate` |
| `Steam::region5` | p MPa, t K | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::region5F32`, `Uncertain::region5`, `Uncertain::region5F32`, `Uncertain::region5Propagate` |
| `Steam::statePt` | p MPa, t K | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::statePtF32`, `Uncertain::statePt`, `Uncertain::statePtF32`, `Uncertain::statePtPropagate` |
| `Steam::saturatedLiquid` | t K | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::saturatedLiquidF32`, `Uncertain::saturatedLiquid`, `Uncertain::saturatedLiquidF32`, `Uncertain::saturatedLiquidPropagate` |
| `Steam::saturatedVapor` | t K | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::saturatedVaporF32`, `Uncertain::saturatedVapor`, `Uncertain::saturatedVaporF32`, `Uncertain::saturatedVaporPropagate` |
| `Steam::saturationPressure` | t K | MPa | `Steam::saturationPressureF32`, `Uncertain::saturationPressure`, `Uncertain::saturationPressureF32`, `Uncertain::saturationPressurePropagate` |
| `Steam::saturationTemperature` | p MPa | K | `Steam::saturationTemperatureF32`, `Uncertain::saturationTemperature`, `Uncertain::saturationTemperatureF32`, `Uncertain::saturationTemperaturePropagate` |
| `Steam::b23Pressure` | t K | MPa | `Steam::b23PressureF32`, `Uncertain::b23Pressure`, `Uncertain::b23PressureF32`, `Uncertain::b23PressurePropagate` |
| `Steam::b23Temperature` | p MPa | K | `Steam::b23TemperatureF32`, `Uncertain::b23Temperature`, `Uncertain::b23TemperatureF32`, `Uncertain::b23TemperaturePropagate` |
| `Steam::surfaceTension` | t K | N/m | `Steam::surfaceTensionF32`, `Uncertain::surfaceTension`, `Uncertain::surfaceTensionF32`, `Uncertain::surfaceTensionPropagate` |
| `Steam::viscosity` | rho kg/m³, t K | Pa s | `Steam::viscosityF32`, `Uncertain::viscosity`, `Uncertain::viscosityF32`, `Uncertain::viscosityPropagate` |
| `Steam::thermalConductivityBackground` | rho kg/m³, t K | W/(m K) | `Steam::thermalConductivityBackgroundF32`, `Uncertain::thermalConductivityBackground`, `Uncertain::thermalConductivityBackgroundF32`, `Uncertain::thermalConductivityBackgroundPropagate` |
| `Steam::thermalConductivity` | p MPa, t K | W/(m K) | `Steam::thermalConductivityF32`, `Uncertain::thermalConductivity`, `Uncertain::thermalConductivityF32`, `Uncertain::thermalConductivityPropagate` |
| `Steam::thermalConductivityRhoT` | rho kg/m³, t K | W/(m K) | `Steam::thermalConductivityRhoTF32`, `Uncertain::thermalConductivityRhoT`, `Uncertain::thermalConductivityRhoTF32`, `Uncertain::thermalConductivityRhoTPropagate` |
| `Steam::region2Metastable` | p MPa, t K | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::region2MetastableF32`, `Uncertain::region2Metastable`, `Uncertain::region2MetastableF32`, `Uncertain::region2MetastablePropagate` |
| `Steam::dielectricConstant` | t K, rho kg/m³ | none | `Steam::dielectricConstantF32`, `Uncertain::dielectricConstant`, `Uncertain::dielectricConstantF32`, `Uncertain::dielectricConstantPropagate` |
| `Steam::refractiveIndex` | t K, rho kg/m³, wavelength µm | none | `Steam::refractiveIndexF32`, `Uncertain::refractiveIndex`, `Uncertain::refractiveIndexF32`, `Uncertain::refractiveIndexPropagate` |
| `Steam::regionOf` | p MPa, t K | Region code | `Steam::regionOfF32` |
| `Steam::saturationPressureSlope` | t K | MPa/K | `Steam::saturationPressureSlopeF32`, `Uncertain::saturationPressureSlope`, `Uncertain::saturationPressureSlopeF32`, `Uncertain::saturationPressureSlopePropagate` |
| `Steam::saturationTemperatureSlope` | p MPa | K/MPa | `Steam::saturationTemperatureSlopeF32`, `Uncertain::saturationTemperatureSlope`, `Uncertain::saturationTemperatureSlopeF32`, `Uncertain::saturationTemperatureSlopePropagate` |
| `Steam::vaporizationEnthalpy` | t K | kJ/kg | `Steam::vaporizationEnthalpyF32`, `Uncertain::vaporizationEnthalpy`, `Uncertain::vaporizationEnthalpyF32`, `Uncertain::vaporizationEnthalpyPropagate` |
| `Steam::region3Pt` | p MPa, t K | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::region3PtF32`, `Uncertain::region3Pt`, `Uncertain::region3PtF32`, `Uncertain::region3PtPropagate` |
| `Steam::saturatedLiquidRegion3` | t K | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::saturatedLiquidRegion3F32`, `Uncertain::saturatedLiquidRegion3`, `Uncertain::saturatedLiquidRegion3F32`, `Uncertain::saturatedLiquidRegion3Propagate` |
| `Steam::saturatedVaporRegion3` | t K | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::saturatedVaporRegion3F32`, `Uncertain::saturatedVaporRegion3`, `Uncertain::saturatedVaporRegion3F32`, `Uncertain::saturatedVaporRegion3Propagate` |
| `Steam::region5ThermalCoefficients` | p MPa, t K | list [alpha 1/K, kappa 1/MPa, mu K/MPa] | `Steam::region5ThermalCoefficientsF32`, `Uncertain::region5ThermalCoefficients`, `Uncertain::region5ThermalCoefficientsF32`, `Uncertain::region5ThermalCoefficientsPropagate` |
| `Steam::region5Ph` | p MPa, h kJ/kg | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::region5PhF32`, `Uncertain::region5Ph`, `Uncertain::region5PhF32`, `Uncertain::region5PhPropagate` |
| `Steam::region5Ps` | p MPa, s kJ/(kg K) | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::region5PsF32`, `Uncertain::region5Ps`, `Uncertain::region5PsF32`, `Uncertain::region5PsPropagate` |
| `Steam::statePh` | p MPa, h kJ/kg | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::statePhF32`, `Uncertain::statePh`, `Uncertain::statePhF32`, `Uncertain::statePhPropagate` |
| `Steam::statePs` | p MPa, s kJ/(kg K) | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::statePsF32`, `Uncertain::statePs`, `Uncertain::statePsF32`, `Uncertain::statePsPropagate` |
| `Steam::thermalCoefficientsPt` | p MPa, t K | list [alpha 1/K, kappa 1/MPa, mu K/MPa] | `Steam::thermalCoefficientsPtF32`, `Uncertain::thermalCoefficientsPt`, `Uncertain::thermalCoefficientsPtF32`, `Uncertain::thermalCoefficientsPtPropagate` |
| `Steam::qualityPh` | p MPa, h kJ/kg | none | `Steam::qualityPhF32`, `Uncertain::qualityPh`, `Uncertain::qualityPhF32`, `Uncertain::qualityPhPropagate` |
| `Steam::qualityPs` | p MPa, s kJ/(kg K) | none | `Steam::qualityPsF32`, `Uncertain::qualityPs`, `Uncertain::qualityPsF32`, `Uncertain::qualityPsPropagate` |
| `Steam::wetPropertiesPx` | p MPa, x none | list [v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K)] | `Steam::wetPropertiesPxF32`, `Uncertain::wetPropertiesPx`, `Uncertain::wetPropertiesPxF32`, `Uncertain::wetPropertiesPxPropagate` |
| `Steam::statePx` | p MPa, x none | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::statePxF32` |
| `Steam::stateTx` | t K, x none | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::stateTxF32` |
| `Steam::stateTv` | t K, v m³/kg | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::stateTvF32` |
| `Steam::stateTrho` | t K, rho kg/m³ | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::stateTrhoF32` |
| `Steam::statePv` | p MPa, v m³/kg | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::statePvF32` |
| `Steam::stateHs` | h kJ/kg, s kJ/(kg K) | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::stateHsF32` |
| `Steam::ionizationPkw` | t K, rho kg/m³ | none | `Steam::ionizationPkwF32` |
| `Steam::ionizationPkwPt` | p MPa, t K | none | `Steam::ionizationPkwPtF32` |
| `Steam::ionizationPkwSaturatedLiquid` | t K | none | `Steam::ionizationPkwSaturatedLiquidF32` |
| `Steam::neutralPh` | p MPa, t K | none | `Steam::neutralPhF32` |
| `Steam::property` | output code, input1 code, value1 MPa, input2 code, value2 MPa | unit of the output asked for | `Steam::propertyF32` |
| `Steam::propertyText` | output text, input1 text, value1 MPa, input2 text, value2 MPa | unit of the output asked for | `Steam::propertyTextF32` |
| `Steam::pressuresTs` | t K, s kJ/(kg K) | list of 2 pressures, MPa | `Steam::pressuresTsF32` |
| `Steam::stateTs` | t K, s kJ/(kg K) | State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | `Steam::stateTsF32` |
| `Steam::steamState` | p MPa, t K | WholeState (a State and the saturation data) | `Steam::steamStateF32` |
| `Native::errorKind(status)` (C: `rm_steam_error_kind`) | status code | kind number | none |
| `Native::errorKindName(status)` (C: `rm_steam_error_kind_name`) | status code | kind name | none |
| `Steam::version()` (C: `rm_steam_version`) | none | version text | none |
| `rm_steam_b23_pressure_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_b23_pressure_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_b23_temperature_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_b23_temperature_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_property_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_property_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_property_text_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_property_text_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_thermal_conductivity_background_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_thermal_conductivity_background_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_thermal_conductivity_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_thermal_conductivity_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_thermal_conductivity_rho_t_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_thermal_conductivity_rho_t_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_dielectric_constant_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_dielectric_constant_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_ionization_pkw_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_ionization_pkw_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_ionization_pkw_pt_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_ionization_pkw_pt_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_ionization_pkw_saturated_liquid_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_ionization_pkw_saturated_liquid_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_neutral_ph_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_neutral_ph_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_refractive_index_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_refractive_index_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region1_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region1_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region2_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region2_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region2_metastable_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region2_metastable_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region3_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region3_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region3_pt_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region3_pt_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturated_liquid_region3_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturated_liquid_region3_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturated_vapor_region3_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturated_vapor_region3_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturation_pressure_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturation_pressure_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturation_pressure_slope_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturation_pressure_slope_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturation_temperature_slope_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturation_temperature_slope_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_vaporization_enthalpy_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_vaporization_enthalpy_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturation_temperature_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturation_temperature_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region5_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region5_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region5_thermal_coefficients_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region5_thermal_coefficients_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region5_ph_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region5_ph_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region5_ps_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region5_ps_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region_of_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_region_of_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_pt_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_pt_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturated_liquid_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturated_liquid_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturated_vapor_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_saturated_vapor_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_ph_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_ph_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_ps_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_ps_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_thermal_coefficients_pt_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_thermal_coefficients_pt_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_quality_ph_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_quality_ph_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_quality_ps_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_quality_ps_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_wet_properties_px_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_wet_properties_px_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_px_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_px_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_tx_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_tx_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_pressures_ts_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_pressures_ts_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_ts_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_ts_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_tv_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_tv_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_trho_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_trho_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_pv_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_pv_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_hs_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_state_hs_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_surface_tension_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_surface_tension_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_viscosity_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_viscosity_i64` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_steam_state_ratio` | not in this package | the forms of this language come with its own task | none |
| `rm_steam_steam_state_i64` | not in this package | the forms of this language come with its own task | none |
| `Bulk::functionId(name)` (C: `rm_steam_function_id`) | name | id, or -4 unknown | none |
| `Bulk::functionCount()` (C: `rm_steam_function_count`) | none | number of functions | none |
| `Bulk::functionShape(id)` (C: `rm_steam_function_shape`) | id | [inputs, results] | none |
| `Bulk::callBatch(name, columns)` (C: `rm_steam_call_batch`) | columns of numbers, one per input | result columns | none |
| `rm_steam_call_batch_stats` | not in this package | Needs C structures that hold pointers to arrays; this release has no PHP form. | none |
| `rm_steam_summary_merge` | not in this package | Works on the statistics structures of rm_steam_call_batch_stats; this release has no PHP form. | none |
| `rm_steam_stats_merge` | not in this package | Works on the statistics structures of rm_steam_call_batch_stats; this release has no PHP form. | none |
| `Native::noteText(note)` (C: `rm_steam_note_text`) | note code | note text | none |

### `region1`

**In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.

Call: `Steam::region1`; see the table above for inputs and units.

### `region2`

**In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.

Call: `Steam::region2`; see the table above for inputs and units.

### `region2Metastable`

**In plain words:** Tells you the state of single-phase metastable vapor below saturation.

Call: `Steam::region2Metastable`; see the table above for inputs and units.

### `region3`

**In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.

Call: `Steam::region3`; see the table above for inputs and units.

### `region5`

**In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.

Call: `Steam::region5`; see the table above for inputs and units.

### `regionOf`

**In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.

Call: `Steam::regionOf`; see the table above for inputs and units.

### `statePt`

**In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.

Call: `Steam::statePt`; see the table above for inputs and units.

### `saturatedLiquid`

**In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.

Call: `Steam::saturatedLiquid`; see the table above for inputs and units.

### `saturatedVapor`

**In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.

Call: `Steam::saturatedVapor`; see the table above for inputs and units.

### `saturationPressure`

**In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.

Call: `Steam::saturationPressure`; see the table above for inputs and units.

### `saturationTemperature`

**In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.

Call: `Steam::saturationTemperature`; see the table above for inputs and units.

### `b23Pressure`

**In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.

Call: `Steam::b23Pressure`; see the table above for inputs and units.

### `b23Temperature`

**In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.

Call: `Steam::b23Temperature`; see the table above for inputs and units.

### `viscosity`

**In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.

Call: `Steam::viscosity`; see the table above for inputs and units.

### `thermalConductivityBackground`

**In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.

Call: `Steam::thermalConductivityBackground`; see the table above for inputs and units.

### `thermalConductivity`

**In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.

Call: `Steam::thermalConductivity`; see the table above for inputs and units.

### `thermalConductivityRhoT`

**In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).

Call: `Steam::thermalConductivityRhoT`; see the table above for inputs and units.

### `surfaceTension`

**In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.

Call: `Steam::surfaceTension`; see the table above for inputs and units.

### `dielectricConstant`

**In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.

Call: `Steam::dielectricConstant`; see the table above for inputs and units.

### `refractiveIndex`

**In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.

Call: `Steam::refractiveIndex`; see the table above for inputs and units.

Not in this language: b23_pressure_batch, b23_temperature_batch, saturation_pressure_batch, saturation_temperature_batch, batch_kernel

<!-- functions:end -->

## Numbers with an uncertainty

The class `Uncertain` has a method for each function that can give a standard deviation. Give each input as a `Measured` (`new Measured(value, stdDev)`, or `Measured::exact(value)` for a number with no uncertainty). The result is a `Measured` (or a `StateMeasured`, or a list of `Measured`) with `value`, `stdDev`, `note` and `noteText`. The inputs are independent. ALWAYS read `note`: 0 means nothing to report. A note `near_limit` (kind 1) means that an input is within 2 standard deviations of a limit of the function. A note `unavailable` (kind 2) means that the value and the `stdDev` are NaN. A negative, infinite or NaN `stdDev` throws `InvalidStdDev`. The methods with `Propagate` at the end take lists (`$value`, `$stdDev`, and a correlation matrix or null) and give a `Propagation` with `results` and, when you ask for it, the `gradient`. Read the guide [numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md) before you use these numbers.

## Bulk call for a whole column

`Bulk::functionId($name)`, `Bulk::functionCount()` and `Bulk::functionShape($id)` tell you about the functions. `Bulk::callBatch($name, $columns)` calls one function for many rows: `$columns` has one list of numbers for each input (a list with one number is used for every row). It gives `results` (one list for each result) and `status` (one number for each row: 0 is good; a bad row has NaN results and a status above 0). The calls `rm_steam_call_batch_stats`, `rm_steam_summary_merge` and `rm_steam_stats_merge` are not in this package.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
