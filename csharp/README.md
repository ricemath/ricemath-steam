# steam, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that point. Engineers use it for boilers, turbines, pipes and heating plants. Scientists use it for models and checks. For example, you ask what water is like at 3 MPa and 300 K, and you learn its density and enthalpy.

This package is the C# version, in the assembly `RiceMath.Steam` (namespace `RiceMath.Steam`). It uses the C library of this project through P/Invoke. It needs no other package. You can call it from F# and Visual Basic too.

## Install

You need .NET 10 or later.

The package is not on NuGet yet. Until then, build it from the source. You need the Rust tools and the .NET SDK.

```sh
git clone https://github.com/ricemath/ricemath-steam.git
cd ricemath-steam
cargo build --release -p ricemath-steam-capi
dotnet build csharp/src/RiceMath.Steam.csproj -c Release
dotnet add YourProject.csproj reference csharp/src/RiceMath.Steam.csproj
```

Set the environment variable `RICEMATH_STEAM_LIB` to the C library that the first build step writes, for example `target/release/libricemath_steam_capi.so` on Linux.

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.Steam
```

The package will have the C library for these platforms: linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The platform win-arm64 is not built (the release workflows build no Windows Arm library), so the package has no library for it. On win-arm64, set `RICEMATH_STEAM_LIB` to a library that you built.

To build and check the package yourself, run `bash csharp/pack.sh`. It packs the package into `target/csharp/pkg`, checks the metadata and runs the reference-value replay against that package from a local folder. The upload is not part of this repository: `ricemath/ricemath-publish` does it.

The package looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_STEAM_LIB`.
2. A library packed with the package, in the folder `runtimes/<platform>/native/` next to your program.
3. The system library path.

The file is `libricemath_steam_capi.so` on Linux, `libricemath_steam_capi.dylib` on macOS and `ricemath_steam_capi.dll` on Windows. When none works, the error message names the variable `RICEMATH_STEAM_LIB` and this file name.

## Quick start

This program gets a result and shows an error:

```csharp
using RiceMath.Steam;

State s = Steam.Region1(3.0, 300.0);
Console.WriteLine($"rho = {s.Rho:F6} kg/m3, h = {s.H:F6} kJ/kg");
try
{
    Steam.Region1(-1.0, 300.0);
}
catch (SteamException e)
{
    Console.WriteLine($"{e.Kind} {e.Field}: {e.Reason}");
}
```

```text
rho = 997.852940 kg/m3, h = 115.331273 kJ/kg
InvalidInput p: must be finite and greater than 0
```

### F#

```fsharp
open RiceMath.Steam

let s = Steam.Region1(3.0, 300.0)
printfn "rho = %.6f kg/m3" s.Rho
```

```text
rho = 997.852940 kg/m3
```

### Visual Basic

```vb
Imports RiceMath.Steam

Module Example
    Sub Main()
        Dim s As State = Steam.Region1(3.0, 300.0)
        Console.WriteLine("rho = " & s.Rho.ToString("F6", Globalization.CultureInfo.InvariantCulture) & " kg/m3")
    End Sub
End Module
```

```text
rho = 997.852940 kg/m3
```

## Functions

Every function is a static method of the class `Steam`. Each function has a `double` form and a `float` form. The C library calculates in `double` and rounds each `float` result once. Write your numbers with a decimal point (`3.0`): an `int` argument selects the `double` form.

A *state* is a `State` record struct (or a `StateF32` record struct for `float`). It has the properties `P` pressure (MPa), `T` temperature (K), `Rho` density (kg/m³), `V` volume (m³/kg), `U` energy (kJ/kg), `H` enthalpy (kJ/kg), `S` entropy (kJ/(kg K)), `Cp` and `Cv` heat capacities (kJ/(kg K)) and `W` speed of sound (m/s). A region is a `Region` enum value.

Units for all functions: pressure `p` in MPa, temperature `t` in K, density `rho` in kg/m³, enthalpy `h` in kJ/kg, entropy `s` in kJ/(kg K), vapor mass fraction `x` with no unit. `Version()` gives the version of the C library.

No function of the C library takes a callback, so no function needs the special handling of an exception in a callback. A slice of the C library is always an array of fixed length: you get a `double[]` (or `float[]`) back. Four functions of the C library have no C# method of the same name:

- `rm_steam_error_kind`: the package reads the status of each call itself and gives you `ErrorKind`, never a number.
- `rm_steam_error_kind_name`: `ErrorKind` is an enum and has its own name.
- `rm_steam_steam_state`: It gives a record of several results; the single functions that it joins are in this language.
- `rm_steam_steam_state_f32`: It gives a record of several results; the single functions that it joins are in this language.

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: b23_pressure_batch, b23_temperature_batch, saturation_pressure_batch, saturation_temperature_batch, batch_kernel

### `Region1`

- **In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.
- **Call:** `State Region1(double p, double t)` and `StateF32 Region1(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 100 |
  | `t` | `double` or `float` | K | Temperature | 273.15 to 623.15 |

- **Result:** a `State` (or a `StateF32` for `float` input) with density, energy, enthalpy, entropy, heat capacities and speed of sound (properties `P`, `T`, `Rho`, `V`, `U`, `H`, `S`, `Cp`, `Cv`, `W`).
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OutOfRange` if an input is outside its limits: pass values in range. `NoValue` if a result field is not finite. The function does not check that the water is really liquid.
- **Method:** Evaluates the IF97 region 1 equation and its derivatives.

### `Region2`

- **In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.
- **Call:** `State Region2(double p, double t)` and `StateF32 Region2(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 100 |
  | `t` | `double` or `float` | K | Temperature | 273.15 to 1073.15 |

- **Result:** a `State` (or a `StateF32` for `float` input) with density, energy, enthalpy, entropy, heat capacities and speed of sound.
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OutOfRange` if an input is outside its limits: pass values in range. `NoValue` if a result field is not finite. The function does not check that the water is really steam.
- **Method:** Evaluates the IF97 region 2 equation and its derivatives.

### `Region3`

- **In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.
- **Call:** `State Region3(double rho, double t)` and `StateF32 Region3(float rho, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `double` or `float` | kg/m³ | Density | more than 0 |
  | `t` | `double` or `float` | K | Temperature | 623.15 to 863.15 |

- **Result:** a `State` (or a `StateF32` for `float` input). Its pressure `P` is the pressure that the equation gives.
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OutOfRange` if an input is outside its limits: pass values in range. `NoValue` if a result field is not finite. The function does not check the zone boundaries.
- **Method:** Evaluates the IF97 region 3 equation and its derivatives.

### `Region5`

- **In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.
- **Call:** `State Region5(double p, double t)` and `StateF32 Region5(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 50 |
  | `t` | `double` or `float` | K | Temperature | 1073.15 to 2273.15 |

- **Result:** a `State` (or a `StateF32` for `float` input) with density, energy, enthalpy, entropy, heat capacities and speed of sound.
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OutOfRange` if an input is outside its limits: pass values in range. `NoValue` if a result field is not finite.
- **Method:** Evaluates the IF97 region 5 equation and its derivatives.

### `StatePt`

- **In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.
- **Call:** `State StatePt(double p, double t)` and `StateF32 StatePt(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 100 (at most 50 when `t` is above 1073.15) |
  | `t` | `double` or `float` | K | Temperature | 273.15 to 2273.15 |

- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0. `OutOfRange` if an input is outside its limits, or if the point is in region 3 (`p` is named): region 3 needs the density, so use `Region3` for it.
- **Method:** Finds the zone with `RegionOf`, then calls the function of that zone.

### `SaturatedLiquid`

- **In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.
- **Call:** `State SaturatedLiquid(double t)` and `StateF32 SaturatedLiquid(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 273.15 to 623.15 |

- **Result:** a `State` (or a `StateF32` for `float` input) of the liquid on the saturation line.
- **Errors:** `InvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `t` is outside 273.15 to 623.15: pass a value in range. `NoValue` if a field is not finite.
- **Method:** Finds the saturation pressure, then evaluates the liquid equation at that point.

### `SaturatedVapor`

- **In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.
- **Call:** `State SaturatedVapor(double t)` and `StateF32 SaturatedVapor(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 273.15 to 623.15 |

- **Result:** a `State` (or a `StateF32` for `float` input) of the steam on the saturation line.
- **Errors:** `InvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `t` is outside 273.15 to 623.15: pass a value in range. `NoValue` if a field is not finite.
- **Method:** Finds the saturation pressure, then evaluates the steam equation at that point.

### `SaturationPressure`

- **In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.
- **Call:** `double SaturationPressure(double t)` and `float SaturationPressure(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 273.15 to 647.096 |

- **Result:** `double` (`float` for `float` input), the pressure in MPa.
- **Errors:** `InvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `t` is outside 273.15 to 647.096: pass a value in range. `NoValue` if the result is not finite.
- **Method:** Evaluates the IF97 saturation equation.

### `SaturationTemperature`

- **In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.
- **Call:** `double SaturationTemperature(double p)` and `float SaturationTemperature(float p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | 0.000611212 to 22.064 |

- **Result:** `double` (`float` for `float` input), the temperature in K.
- **Errors:** `InvalidInput` if `p` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `p` is outside its limits: pass a value in range. `NoValue` if the result is not finite.
- **Method:** Solves the IF97 saturation equation for the temperature.

### `B23Pressure`

- **In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.
- **Call:** `double B23Pressure(double t)` and `float B23Pressure(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` (`float32` or `float64`) | K | Temperature | 623.15 to 863.15 |

- **Result:** `double` (`float` for `float` input), in MPa. It is the pressure on the B23 line.
- **Errors:** `InvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `t` is outside 623.15 to 863.15: pass a value in range. `NoValue` if the result is not finite.
- **Method:** Evaluates the IF97 B23 equation.

### `B23Temperature`

- **In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.
- **Call:** `double B23Temperature(double p)` and `float B23Temperature(float p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | 16.5291643 to 100 |

- **Result:** `double` (`float` for `float` input), in K.
- **Errors:** `InvalidInput` if `p` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `p` is outside its limits: pass a value in range. `NoValue` if the result is not finite.
- **Method:** Evaluates the inverse of the IF97 B23 equation.

### `SurfaceTension`

- **In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.
- **Call:** `double SurfaceTension(double t)` and `float SurfaceTension(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 273.15 to 647.096 |

- **Result:** `double` (`float` for `float` input), the surface tension in N/m. It is zero at 647.096 K.
- **Errors:** `InvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `t` is outside its limits: pass a value in range.
- **Method:** Evaluates the IAPWS surface tension equation.

### `Viscosity`

- **In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.
- **Call:** `double Viscosity(double rho, double t)` and `float Viscosity(float rho, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `double` or `float` | kg/m³ | Density | 0 or more |
  | `t` | `double` or `float` | K | Temperature | 273.15 to 1173.15 |

- **Result:** `double` (`float` for `float` input), the viscosity in Pa s (the industrial form of the IAPWS release).
- **Errors:** `InvalidInput` if `rho` is NaN, infinite or negative, or `t` is NaN, infinite or not more than 0. `OutOfRange` if `t` is outside its limits. `NoValue` if the result is not finite.
- **Method:** Evaluates the IAPWS 2008 viscosity equation.

### `ThermalConductivityBackground`

- **In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.
- **Call:** `double ThermalConductivityBackground(double rho, double t)` and `float ThermalConductivityBackground(float rho, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `double` or `float` | kg/m³ | Density | 0 or more |
  | `t` | `double` or `float` | K | Temperature | 273.15 to 1173.15 |

- **Result:** `double` (`float` for `float` input), the thermal conductivity in W/(m K).
- **Errors:** `InvalidInput` if `rho` is NaN, infinite or negative, or `t` is NaN, infinite or not more than 0. `OutOfRange` if `t` is outside its limits. `NoValue` if the result is not finite.
- **Method:** Evaluates the IAPWS conductivity equation without the critical enhancement.

### `ThermalConductivity`

- **In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.
- **Call:** `double ThermalConductivity(double p, double t)` and `float ThermalConductivity(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | see the Rust page |
  | `t` | `double` or `float` | K | Temperature | see the Rust page |

- **Result:** `double` (`float` for `float` input`, the thermal conductivity in W/(m K), with the critical enhancement.
- **Errors:** `InvalidInput` for NaN, infinite or negative input. `OutOfRange` outside the limits. `NoValue` if the result is not finite. A `SteamException` carries the kind.
- **Method:** IAPWS R15-11, industrial form.

### `ThermalConductivityRhoT`

- **In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).
- **Call:** `double ThermalConductivityRhoT(double rho, double t)` and `float ThermalConductivityRhoT(float rho, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `double` or `float` | kg/m³ | Density | see the Rust page |
  | `t` | `double` or `float` | K | Temperature | see the Rust page |

- **Result:** `double` (`float` for `float` input`, the thermal conductivity in W/(m K), with the critical enhancement.
- **Errors:** `InvalidInput` for NaN, infinite or negative input. `OutOfRange` outside the limits. `NoValue` if the result is not finite. A `SteamException` carries the kind.
- **Method:** IAPWS R15-11, industrial form.

### `Region2Metastable`

- **In plain words:** Tells you the state of single-phase metastable vapor below saturation.
- **Call:** `State Region2Metastable(double p, double t)` and `StateF32 Region2Metastable(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | see the Rust page |
  | `t` | `double` or `float` | K | Temperature | see the Rust page |

- **Result:** `State` (`StateF32` for `float` input`, the state, with the units of `region2`.
- **Errors:** `InvalidInput` for NaN, infinite or negative input. `OutOfRange` outside the limits. `NoValue` if the result is not finite. A `SteamException` carries the kind.
- **Method:** IAPWS R7-97, section 6.2.

### `DielectricConstant`

- **In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.
- **Call:** `double DielectricConstant(double t, double rho)` and `float DielectricConstant(float t, float rho)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | see the Rust page |
  | `rho` | `double` or `float` | kg/m³ | Density | see the Rust page |

- **Result:** `double` (`float` for `float` input`, the static dielectric constant (no unit).
- **Errors:** `InvalidInput` for NaN, infinite or negative input. `OutOfRange` outside the limits. `NoValue` if the result is not finite. A `SteamException` carries the kind.
- **Method:** IAPWS R8-97.

### `RefractiveIndex`

- **In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.
- **Call:** `double RefractiveIndex(double t, double rho, double wavelength)` and `float RefractiveIndex(float t, float rho, float wavelength)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | see the Rust page |
  | `rho` | `double` or `float` | kg/m³ | Density | see the Rust page |
  | `wavelength` | `double` or `float` | µm | Wavelength | 0.2 to 1.1 |

- **Result:** `double` (`float` for `float` input`, the refractive index (no unit).
- **Errors:** `InvalidInput` for NaN, infinite or negative input. `OutOfRange` outside the limits. `NoValue` if the result is not finite. A `SteamException` carries the kind.
- **Method:** IAPWS R9-97.

### `RegionOf`

- **In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.
- **Call:** `Region RegionOf(double p, double t)` and `Region RegionOf(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 100 (at most 50 when `t` is above 1073.15) |
  | `t` | `double` or `float` | K | Temperature | 273.15 to 2273.15 |

- **Result:** a `Region`: `LIQUID`, `STEAM`, `DENSE_FLUID` or `HIGH_TEMPERATURE_STEAM`.
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0. `OutOfRange` if an input is outside its limits.
- **Method:** Compares the point with the saturation line, the B23 boundary and the temperature limits.

### `SaturationPressureSlope`

- **In plain words:** Tells you how fast the boiling pressure rises with temperature, when you know the temperature.
- **Call:** `double SaturationPressureSlope(double t)` and `float SaturationPressureSlope(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 273.15 to 647.096 |

- **Result:** `double` (`float` for `float` input), the slope dp/dt in MPa/K.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `t` is outside its limits. `NoValue` if the result is not finite.
- **Method:** Takes the derivative of the IF97 saturation equation.

### `SaturationTemperatureSlope`

- **In plain words:** Tells you how fast the boiling temperature rises with pressure, when you know the pressure.
- **Call:** `double SaturationTemperatureSlope(double p)` and `float SaturationTemperatureSlope(float p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | 0.000611212 to 22.064 |

- **Result:** `double` (`float` for `float` input), the slope dt/dp in K/MPa.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `p` is outside its limits. `NoValue` if the result is not finite.
- **Method:** Inverts the slope of the saturation line at the saturation temperature.

### `VaporizationEnthalpy`

- **In plain words:** Tells you how much heat turns one kilogram of boiling water into steam, when you know the temperature.
- **Call:** `double VaporizationEnthalpy(double t)` and `float VaporizationEnthalpy(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 273.15 to 647.096 |

- **Result:** `double` (`float` for `float` input), the enthalpy difference between steam and liquid, in kJ/kg.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `t` is outside its limits. `NoValue` if the result is not finite.
- **Method:** Uses the Clapeyron relation: temperature times the slope of the saturation line times the volume change.

### `Region3Pt`

- **In plain words:** Tells you the full state of dense water near the critical point, when you know its pressure and temperature. The function finds the density for you.
- **Call:** `State Region3Pt(double p, double t)` and `StateF32 Region3Pt(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 100, and not below the B23 line at `t` |
  | `t` | `double` or `float` | K | Temperature | 647.096 to 863.15 |

- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `p` or `t` is outside its limits, or if `p` is on the steam side of the B23 line: pass a point in region 3. `NoValue` if the density search fails or a field is not finite.
- **Method:** Searches the density with bisection (halving an interval), then evaluates the region 3 equation.

### `SaturatedLiquidRegion3`

- **In plain words:** Tells you the state of liquid water at its boiling point near the critical point, when you know the temperature.
- **Call:** `State SaturatedLiquidRegion3(double t)` and `StateF32 SaturatedLiquidRegion3(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 623.15 to 647.0 |

- **Result:** a `State` (or a `StateF32` for `float` input) of the liquid on the saturation line.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `t` is outside 623.15 to 647.0: pass a value in range. `NoValue` if the search fails or a field is not finite.
- **Method:** Searches the density at which the saturation pressure and the region 3 pressure agree.

### `SaturatedVaporRegion3`

- **In plain words:** Tells you the state of steam at its boiling point near the critical point, when you know the temperature.
- **Call:** `State SaturatedVaporRegion3(double t)` and `StateF32 SaturatedVaporRegion3(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 623.15 to 647.0 |

- **Result:** a `State` (or a `StateF32` for `float` input) of the steam on the saturation line.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `t` is outside 623.15 to 647.0: pass a value in range. `NoValue` if the search fails or a field is not finite.
- **Method:** Searches the density at which the saturation pressure and the region 3 pressure agree, on the steam side.

### `Region5ThermalCoefficients`

- **In plain words:** Tells you how very hot steam reacts to heat and pressure changes, when you know its pressure and temperature. It gives the expansion, the compressibility and the Joule-Thomson coefficient.
- **Call:** `double[] Region5ThermalCoefficients(double p, double t)` and `float[] Region5ThermalCoefficients(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 50 |
  | `t` | `double` or `float` | K | Temperature | 1073.15 to 2273.15 |

- **Result:** a `double[3]` (a `float[3]` for `float` input) with `[alpha, kappa, mu]`: thermal expansion (1/K), isothermal compressibility (1/MPa) and Joule-Thomson coefficient (K/MPa).
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if an input is outside its limits. `NoValue` if a value is not finite.
- **Method:** Takes the derivatives of the IF97 region 5 equation.

### `Region5Ph`

- **In plain words:** Tells you the state of very hot steam, when you know its pressure and enthalpy. The function finds the temperature for you.
- **Call:** `State Region5Ph(double p, double h)` and `StateF32 Region5Ph(float p, float h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 50 |
  | `h` | `double` or `float` | kJ/kg | Enthalpy | finite, and the temperature found must be 1073.15 to 2273.15 K |

- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `InvalidInput` if `p` is not finite and above 0, or `h` is not finite. `OutOfRange` if `p` is above 50 or the enthalpy gives a temperature outside region 5: pass an enthalpy that fits. `NoValue` if a field is not finite.
- **Method:** Solves the region 5 enthalpy equation for the temperature by bisection.

### `Region5Ps`

- **In plain words:** Tells you the state of very hot steam, when you know its pressure and entropy. The function finds the temperature for you.
- **Call:** `State Region5Ps(double p, double s)` and `StateF32 Region5Ps(float p, float s)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 50 |
  | `s` | `double` or `float` | kJ/(kg K) | Entropy | finite, and the temperature found must be 1073.15 to 2273.15 K |

- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `InvalidInput` if `p` is not finite and above 0, or `s` is not finite. `OutOfRange` if `p` is above 50 or the entropy gives a temperature outside region 5: pass an entropy that fits. `NoValue` if a field is not finite.
- **Method:** Solves the region 5 entropy equation for the temperature by bisection.

### `StatePh`

- **In plain words:** Tells you the state of single-phase water, when you know its pressure and enthalpy. The function finds the temperature for you.
- **Call:** `State StatePh(double p, double h)` and `StateF32 StatePh(float p, float h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 100 |
  | `h` | `double` or `float` | kJ/kg | Enthalpy | finite; the point must be single-phase, outside region 3, with a temperature from 273.15 to 1073.15 K |

- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `InvalidInput` if `p` is not finite and above 0, or `h` is not finite. `OutOfRange` if `p` is above 100, or the enthalpy is in the two-phase zone, in region 3 or outside the temperature limits: pass a single-phase enthalpy. `NoValue` if a field is not finite.
- **Method:** Inverts the enthalpy equation of the zone by bisection.

### `StatePs`

- **In plain words:** Tells you the state of single-phase water, when you know its pressure and entropy. The function finds the temperature for you.
- **Call:** `State StatePs(double p, double s)` and `StateF32 StatePs(float p, float s)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 100 |
  | `s` | `double` or `float` | kJ/(kg K) | Entropy | finite; the point must be single-phase, outside region 3, with a temperature from 273.15 to 1073.15 K |

- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `InvalidInput` if `p` is not finite and above 0, or `s` is not finite. `OutOfRange` if `p` is above 100, or the entropy is in the two-phase zone, in region 3 or outside the temperature limits: pass a single-phase entropy. `NoValue` if a field is not finite.
- **Method:** Inverts the entropy equation of the zone by bisection.

### `ThermalCoefficientsPt`

- **In plain words:** Tells you how liquid water or steam reacts to heat and pressure changes, when you know its pressure and temperature. It gives the expansion, the compressibility and the Joule-Thomson coefficient.
- **Call:** `double[] ThermalCoefficientsPt(double p, double t)` and `float[] ThermalCoefficientsPt(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | as for `RegionOf` |
  | `t` | `double` or `float` | K | Temperature | as for `RegionOf`; the point must be in region 1, 2 or 5 |

- **Result:** a `double[3]` (a `float[3]` for `float` input) with `[alpha, kappa, mu]`: thermal expansion (1/K), isothermal compressibility (1/MPa) and Joule-Thomson coefficient (K/MPa).
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if an input is outside its limits, or if the point is in region 3 (`p` is named): the function does not work there. `NoValue` if a value is not finite.
- **Method:** Takes the derivatives of the Gibbs equation of the zone.

### `QualityPh`

- **In plain words:** Tells you how much of wet steam is vapor, when you know its pressure and enthalpy. The answer is a mass fraction from 0 to 1.
- **Call:** `double QualityPh(double p, double h)` and `float QualityPh(float p, float h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
  | `h` | `double` or `float` | kJ/kg | Enthalpy | finite; between the saturated liquid and the saturated vapor at `p` |

- **Result:** `double` (`float` for `float` input), the vapor mass fraction, with no unit.
- **Errors:** `InvalidInput` if `p` is not finite and above 0, or `h` is not finite. `OutOfRange` if `p` is outside its limits, or `h` is not between the liquid and the vapor value: the water is not wet steam.
- **Method:** Computes (h − h_liquid) / (h_vapor − h_liquid) from the saturated states at `p`.

### `QualityPs`

- **In plain words:** Tells you how much of wet steam is vapor, when you know its pressure and entropy. The answer is a mass fraction from 0 to 1.
- **Call:** `double QualityPs(double p, double s)` and `float QualityPs(float p, float s)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
  | `s` | `double` or `float` | kJ/(kg K) | Entropy | finite; between the saturated liquid and the saturated vapor at `p` |

- **Result:** `double` (`float` for `float` input), the vapor mass fraction, with no unit.
- **Errors:** `InvalidInput` if `p` is not finite and above 0, or `s` is not finite. `OutOfRange` if `p` is outside its limits, or `s` is not between the liquid and the vapor value: the water is not wet steam.
- **Method:** Computes (s − s_liquid) / (s_vapor − s_liquid) from the saturated states at `p`.

### `WetPropertiesPx`

- **In plain words:** Tells you the volume, energy, enthalpy and entropy of wet steam, when you know its pressure and vapor fraction.
- **Call:** `double[] WetPropertiesPx(double p, double x)` and `float[] WetPropertiesPx(float p, float x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
  | `x` | `double` or `float` | none | Vapor mass fraction | 0 to 1 |

- **Result:** a `double[4]` (a `float[4]` for `float` input) with `[v, u, h, s]`: volume (m³/kg), energy (kJ/kg), enthalpy (kJ/kg) and entropy (kJ/(kg K)).
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0 in `p`, or a non-finite `x`. `OutOfRange` if `p` is outside its limits or `x` is outside 0 to 1.
- **Method:** Mixes the saturated liquid and vapor values: liquid + x × (vapor − liquid).

### `ThermalConductivity`

- **In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.
- **Call:** `Steam.ThermalConductivity(20.0, 620.0)`. Float arguments select the float overload.
- **Inputs:** `p` in MPa, greater than 0 and at most 100 through 1073.15 K, or at most 50 above it; `t` in K, from 273.15 to 1173.15.
- **Result:** A `double` (`float` for float inputs) in W/(m K).
- **Errors:** Throws `SteamException` with kind `InvalidInput` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OutOfRange` means a stated limit was exceeded; `NoValue` means the result is not finite. Checks follow argument order.
- **Method:** Evaluates the IAPWS R15-11 industrial equation, including the critical enhancement. Region 5 uses the background value.

### `ThermalConductivityRhoT`

- **In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).
- **Call:** `Steam.ThermalConductivityRhoT(222.0, 647.35)`. Float arguments select the float overload.
- **Inputs:** `rho` in kg/m³, greater than 0; `t` in K, from 623.15 to 863.15. The state must yield finite region 3 properties.
- **Result:** A `double` (`float` for float inputs) in W/(m K).
- **Errors:** Throws `SteamException` with kind `InvalidInput` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OutOfRange` means a stated limit was exceeded; `NoValue` means the result is not finite. Checks follow argument order.
- **Method:** Evaluates the IAPWS R15-11 industrial equation with a region 3 state from density and temperature.

### `Region2Metastable`

- **In plain words:** Tells you the state of single-phase metastable vapor below saturation.
- **Call:** `Steam.Region2Metastable(1.0, 450.0)` returns a `State`. Float arguments select the float overload.
- **Inputs:** `p` in MPa, from 0.000611657 to 10; `t` in K, from the 5% equilibrium moisture line to saturation at that pressure. Bounds are inclusive.
- **Result:** An `State` (`StateF32` for float inputs), with the same fields and units as `region2`. The example prints enthalpy in kJ/kg.
- **Errors:** Throws `SteamException` with kind `InvalidInput` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OutOfRange` means a stated limit was exceeded; `NoValue` means the result is not finite. Checks follow argument order.
- **Method:** Evaluates the IF97 supplementary metastable vapor equation. Use `state_pt` for equilibrium states.

### `DielectricConstant`

- **In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.
- **Call:** `Steam.DielectricConstant(300.0, 997.0)`. Float arguments select the float overload.
- **Inputs:** `t` in K, from 238 to 873; `rho` in kg/m³, from 0 to 1300.
- **Result:** A `double` (`float` for float inputs): relative permittivity, without units.
- **Errors:** Throws `SteamException` with kind `InvalidInput` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OutOfRange` means a stated limit was exceeded; `NoValue` means the result is not finite. Checks follow argument order.
- **Method:** Evaluates the IAPWS R8-97 dielectric equation. Pass mass density directly; IF97 density can differ slightly from the IAPWS-95 density used by the release.

### `RefractiveIndex`

- **In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.
- **Call:** `Steam.RefractiveIndex(273.15, 999.84, 0.589)`. Float arguments select the float overload.
- **Inputs:** `t` in K, from 261.15 to 773.15; `rho` in kg/m³, from 0 to 1060; vacuum `wavelength` in micrometres, from 0.2 to 1.1.
- **Result:** A `double` (`float` for float inputs): refractive index relative to vacuum, without units.
- **Errors:** Throws `SteamException` with kind `InvalidInput` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OutOfRange` means a stated limit was exceeded; `NoValue` means the result is not finite. Checks follow argument order.
- **Method:** Evaluates the IAPWS R9-97 Lorentz-Lorenz equation. Pass mass density directly; IF97 density can differ slightly from the IAPWS-95 density used by the release.

## Numbers with an uncertainty

Plain calls do not change: same signature, same result type and same result bits. You need nothing from this section to use the library.

When a measured input has an uncertainty, use the method with the same name and give each input as a `Measured(value, stdDev)`, in the order of the plain method. `Measured.Exact(x)` is an exact input. The result holds the value (the same bits as the plain call), the standard deviation `StdDev` and the `Gradient`. A state gives one such result for each field.

```csharp
using RiceMath.Steam;

State plain = Steam.Region1(3.0, 300.0);
StateMeasured s = Steam.Region1(new Measured(3.0, 0.05), new Measured(300.0, 2.0));
Console.WriteLine($"h = {s.H.Value:F6} +/- {s.H.StdDev:F6} kJ/kg");
Console.WriteLine(Steam.SaturationPressure(new Measured(273.4, 0.2)));
```

```text
h = 115.331273 +/- 8.346151 kJ/kg
0.0006224069939472532 +/- 9.02764984888284E-06 [near_limit: input 't' is within 2 standard deviations of a limit]
```

The second line shows a warning. `near_limit` means the nominal value plus or minus 2 standard deviations leaves the range of the input. The result is complete; the warning is in `Warnings` and in `ToString`. A nominal value outside the range is an error, as in the plain call. At a jump, an output is unavailable: `IsAvailable` is false, and reading `Value` or `StdDev` throws a `SteamException` of kind `Unavailable` with the reason. A negative, infinite or NaN standard deviation throws `SteamException` of kind `InvalidStdDev`.

For the idea behind these numbers, see [numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md).

The lower level method with the ending `Propagate` (for example `Steam.Region1Propagate`) takes spans of values and standard deviations and a row-major correlation matrix (empty means independent inputs).

## Errors

Each error is a `SteamException`. Its property `Kind` is an `ErrorKind`: `InvalidInput`, `OutOfRange`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, and for uncertain calls `InvalidStdDev`, `UncertainUnsupported` and `Unavailable`. It also has `ArgumentPosition` (zero-based, or -1), `Field` (the name of the argument), `Reason` (words), `Set` (which of the next values are valid), `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. The status number of the C library is never given to you. The program goes on after the exception: catch it and fix the input.

## Threads and memory

The C library keeps no state, so you can call it from many threads at once. Each call uses its own result. You free nothing.

## Accuracy

Results agree with the test values of this project within the bound of each value (a few units of the last place for `double`).

## Bulk call for a whole column

The same method has optional named parameters that ask for the statistics of the results: `Steam.Bulk(name, columns, summary: true, limits: ..., histogram: (low, high, bins), groups: ..., values: false, column: 0, firstRow: 0)`. The library calculates them inside the one call; nothing is calculated in C#. `BulkResult.Statistics` is a `Statistics` with the named fields `Summary` (`Count`, `Failed`, `Mean`, `Variance`, `StdDev`, `Min`, `Max`), `Limits`, `Histogram` and `Groups`, and the method `Merge(other)` that joins the statistics of two parts of equal shape. A call with none of these parameters works as before and `Statistics` is null.

`Steam.Bulk(name, columns)` runs one of the 45 functions of the bulk table on a whole column with one call into the C library. Each input is a `double[]` of the rows, or of one value that is used for every row. It returns `BulkResult` with `Outputs` (one `double[]` for each result) and `Status` (one code for each row: 0 good, 1 invalid_input, 2 out_of_range, 3 no_value). A bad row has NaN results. An unknown name, a wrong number of columns or a length that is not the rows and not 1 throws `ArgumentException`. See [docs/guide/bulk-data.md](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/bulk-data.md).

## Release notes

- 0.1.2: first C# release, with the same functions as the C library.

The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-steam/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-steam/issues). The source of this page is in [the csharp folder](https://github.com/ricemath/ricemath-steam/tree/main/csharp).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

`Steam.FunctionCount()` returns the number of functions in the C bulk registry. `Statistics.Merge` merges summaries when both statistics requests enable only summary.
