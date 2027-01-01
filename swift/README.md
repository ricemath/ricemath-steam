# steam, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that point. Engineers use it for boilers, turbines, pipes and heating plants. Scientists use it for models and checks. For example, you ask what water is like at 3 MPa and 300 K, and you learn its density and enthalpy.

This package is the Swift version, for Swift 6 on Linux. It uses the C library of this project through a system library target. It needs no other package. The parts for iPhone and Mac are not in this release.

## Install

The package is in this repository, in the folder `swift/`. It is not in a package index. Build the C library with cargo, then use the folder as a path dependency.

1. Build the C library from a checkout of this repository:

```text
cargo build --release -p ricemath-steam-capi
```

2. Add the folder `swift/` as a path dependency in your `Package.swift`:

```swift
// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "MyProgram",
    dependencies: [.package(path: "../ricemath-steam/swift")],
    targets: [
        .executableTarget(
            name: "MyProgram",
            dependencies: [.product(name: "RiceMathSteam", package: "swift")]
        ),
    ]
)
```

3. Build and run with the path of the C library. Replace `/path/to/ricemath-steam` with the path of your checkout:

```text
swift build -Xlinker -L/path/to/ricemath-steam/target/release \
  -Xlinker -rpath -Xlinker /path/to/ricemath-steam/target/release
```

## Quick start

This program gets a result, a result with a standard deviation, and an error:

```swift
import Foundation
import RiceMathSteam

do {
    let state = try Steam.region1(3.0, 300.0)
    print(String(format: "rho = %.6f kg/m3, h = %.6f kJ/kg", state.rho, state.h))
    let measured = try Steam.region1(Measured(3.0, stdDev: 0.05), Measured(300.0, stdDev: 2.0))
    print(String(format: "h = %.4f kJ/kg, std dev = %.4f, note = %@", measured.h.value, measured.h.stdDev, measured.h.note.text))
    _ = try Steam.region1(-1.0, 300.0)
} catch let error as SteamError {
    print("\(error.kind) \(error.field): \(error.reason)")
}
```

```text
rho = 997.852940 kg/m3, h = 115.331273 kJ/kg
h = 115.3313 kJ/kg, std dev = 8.3462, note = no note
invalidInput p: must be finite and greater than 0
```

## Functions

Every function is a static function of `Steam`. Each function has a `Double` form and a `Float` form. The C library calculates in `Double` and rounds each `Float` result once. Write your numbers with a decimal point (`3.0`): a number with no decimal point is a `Double` too.

A *state* is a `State` struct (or a `StateF32` struct for `Float`). It has the fields `p` pressure (MPa), `t` temperature (K), `rho` density (kg/m³), `v` volume (m³/kg), `u` energy (kJ/kg), `h` enthalpy (kJ/kg), `s` entropy (kJ/(kg K)), `cp` and `cv` heat capacities (kJ/(kg K)) and `w` speed of sound (m/s). All result types are `Sendable` structs.

Units for all functions: pressure `p` in MPa, temperature `t` in K, density `rho` in kg/m³, enthalpy `h` in kJ/kg, entropy `s` in kJ/(kg K), vapor mass fraction `x` with no unit. `Steam.version()` gives the version of the C library.

The table has one line for each function of the C library. The `Float` form, the `Measured` form (inputs and results with a standard deviation) and the `propagate` form (see below) share the line of their function. A line that says "not in this package" gives the reason.

<!-- swift-functions:start -->
| Function | Inputs | Result | Forms |
|---|---|---|---|
| `Steam.region1(p, t)` | p MPa, t K | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.region2(p, t)` | p MPa, t K | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.region3(rho, t)` | rho kg/m³, t K | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.region5(p, t)` | p MPa, t K | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.statePt(p, t)` | p MPa, t K | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.saturatedLiquid(t)` | t K | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.saturatedVapor(t)` | t K | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.saturationPressure(t)` | t K | MPa | Double, Float, Measured, propagate |
| `Steam.saturationTemperature(p)` | p MPa | K | Double, Float, Measured, propagate |
| `Steam.b23Pressure(t)` | t K | MPa | Double, Float, Measured, propagate |
| `Steam.b23Temperature(p)` | p MPa | K | Double, Float, Measured, propagate |
| `Steam.surfaceTension(t)` | t K | N/m | Double, Float, Measured, propagate |
| `Steam.viscosity(rho, t)` | rho kg/m³, t K | Pa s | Double, Float, Measured, propagate |
| `Steam.thermalConductivityBackground(rho, t)` | rho kg/m³, t K | W/(m K) | Double, Float, Measured, propagate |
| `Steam.thermalConductivity(p, t)` | p MPa, t K | W/(m K) | Double, Float, Measured, propagate |
| `Steam.thermalConductivityRhoT(rho, t)` | rho kg/m³, t K | W/(m K) | Double, Float, Measured, propagate |
| `Steam.region2Metastable(p, t)` | p MPa, t K | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.dielectricConstant(t, rho)` | t K, rho kg/m³ | no unit | Double, Float, Measured, propagate |
| `Steam.refractiveIndex(t, rho, wavelength)` | t K, rho kg/m³, wavelength µm | no unit | Double, Float, Measured, propagate |
| `Steam.regionOf(p, t)` | p MPa, t K | `Region` (no unit) | Double, Float |
| `Steam.saturationPressureSlope(t)` | t K | MPa/K | Double, Float, Measured, propagate |
| `Steam.saturationTemperatureSlope(p)` | p MPa | K/MPa | Double, Float, Measured, propagate |
| `Steam.vaporizationEnthalpy(t)` | t K | kJ/kg | Double, Float, Measured, propagate |
| `Steam.region3Pt(p, t)` | p MPa, t K | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.saturatedLiquidRegion3(t)` | t K | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.saturatedVaporRegion3(t)` | t K | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.region5ThermalCoefficients(p, t)` | p MPa, t K | [alpha 1/K, kappa 1/MPa, mu K/MPa] | Double, Float, Measured, propagate |
| `Steam.region5Ph(p, h)` | p MPa, h kJ/kg | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.region5Ps(p, s)` | p MPa, s kJ/(kg K) | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.statePh(p, h)` | p MPa, h kJ/kg | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.statePs(p, s)` | p MPa, s kJ/(kg K) | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float, Measured, propagate |
| `Steam.thermalCoefficientsPt(p, t)` | p MPa, t K | [alpha 1/K, kappa 1/MPa, mu K/MPa] | Double, Float, Measured, propagate |
| `Steam.qualityPh(p, h)` | p MPa, h kJ/kg | no unit | Double, Float, Measured, propagate |
| `Steam.qualityPs(p, s)` | p MPa, s kJ/(kg K) | no unit | Double, Float, Measured, propagate |
| `Steam.wetPropertiesPx(p, x)` | p MPa, x no unit | [v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K)] | Double, Float, Measured, propagate |
| `Steam.statePx(p, x)` | p MPa, x no unit | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float |
| `Steam.stateTx(t, x)` | t K, x no unit | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float |
| `Steam.stateTv(t, v)` | t K, v m³/kg | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float |
| `Steam.stateTrho(t, rho)` | t K, rho kg/m³ | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float |
| `Steam.statePv(p, v)` | p MPa, v m³/kg | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float |
| `Steam.stateHs(h, s)` | h kJ/kg, s kJ/(kg K) | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float |
| `Steam.ionizationPkw(t, rho)` | t K, rho kg/m³ | no unit | Double, Float |
| `Steam.ionizationPkwPt(p, t)` | p MPa, t K | no unit | Double, Float |
| `Steam.ionizationPkwSaturatedLiquid(t)` | t K | no unit | Double, Float |
| `Steam.neutralPh(p, t)` | p MPa, t K | no unit | Double, Float |
| `error_kind` | | not in this package: the package gives an ErrorKind and never a status number | |
| `error_kind_name` | | not in this package: ErrorKind is an enum and has its own name | |
| `Steam.version()` | none | version of the C library, text | Double |
| `Steam.property(output, input1, value1, input2, value2)` | output property code or name, first input property, first value, unit of its property, second input property, second value, unit of its property | the property asked, in its own unit | Double, Float |
| `Steam.propertyText(output, input1, value1, input2, value2)` | output property code or name, first input property, first value, unit of its property, second input property, second value, unit of its property | as `property` | Double, Float |
| `Steam.pressuresTs(t, s)` | t K, s kJ/(kg K) | [pressure MPa, second pressure MPa or NaN] | Double, Float |
| `Steam.stateTs(t, s)` | t K, s kJ/(kg K) | `State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), cp kJ/(kg K), cv kJ/(kg K), w m/s | Double, Float |
| `Steam.steamState(p, t)` | p MPa, t K | `WholeState`: phase, region, `State` and the saturation values | Double, Float |
| `b23_pressure_ratio` | | not in this package: the forms of this language come with its own task | |
| `b23_pressure_i64` | | not in this package: the forms of this language come with its own task | |
| `b23_temperature_ratio` | | not in this package: the forms of this language come with its own task | |
| `b23_temperature_i64` | | not in this package: the forms of this language come with its own task | |
| `property_ratio` | | not in this package: the forms of this language come with its own task | |
| `property_i64` | | not in this package: the forms of this language come with its own task | |
| `property_text_ratio` | | not in this package: the forms of this language come with its own task | |
| `property_text_i64` | | not in this package: the forms of this language come with its own task | |
| `thermal_conductivity_background_ratio` | | not in this package: the forms of this language come with its own task | |
| `thermal_conductivity_background_i64` | | not in this package: the forms of this language come with its own task | |
| `thermal_conductivity_ratio` | | not in this package: the forms of this language come with its own task | |
| `thermal_conductivity_i64` | | not in this package: the forms of this language come with its own task | |
| `thermal_conductivity_rho_t_ratio` | | not in this package: the forms of this language come with its own task | |
| `thermal_conductivity_rho_t_i64` | | not in this package: the forms of this language come with its own task | |
| `dielectric_constant_ratio` | | not in this package: the forms of this language come with its own task | |
| `dielectric_constant_i64` | | not in this package: the forms of this language come with its own task | |
| `ionization_pkw_ratio` | | not in this package: the forms of this language come with its own task | |
| `ionization_pkw_i64` | | not in this package: the forms of this language come with its own task | |
| `ionization_pkw_pt_ratio` | | not in this package: the forms of this language come with its own task | |
| `ionization_pkw_pt_i64` | | not in this package: the forms of this language come with its own task | |
| `ionization_pkw_saturated_liquid_ratio` | | not in this package: the forms of this language come with its own task | |
| `ionization_pkw_saturated_liquid_i64` | | not in this package: the forms of this language come with its own task | |
| `neutral_ph_ratio` | | not in this package: the forms of this language come with its own task | |
| `neutral_ph_i64` | | not in this package: the forms of this language come with its own task | |
| `refractive_index_ratio` | | not in this package: the forms of this language come with its own task | |
| `refractive_index_i64` | | not in this package: the forms of this language come with its own task | |
| `region1_ratio` | | not in this package: the forms of this language come with its own task | |
| `region1_i64` | | not in this package: the forms of this language come with its own task | |
| `region2_ratio` | | not in this package: the forms of this language come with its own task | |
| `region2_i64` | | not in this package: the forms of this language come with its own task | |
| `region2_metastable_ratio` | | not in this package: the forms of this language come with its own task | |
| `region2_metastable_i64` | | not in this package: the forms of this language come with its own task | |
| `region3_ratio` | | not in this package: the forms of this language come with its own task | |
| `region3_i64` | | not in this package: the forms of this language come with its own task | |
| `region3_pt_ratio` | | not in this package: the forms of this language come with its own task | |
| `region3_pt_i64` | | not in this package: the forms of this language come with its own task | |
| `saturated_liquid_region3_ratio` | | not in this package: the forms of this language come with its own task | |
| `saturated_liquid_region3_i64` | | not in this package: the forms of this language come with its own task | |
| `saturated_vapor_region3_ratio` | | not in this package: the forms of this language come with its own task | |
| `saturated_vapor_region3_i64` | | not in this package: the forms of this language come with its own task | |
| `saturation_pressure_ratio` | | not in this package: the forms of this language come with its own task | |
| `saturation_pressure_i64` | | not in this package: the forms of this language come with its own task | |
| `saturation_pressure_slope_ratio` | | not in this package: the forms of this language come with its own task | |
| `saturation_pressure_slope_i64` | | not in this package: the forms of this language come with its own task | |
| `saturation_temperature_slope_ratio` | | not in this package: the forms of this language come with its own task | |
| `saturation_temperature_slope_i64` | | not in this package: the forms of this language come with its own task | |
| `vaporization_enthalpy_ratio` | | not in this package: the forms of this language come with its own task | |
| `vaporization_enthalpy_i64` | | not in this package: the forms of this language come with its own task | |
| `saturation_temperature_ratio` | | not in this package: the forms of this language come with its own task | |
| `saturation_temperature_i64` | | not in this package: the forms of this language come with its own task | |
| `region5_ratio` | | not in this package: the forms of this language come with its own task | |
| `region5_i64` | | not in this package: the forms of this language come with its own task | |
| `region5_thermal_coefficients_ratio` | | not in this package: the forms of this language come with its own task | |
| `region5_thermal_coefficients_i64` | | not in this package: the forms of this language come with its own task | |
| `region5_ph_ratio` | | not in this package: the forms of this language come with its own task | |
| `region5_ph_i64` | | not in this package: the forms of this language come with its own task | |
| `region5_ps_ratio` | | not in this package: the forms of this language come with its own task | |
| `region5_ps_i64` | | not in this package: the forms of this language come with its own task | |
| `region_of_ratio` | | not in this package: the forms of this language come with its own task | |
| `region_of_i64` | | not in this package: the forms of this language come with its own task | |
| `state_pt_ratio` | | not in this package: the forms of this language come with its own task | |
| `state_pt_i64` | | not in this package: the forms of this language come with its own task | |
| `saturated_liquid_ratio` | | not in this package: the forms of this language come with its own task | |
| `saturated_liquid_i64` | | not in this package: the forms of this language come with its own task | |
| `saturated_vapor_ratio` | | not in this package: the forms of this language come with its own task | |
| `saturated_vapor_i64` | | not in this package: the forms of this language come with its own task | |
| `state_ph_ratio` | | not in this package: the forms of this language come with its own task | |
| `state_ph_i64` | | not in this package: the forms of this language come with its own task | |
| `state_ps_ratio` | | not in this package: the forms of this language come with its own task | |
| `state_ps_i64` | | not in this package: the forms of this language come with its own task | |
| `thermal_coefficients_pt_ratio` | | not in this package: the forms of this language come with its own task | |
| `thermal_coefficients_pt_i64` | | not in this package: the forms of this language come with its own task | |
| `quality_ph_ratio` | | not in this package: the forms of this language come with its own task | |
| `quality_ph_i64` | | not in this package: the forms of this language come with its own task | |
| `quality_ps_ratio` | | not in this package: the forms of this language come with its own task | |
| `quality_ps_i64` | | not in this package: the forms of this language come with its own task | |
| `wet_properties_px_ratio` | | not in this package: the forms of this language come with its own task | |
| `wet_properties_px_i64` | | not in this package: the forms of this language come with its own task | |
| `state_px_ratio` | | not in this package: the forms of this language come with its own task | |
| `state_px_i64` | | not in this package: the forms of this language come with its own task | |
| `state_tx_ratio` | | not in this package: the forms of this language come with its own task | |
| `state_tx_i64` | | not in this package: the forms of this language come with its own task | |
| `pressures_ts_ratio` | | not in this package: the forms of this language come with its own task | |
| `pressures_ts_i64` | | not in this package: the forms of this language come with its own task | |
| `state_ts_ratio` | | not in this package: the forms of this language come with its own task | |
| `state_ts_i64` | | not in this package: the forms of this language come with its own task | |
| `state_tv_ratio` | | not in this package: the forms of this language come with its own task | |
| `state_tv_i64` | | not in this package: the forms of this language come with its own task | |
| `state_trho_ratio` | | not in this package: the forms of this language come with its own task | |
| `state_trho_i64` | | not in this package: the forms of this language come with its own task | |
| `state_pv_ratio` | | not in this package: the forms of this language come with its own task | |
| `state_pv_i64` | | not in this package: the forms of this language come with its own task | |
| `state_hs_ratio` | | not in this package: the forms of this language come with its own task | |
| `state_hs_i64` | | not in this package: the forms of this language come with its own task | |
| `surface_tension_ratio` | | not in this package: the forms of this language come with its own task | |
| `surface_tension_i64` | | not in this package: the forms of this language come with its own task | |
| `viscosity_ratio` | | not in this package: the forms of this language come with its own task | |
| `viscosity_i64` | | not in this package: the forms of this language come with its own task | |
| `steam_state_ratio` | | not in this package: the forms of this language come with its own task | |
| `steam_state_i64` | | not in this package: the forms of this language come with its own task | |
| `Steam.bulk(name, columns)` | name | see bulk below | Double |
| `Steam.bulkFunctionCount()` | none | number of bulk functions | Double |
| `Steam.bulk(name, columns)` | name | checks the columns | Double |
| `Steam.bulk(name, columns)` | name, columns of Double | `BulkResult`: one column for each result, one status for each row | Double |
| `call_batch_stats` | | not in this package: the statistics structure holds raw pointers; use Steam.bulk and calculate the statistics in Swift | |
| `summary_merge` | | not in this package: the statistics structure is not in this package | |
| `stats_merge` | | not in this package: the statistics structure is not in this package | |
| `Note.text` | note | static text of a note | Double |

### `region1`

**In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.

Call `Steam.region1` with `Double` or `Float` numbers; see the table above.

### `region2`

**In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.

Call `Steam.region2` with `Double` or `Float` numbers; see the table above.

### `region3`

**In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.

Call `Steam.region3` with `Double` or `Float` numbers; see the table above.

### `region5`

**In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.

Call `Steam.region5` with `Double` or `Float` numbers; see the table above.

### `statePt`

**In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.

Call `Steam.statePt` with `Double` or `Float` numbers; see the table above.

### `saturatedLiquid`

**In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.

Call `Steam.saturatedLiquid` with `Double` or `Float` numbers; see the table above.

### `saturatedVapor`

**In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.

Call `Steam.saturatedVapor` with `Double` or `Float` numbers; see the table above.

### `saturationPressure`

**In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.

Call `Steam.saturationPressure` with `Double` or `Float` numbers; see the table above.

### `saturationTemperature`

**In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.

Call `Steam.saturationTemperature` with `Double` or `Float` numbers; see the table above.

### `b23Pressure`

**In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.

Call `Steam.b23Pressure` with `Double` or `Float` numbers; see the table above.

### `b23Temperature`

**In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.

Call `Steam.b23Temperature` with `Double` or `Float` numbers; see the table above.

### `surfaceTension`

**In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.

Call `Steam.surfaceTension` with `Double` or `Float` numbers; see the table above.

### `viscosity`

**In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.

Call `Steam.viscosity` with `Double` or `Float` numbers; see the table above.

### `thermalConductivityBackground`

**In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.

Call `Steam.thermalConductivityBackground` with `Double` or `Float` numbers; see the table above.

### `thermalConductivity`

**In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.

Call `Steam.thermalConductivity` with `Double` or `Float` numbers; see the table above.

### `thermalConductivityRhoT`

**In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).

Call `Steam.thermalConductivityRhoT` with `Double` or `Float` numbers; see the table above.

### `region2Metastable`

**In plain words:** Tells you the state of single-phase metastable vapor below saturation.

Call `Steam.region2Metastable` with `Double` or `Float` numbers; see the table above.

### `dielectricConstant`

**In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.

Call `Steam.dielectricConstant` with `Double` or `Float` numbers; see the table above.

### `refractiveIndex`

**In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.

Call `Steam.refractiveIndex` with `Double` or `Float` numbers; see the table above.

### `regionOf`

**In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.

Call `Steam.regionOf` with `Double` or `Float` numbers; see the table above.
<!-- swift-functions:end -->

## Errors

A function throws `SteamError` when the C library rejects the input. The program does not stop: catch the error and go on.

- `kind` is an `ErrorKind`: `invalidInput`, `outOfRange`, `noValue`, `nullPointer`, `panic`, `unknownError`, `invalidStdDev` or `uncertainUnsupported`. The package never gives you the status number of the C library.
- `field` is the name of the argument, and `reason` is the rule that failed. `argumentPosition` is the zero-based place of the argument, or `nil` when none is named.
- Invalid input means NaN, infinity or a pressure or temperature that is not more than 0. A function checks its arguments in order.

```swift
do {
    _ = try Steam.region1(-1.0, 300.0)
} catch let error as SteamError {
    print(error.kind, error.field, error.reason)
}
```

## Numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md) says when to use this, what `std_dev` means and how a warning looks.

You can skip this section. The plain calls do not change. A program that has a measured number with a standard deviation can use the `Measured` form of the same function. Give each input as `Measured(value, stdDev: sd)`, in the order of the plain call. A standard deviation of 0 means an exact input.

```swift
let plain = try Steam.region1(3.0, 300.0).h
let measured = try Steam.region1(Measured(3.0, stdDev: 0.05), Measured(300.0, stdDev: 2.0)).h
print(measured.value, measured.stdDev, measured.note.kind)
```

A result is a `MeasuredResult` with `value`, `stdDev` and `note`. ALWAYS read the note. `note.kind` is `.none` when there is nothing to report. It is `.nearLimit` when an input is within 2 standard deviations of a limit of the function: the first-order result may be wrong. It is `.unavailable` when the field has no value (`value` and `stdDev` are NaN). `note.inputPosition` names the input, and `note.text` is a plain text. A negative, infinite or NaN standard deviation throws `invalidStdDev`.

`Steam.propagate("region1", values: [3.0, 300.0], stdDevs: [0.05, 2.0])` gives a `Propagation` with the values, the standard deviations, the notes and the gradient (the derivative of each result by each input, output by input, row by row). Add `correlation:` for correlated inputs. The name ends with `_f32` for the `Float` form.

## Bulk call for a whole column

`Steam.bulk(name, columns)` runs one function of the bulk table on whole columns with one call into the C library. Each column is a `[Double]` of the rows, or of one value that is used for every row. It returns a `BulkResult` with `outputs` (one array for each result) and `status` (one code for each row: 0 good, 1 invalid_input, 2 out_of_range, 3 no_value). A bad row has NaN results. An unknown name, a wrong number of columns or a length that is not the rows and not 1 throws a `SteamError`. `Steam.bulkFunctionCount()` gives the number of functions of the table.

## Threads and memory

Each call uses its own memory and keeps none after the call. You can call the functions from many threads at once. The tests do it with 4 threads.

## Accuracy

The tests compare every result with a table of reference values for many test points, for `Double` and for `Float`. Each result stays within the tolerance of its row. The test points do not cover every possible input, so the tests do not prove a bound for all inputs. The measured error of each function is in the [validation report](https://github.com/ricemath/ricemath-steam/blob/main/docs/validation-report.json).

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: b23_pressure_batch, b23_temperature_batch, saturation_pressure_batch, saturation_temperature_batch, batch_kernel

## Release notes

Newest first. The Swift package uses the version of the Rust crate. Version 0 makes no stability promise.

- **Unreleased:** The Swift package is in this repository, for Swift 6 on Linux. It is not in a package index. Build it from a checkout. The parts for iPhone and Mac are not in this release.

The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-steam/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-steam/issues). The source of this page is in [the swift folder](https://github.com/ricemath/ricemath-steam/tree/main/swift).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
