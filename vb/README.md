# steam, for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that point. Engineers use it for boilers, turbines, pipes and heat exchangers.

This page is for Visual Basic (VB.NET) on .NET 10 or newer. There is no second package: Visual Basic calls the assembly `RiceMath.Steam` of the page [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md). VBA in Office (Excel macros) is not covered here. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md).

## Install

```sh
dotnet add package RiceMath.Steam --version 0.1.2
```

If the registry does not have this version, build it from the source. You need the Rust tools and the .NET SDK.

```sh
git clone https://github.com/ricemath/ricemath-steam.git
cd ricemath-steam
cargo build --release -p ricemath-steam-capi
```

Add a project reference to the C# project in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Steam.csproj" />
</ItemGroup>
```

Set the environment variable `RICEMATH_STEAM_LIB` to the C library that the build writes, for example `target/release/libricemath_steam_capi.so` on Linux. When the library is not found, the error message names this variable and the file name.

## Quick start

This program gets a result and shows an error:

```vb
Imports RiceMath.Steam

Module Example
    Sub Main()
        Dim s As State = Steam.Region1(3.0, 300.0)
        Console.WriteLine("rho = " & s.Rho.ToString("F6", Globalization.CultureInfo.InvariantCulture) & " kg/m3")
        Try
            Steam.Region1(-1.0, 300.0)
        Catch e As SteamException
            Console.WriteLine(e.Kind.ToString() & " " & e.Field & ": " & e.Reason)
        End Try
    End Sub
End Module
```

```text
rho = 997.852940 kg/m3
InvalidInput p: must be finite and greater than 0
```

The folder `vb/example/` has this program as a project.

## Functions

Every function is a `Shared` method of the class `Steam`. Each function has a `Double` form and a `Single` form. A *state* is a `State` structure (a `StateF32` for `Single`). Units: pressure `p` in MPa, temperature `t` in K, density `rho` in kg/m³, enthalpy `h` in kJ/kg, entropy `s` in kJ/(kg K), vapor mass fraction `x` with no unit. The names and the types are the same as on the page [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md).

| Function | What it does |
|---|---|
| `Region1` | Tells you the full state of liquid water, when you know its pressure and temperature. |
| `Region2` | Tells you the full state of steam, when you know its pressure and temperature. |
| `Region3` | Tells you the full state of dense water near the critical point, when you know its density and temperature. |
| `Region5` | Tells you the full state of very hot steam, when you know its pressure and temperature. |
| `StatePt` | Tells you the state of water when you know only pressure and temperature. |
| `SaturatedLiquid` | Tells you the state of liquid water at its boiling point, when you know the temperature. |
| `SaturatedVapor` | Tells you the state of steam at its boiling point, when you know the temperature. |
| `SaturationPressure` | Tells you at which pressure water boils, when you know the temperature. |
| `SaturationTemperature` | Tells you at which temperature water boils, when you know the pressure. |
| `B23Pressure` | Tells you the pressure on the line between steam and dense water, when you know the temperature. |
| `B23Temperature` | Tells you the temperature on the line between steam and dense water, when you know the pressure. |
| `SurfaceTension` | Tells you how strongly the surface of liquid water pulls, when you know the temperature. |
| `Viscosity` | Tells you how thick the water or steam is, when you know its density and temperature. |
| `ThermalConductivityBackground` | Tells you how well water or steam carries heat, when you know its density and temperature. |
| `ThermalConductivity` | Tells you how well water or steam carries heat, when you know its pressure and temperature. |
| `ThermalConductivityRhoT` | The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3). |
| `Region2Metastable` | Tells you the state of single-phase metastable vapor below saturation. |
| `DielectricConstant` | Tells you how strongly water responds to a static electric field, compared with a vacuum. |
| `RefractiveIndex` | Tells you how much light slows down in water or steam, compared with a vacuum. |
| `RegionOf` | Tells you which IF97 zone holds a point, when you know its pressure and temperature. |
| `SaturationPressureSlope` | Tells you how fast the boiling pressure rises with temperature, when you know the temperature. |
| `SaturationTemperatureSlope` | Tells you how fast the boiling temperature rises with pressure, when you know the pressure. |
| `VaporizationEnthalpy` | Tells you how much heat turns one kilogram of boiling water into steam, when you know the temperature. |
| `Region3Pt` | Tells you the full state of dense water near the critical point, when you know its pressure and temperature. |
| `SaturatedLiquidRegion3` | Tells you the state of liquid water at its boiling point near the critical point, when you know the temperature. |
| `SaturatedVaporRegion3` | Tells you the state of steam at its boiling point near the critical point, when you know the temperature. |
| `Region5ThermalCoefficients` | Tells you how very hot steam reacts to heat and pressure changes, when you know its pressure and temperature. |
| `Region5Ph` | Tells you the state of very hot steam, when you know its pressure and enthalpy. |
| `Region5Ps` | Tells you the state of very hot steam, when you know its pressure and entropy. |
| `StatePh` | Tells you the state of single-phase water, when you know its pressure and enthalpy. |
| `StatePs` | Tells you the state of single-phase water, when you know its pressure and entropy. |
| `ThermalCoefficientsPt` | Tells you how liquid water or steam reacts to heat and pressure changes, when you know its pressure and temperature. |
| `QualityPh` | Tells you how much of wet steam is vapor, when you know its pressure and enthalpy. |
| `QualityPs` | Tells you how much of wet steam is vapor, when you know its pressure and entropy. |
| `WetPropertiesPx` | Tells you the volume, energy, enthalpy and entropy of wet steam, when you know its pressure and vapor fraction. |
| `ThermalConductivity` | Tells you how well water or steam carries heat, when you know its pressure and temperature. |
| `ThermalConductivityRhoT` | The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3). |
| `Region2Metastable` | Tells you the state of single-phase metastable vapor below saturation. |
| `DielectricConstant` | Tells you how strongly water responds to a static electric field, compared with a vacuum. |
| `RefractiveIndex` | Tells you how much light slows down in water or steam, compared with a vacuum. |

Not in this language: b23_pressure_batch, b23_temperature_batch, saturation_pressure_batch, saturation_temperature_batch, batch_kernel

### `Region1`

**In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.

- **Call:** `Steam.Region1(p As Double, t As Double) As State` and `Steam.Region1(p As Single, t As Single) As StateF32`
- **Result:** a `State` (or a `StateF32` for `float` input) with density, energy, enthalpy, entropy, heat capacities and speed of sound (properties `P`, `T`, `Rho`, `V`, `U`, `H`, `S`, `Cp`, `Cv`, `W`).
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OutOfRange` if an input is outside its limits: pass values in range. `NoValue` if a result field is not finite. The function does not check that the water is really liquid.

### `Region2`

**In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.

- **Call:** `Steam.Region2(p As Double, t As Double) As State` and `Steam.Region2(p As Single, t As Single) As StateF32`
- **Result:** a `State` (or a `StateF32` for `float` input) with density, energy, enthalpy, entropy, heat capacities and speed of sound.
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OutOfRange` if an input is outside its limits: pass values in range. `NoValue` if a result field is not finite. The function does not check that the water is really steam.

### `Region3`

**In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.

- **Call:** `Steam.Region3(rho As Double, t As Double) As State` and `Steam.Region3(rho As Single, t As Single) As StateF32`
- **Result:** a `State` (or a `StateF32` for `float` input). Its pressure `P` is the pressure that the equation gives.
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OutOfRange` if an input is outside its limits: pass values in range. `NoValue` if a result field is not finite. The function does not check the zone boundaries.

### `Region5`

**In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.

- **Call:** `Steam.Region5(p As Double, t As Double) As State` and `Steam.Region5(p As Single, t As Single) As StateF32`
- **Result:** a `State` (or a `StateF32` for `float` input) with density, energy, enthalpy, entropy, heat capacities and speed of sound.
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OutOfRange` if an input is outside its limits: pass values in range. `NoValue` if a result field is not finite.

### `StatePt`

**In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.

- **Call:** `Steam.StatePt(p As Double, t As Double) As State` and `Steam.StatePt(p As Single, t As Single) As StateF32`
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0. `OutOfRange` if an input is outside its limits, or if the point is in region 3 (`p` is named): region 3 needs the density, so use `Region3` for it.

### `SaturatedLiquid`

**In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.

- **Call:** `Steam.SaturatedLiquid(t As Double) As State` and `Steam.SaturatedLiquid(t As Single) As StateF32`
- **Result:** a `State` (or a `StateF32` for `float` input) of the liquid on the saturation line.
- **Errors:** `InvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `t` is outside 273.15 to 623.15: pass a value in range. `NoValue` if a field is not finite.

### `SaturatedVapor`

**In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.

- **Call:** `Steam.SaturatedVapor(t As Double) As State` and `Steam.SaturatedVapor(t As Single) As StateF32`
- **Result:** a `State` (or a `StateF32` for `float` input) of the steam on the saturation line.
- **Errors:** `InvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `t` is outside 273.15 to 623.15: pass a value in range. `NoValue` if a field is not finite.

### `SaturationPressure`

**In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.

- **Call:** `Steam.SaturationPressure(t As Double) As Double` and `Steam.SaturationPressure(t As Single) As Single`
- **Result:** `double` (`float` for `float` input), the pressure in MPa.
- **Errors:** `InvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `t` is outside 273.15 to 647.096: pass a value in range. `NoValue` if the result is not finite.

### `SaturationTemperature`

**In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.

- **Call:** `Steam.SaturationTemperature(p As Double) As Double` and `Steam.SaturationTemperature(p As Single) As Single`
- **Result:** `double` (`float` for `float` input), the temperature in K.
- **Errors:** `InvalidInput` if `p` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `p` is outside its limits: pass a value in range. `NoValue` if the result is not finite.

### `B23Pressure`

**In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.

- **Call:** `Steam.B23Pressure(t As Double) As Double` and `Steam.B23Pressure(t As Single) As Single`
- **Result:** `double` (`float` for `float` input), in MPa. It is the pressure on the B23 line.
- **Errors:** `InvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `t` is outside 623.15 to 863.15: pass a value in range. `NoValue` if the result is not finite.

### `B23Temperature`

**In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.

- **Call:** `Steam.B23Temperature(p As Double) As Double` and `Steam.B23Temperature(p As Single) As Single`
- **Result:** `double` (`float` for `float` input), in K.
- **Errors:** `InvalidInput` if `p` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `p` is outside its limits: pass a value in range. `NoValue` if the result is not finite.

### `SurfaceTension`

**In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.

- **Call:** `Steam.SurfaceTension(t As Double) As Double` and `Steam.SurfaceTension(t As Single) As Single`
- **Result:** `double` (`float` for `float` input), the surface tension in N/m. It is zero at 647.096 K.
- **Errors:** `InvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `t` is outside its limits: pass a value in range.

### `Viscosity`

**In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.

- **Call:** `Steam.Viscosity(rho As Double, t As Double) As Double` and `Steam.Viscosity(rho As Single, t As Single) As Single`
- **Result:** `double` (`float` for `float` input), the viscosity in Pa s (the industrial form of the IAPWS release).
- **Errors:** `InvalidInput` if `rho` is NaN, infinite or negative, or `t` is NaN, infinite or not more than 0. `OutOfRange` if `t` is outside its limits. `NoValue` if the result is not finite.

### `ThermalConductivityBackground`

**In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.

- **Call:** `Steam.ThermalConductivityBackground(rho As Double, t As Double) As Double` and `Steam.ThermalConductivityBackground(rho As Single, t As Single) As Single`
- **Result:** `double` (`float` for `float` input), the thermal conductivity in W/(m K).
- **Errors:** `InvalidInput` if `rho` is NaN, infinite or negative, or `t` is NaN, infinite or not more than 0. `OutOfRange` if `t` is outside its limits. `NoValue` if the result is not finite.

### `ThermalConductivity`

**In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.

- **Call:** `Steam.ThermalConductivity(p As Double, t As Double) As Double` and `Steam.ThermalConductivity(p As Single, t As Single) As Single`
- **Result:** `double` (`float` for `float` input`, the thermal conductivity in W/(m K), with the critical enhancement.
- **Errors:** `InvalidInput` for NaN, infinite or negative input. `OutOfRange` outside the limits. `NoValue` if the result is not finite. A `SteamException` carries the kind.

### `ThermalConductivityRhoT`

**In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).

- **Call:** `Steam.ThermalConductivityRhoT(rho As Double, t As Double) As Double` and `Steam.ThermalConductivityRhoT(rho As Single, t As Single) As Single`
- **Result:** `double` (`float` for `float` input`, the thermal conductivity in W/(m K), with the critical enhancement.
- **Errors:** `InvalidInput` for NaN, infinite or negative input. `OutOfRange` outside the limits. `NoValue` if the result is not finite. A `SteamException` carries the kind.

### `Region2Metastable`

**In plain words:** Tells you the state of single-phase metastable vapor below saturation.

- **Call:** `Steam.Region2Metastable(p As Double, t As Double) As State` and `Steam.Region2Metastable(p As Single, t As Single) As StateF32`
- **Result:** `State` (`StateF32` for `float` input`, the state, with the units of `region2`.
- **Errors:** `InvalidInput` for NaN, infinite or negative input. `OutOfRange` outside the limits. `NoValue` if the result is not finite. A `SteamException` carries the kind.

### `DielectricConstant`

**In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.

- **Call:** `Steam.DielectricConstant(t As Double, rho As Double) As Double` and `Steam.DielectricConstant(t As Single, rho As Single) As Single`
- **Result:** `double` (`float` for `float` input`, the static dielectric constant (no unit).
- **Errors:** `InvalidInput` for NaN, infinite or negative input. `OutOfRange` outside the limits. `NoValue` if the result is not finite. A `SteamException` carries the kind.

### `RefractiveIndex`

**In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.

- **Call:** `Steam.RefractiveIndex(t As Double, rho As Double, wavelength As Double) As Double` and `Steam.RefractiveIndex(t As Single, rho As Single, wavelength As Single) As Single`
- **Result:** `double` (`float` for `float` input`, the refractive index (no unit).
- **Errors:** `InvalidInput` for NaN, infinite or negative input. `OutOfRange` outside the limits. `NoValue` if the result is not finite. A `SteamException` carries the kind.

### `RegionOf`

**In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.

- **Call:** `Steam.RegionOf(p As Double, t As Double) As Region` and `Steam.RegionOf(p As Single, t As Single) As Region`
- **Result:** a `Region`: `LIQUID`, `STEAM`, `DENSE_FLUID` or `HIGH_TEMPERATURE_STEAM`.
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0. `OutOfRange` if an input is outside its limits.

### `SaturationPressureSlope`

**In plain words:** Tells you how fast the boiling pressure rises with temperature, when you know the temperature.

- **Call:** `Steam.SaturationPressureSlope(t As Double) As Double` and `Steam.SaturationPressureSlope(t As Single) As Single`
- **Result:** `double` (`float` for `float` input), the slope dp/dt in MPa/K.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `t` is outside its limits. `NoValue` if the result is not finite.

### `SaturationTemperatureSlope`

**In plain words:** Tells you how fast the boiling temperature rises with pressure, when you know the pressure.

- **Call:** `Steam.SaturationTemperatureSlope(p As Double) As Double` and `Steam.SaturationTemperatureSlope(p As Single) As Single`
- **Result:** `double` (`float` for `float` input), the slope dt/dp in K/MPa.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `p` is outside its limits. `NoValue` if the result is not finite.

### `VaporizationEnthalpy`

**In plain words:** Tells you how much heat turns one kilogram of boiling water into steam, when you know the temperature.

- **Call:** `Steam.VaporizationEnthalpy(t As Double) As Double` and `Steam.VaporizationEnthalpy(t As Single) As Single`
- **Result:** `double` (`float` for `float` input), the enthalpy difference between steam and liquid, in kJ/kg.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `t` is outside its limits. `NoValue` if the result is not finite.

### `Region3Pt`

**In plain words:** Tells you the full state of dense water near the critical point, when you know its pressure and temperature. The function finds the density for you.

- **Call:** `Steam.Region3Pt(p As Double, t As Double) As State` and `Steam.Region3Pt(p As Single, t As Single) As StateF32`
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `p` or `t` is outside its limits, or if `p` is on the steam side of the B23 line: pass a point in region 3. `NoValue` if the density search fails or a field is not finite.

### `SaturatedLiquidRegion3`

**In plain words:** Tells you the state of liquid water at its boiling point near the critical point, when you know the temperature.

- **Call:** `Steam.SaturatedLiquidRegion3(t As Double) As State` and `Steam.SaturatedLiquidRegion3(t As Single) As StateF32`
- **Result:** a `State` (or a `StateF32` for `float` input) of the liquid on the saturation line.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `t` is outside 623.15 to 647.0: pass a value in range. `NoValue` if the search fails or a field is not finite.

### `SaturatedVaporRegion3`

**In plain words:** Tells you the state of steam at its boiling point near the critical point, when you know the temperature.

- **Call:** `Steam.SaturatedVaporRegion3(t As Double) As State` and `Steam.SaturatedVaporRegion3(t As Single) As StateF32`
- **Result:** a `State` (or a `StateF32` for `float` input) of the steam on the saturation line.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `t` is outside 623.15 to 647.0: pass a value in range. `NoValue` if the search fails or a field is not finite.

### `Region5ThermalCoefficients`

**In plain words:** Tells you how very hot steam reacts to heat and pressure changes, when you know its pressure and temperature. It gives the expansion, the compressibility and the Joule-Thomson coefficient.

- **Call:** `Steam.Region5ThermalCoefficients(p As Double, t As Double) As Double[]` and `Steam.Region5ThermalCoefficients(p As Single, t As Single) As Single[]`
- **Result:** a `double[3]` (a `float[3]` for `float` input) with `[alpha, kappa, mu]`: thermal expansion (1/K), isothermal compressibility (1/MPa) and Joule-Thomson coefficient (K/MPa).
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if an input is outside its limits. `NoValue` if a value is not finite.

### `Region5Ph`

**In plain words:** Tells you the state of very hot steam, when you know its pressure and enthalpy. The function finds the temperature for you.

- **Call:** `Steam.Region5Ph(p As Double, h As Double) As State` and `Steam.Region5Ph(p As Single, h As Single) As StateF32`
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `InvalidInput` if `p` is not finite and above 0, or `h` is not finite. `OutOfRange` if `p` is above 50 or the enthalpy gives a temperature outside region 5: pass an enthalpy that fits. `NoValue` if a field is not finite.

### `Region5Ps`

**In plain words:** Tells you the state of very hot steam, when you know its pressure and entropy. The function finds the temperature for you.

- **Call:** `Steam.Region5Ps(p As Double, s As Double) As State` and `Steam.Region5Ps(p As Single, s As Single) As StateF32`
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `InvalidInput` if `p` is not finite and above 0, or `s` is not finite. `OutOfRange` if `p` is above 50 or the entropy gives a temperature outside region 5: pass an entropy that fits. `NoValue` if a field is not finite.

### `StatePh`

**In plain words:** Tells you the state of single-phase water, when you know its pressure and enthalpy. The function finds the temperature for you.

- **Call:** `Steam.StatePh(p As Double, h As Double) As State` and `Steam.StatePh(p As Single, h As Single) As StateF32`
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `InvalidInput` if `p` is not finite and above 0, or `h` is not finite. `OutOfRange` if `p` is above 100, or the enthalpy is in the two-phase zone, in region 3 or outside the temperature limits: pass a single-phase enthalpy. `NoValue` if a field is not finite.

### `StatePs`

**In plain words:** Tells you the state of single-phase water, when you know its pressure and entropy. The function finds the temperature for you.

- **Call:** `Steam.StatePs(p As Double, s As Double) As State` and `Steam.StatePs(p As Single, s As Single) As StateF32`
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `InvalidInput` if `p` is not finite and above 0, or `s` is not finite. `OutOfRange` if `p` is above 100, or the entropy is in the two-phase zone, in region 3 or outside the temperature limits: pass a single-phase entropy. `NoValue` if a field is not finite.

### `ThermalCoefficientsPt`

**In plain words:** Tells you how liquid water or steam reacts to heat and pressure changes, when you know its pressure and temperature. It gives the expansion, the compressibility and the Joule-Thomson coefficient.

- **Call:** `Steam.ThermalCoefficientsPt(p As Double, t As Double) As Double[]` and `Steam.ThermalCoefficientsPt(p As Single, t As Single) As Single[]`
- **Result:** a `double[3]` (a `float[3]` for `float` input) with `[alpha, kappa, mu]`: thermal expansion (1/K), isothermal compressibility (1/MPa) and Joule-Thomson coefficient (K/MPa).
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if an input is outside its limits, or if the point is in region 3 (`p` is named): the function does not work there. `NoValue` if a value is not finite.

### `QualityPh`

**In plain words:** Tells you how much of wet steam is vapor, when you know its pressure and enthalpy. The answer is a mass fraction from 0 to 1.

- **Call:** `Steam.QualityPh(p As Double, h As Double) As Double` and `Steam.QualityPh(p As Single, h As Single) As Single`
- **Result:** `double` (`float` for `float` input), the vapor mass fraction, with no unit.
- **Errors:** `InvalidInput` if `p` is not finite and above 0, or `h` is not finite. `OutOfRange` if `p` is outside its limits, or `h` is not between the liquid and the vapor value: the water is not wet steam.

### `QualityPs`

**In plain words:** Tells you how much of wet steam is vapor, when you know its pressure and entropy. The answer is a mass fraction from 0 to 1.

- **Call:** `Steam.QualityPs(p As Double, s As Double) As Double` and `Steam.QualityPs(p As Single, s As Single) As Single`
- **Result:** `double` (`float` for `float` input), the vapor mass fraction, with no unit.
- **Errors:** `InvalidInput` if `p` is not finite and above 0, or `s` is not finite. `OutOfRange` if `p` is outside its limits, or `s` is not between the liquid and the vapor value: the water is not wet steam.

### `WetPropertiesPx`

**In plain words:** Tells you the volume, energy, enthalpy and entropy of wet steam, when you know its pressure and vapor fraction.

- **Call:** `Steam.WetPropertiesPx(p As Double, x As Double) As Double[]` and `Steam.WetPropertiesPx(p As Single, x As Single) As Single[]`
- **Result:** a `double[4]` (a `float[4]` for `float` input) with `[v, u, h, s]`: volume (m³/kg), energy (kJ/kg), enthalpy (kJ/kg) and entropy (kJ/(kg K)).
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0 in `p`, or a non-finite `x`. `OutOfRange` if `p` is outside its limits or `x` is outside 0 to 1.

### `ThermalConductivity`

**In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.

- **Call:** Steam.ThermalConductivity(20.0, 620.0)
- **Result:** A `double` (`float` for float inputs) in W/(m K).
- **Errors:** Throws `SteamException` with kind `InvalidInput` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OutOfRange` means a stated limit was exceeded; `NoValue` means the result is not finite. Checks follow argument order.

### `ThermalConductivityRhoT`

**In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).

- **Call:** Steam.ThermalConductivityRhoT(222.0, 647.35)
- **Result:** A `double` (`float` for float inputs) in W/(m K).
- **Errors:** Throws `SteamException` with kind `InvalidInput` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OutOfRange` means a stated limit was exceeded; `NoValue` means the result is not finite. Checks follow argument order.

### `Region2Metastable`

**In plain words:** Tells you the state of single-phase metastable vapor below saturation.

- **Call:** Steam.Region2Metastable(1.0, 450.0)
- **Result:** An `State` (`StateF32` for float inputs), with the same fields and units as `region2`. The example prints enthalpy in kJ/kg.
- **Errors:** Throws `SteamException` with kind `InvalidInput` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OutOfRange` means a stated limit was exceeded; `NoValue` means the result is not finite. Checks follow argument order.

### `DielectricConstant`

**In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.

- **Call:** Steam.DielectricConstant(300.0, 997.0)
- **Result:** A `double` (`float` for float inputs): relative permittivity, without units.
- **Errors:** Throws `SteamException` with kind `InvalidInput` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OutOfRange` means a stated limit was exceeded; `NoValue` means the result is not finite. Checks follow argument order.

### `RefractiveIndex`

**In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.

- **Call:** Steam.RefractiveIndex(273.15, 999.84, 0.589)
- **Result:** A `double` (`float` for float inputs): refractive index relative to vacuum, without units.
- **Errors:** Throws `SteamException` with kind `InvalidInput` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OutOfRange` means a stated limit was exceeded; `NoValue` means the result is not finite. Checks follow argument order.

## Errors

Each error is a `SteamException`. Catch it with `Try` and `Catch e As SteamException`. Its property `Kind` is an `ErrorKind`: `InvalidInput` (an input is NaN, infinite or not allowed), `OutOfRange` (an input is outside its limits), `NoValue`, `NullPointer`, `Panic`, `UnknownError`, and for numbers with an uncertainty `InvalidStdDev`, `UncertainUnsupported` and `Unavailable`. `Field` is the name of the argument that was rejected, `Reason` says why in words, and `ArgumentPosition` is its place (zero-based, or -1). The program goes on after the exception.

## Numbers with an uncertainty

Plain calls do not change. When a measured input has a standard deviation, give it as `New Measured(value, stdDev)` to the method with the same name. `Measured.Exact(x)` is an exact input. The result has `Value` (the same number as the plain call), `StdDev` (the standard deviation of the result) and `Gradient`. A state gives one such result for each field.

```vb
Imports RiceMath.Steam

Module Example
    Sub Main()
        Dim s As StateMeasured = Steam.Region1(New Measured(3.0, 0.05), New Measured(300.0, 2.0))
        Console.WriteLine("h = " & s.H.Value.ToString("F6", Globalization.CultureInfo.InvariantCulture) & " +/- " & s.H.StdDev.ToString("F6", Globalization.CultureInfo.InvariantCulture) & " kJ/kg")
        Console.WriteLine(Steam.SaturationPressure(New Measured(273.4, 0.2)))
    End Sub
End Module
```

```text
h = 115.331273 +/- 8.346151 kJ/kg
0.0006224069939472532 +/- 9.02764984888284E-06 [near_limit: input 't' is within 2 standard deviations of a limit]
```

The second line shows a note. `near_limit` means that the value plus or minus 2 standard deviations leaves the range of the input. The result is complete. The note is in `Warnings`. A value outside the range is an error, as in the plain call. When an output is unavailable, `IsAvailable` is false, and reading `Value` throws a `SteamException` of kind `Unavailable`.

For the idea behind these numbers, see [numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Bulk call for a whole column

`Steam.Bulk` calls one function for a whole column of numbers with one call into the C library. See the page [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) for its arguments.

## Help

Questions and faults: [the issue list of the project](https://github.com/ricemath/ricemath-steam/issues).

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
