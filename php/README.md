# steam, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

PLACEHOLDER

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
| `Native::errorKind(status)` | status code | kind number | none |
| `Native::errorKindName(status)` | status code | kind name | none |
| `Steam::version()` | none | version text | none |
| `Bulk::functionId(name)` | name | id, or -4 unknown | none |
| `Bulk::functionCount()` | none | number of functions | none |
| `Bulk::functionShape(id)` | id | [inputs, results] | none |
| `Bulk::callBatch(name, columns)` | columns of numbers, one per input | result columns | none |
| `rm_steam_call_batch_stats` | not in this package | Needs C structures that hold pointers to arrays; this release has no PHP form. | none |
| `rm_steam_summary_merge` | not in this package | Works on the statistics structures of rm_steam_call_batch_stats; this release has no PHP form. | none |
| `rm_steam_stats_merge` | not in this package | Works on the statistics structures of rm_steam_call_batch_stats; this release has no PHP form. | none |
| `Native::noteText(note)` | note code | note text | none |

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

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
