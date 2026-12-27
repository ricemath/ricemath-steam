# steam, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that point. Engineers use it for boilers, turbines, pipes and heating plants. Scientists use it for models and checks. For example, you ask what water is like at 3 MPa and 300 K, and you learn its density and enthalpy.

This package is the Java version, in the package `com.ricemath.steam`. It uses the C library of this project through the Foreign Function and Memory API of Java. It needs no JNI and no other package.

## Install

You need Java 22 or later. The package is not on Maven Central yet. Until then, build it from the source. You need the Rust tools.

```sh
git clone https://github.com/ricemath/ricemath-steam.git
cd ricemath-steam
cargo build --release -p ricemath-steam-capi
mkdir -p java/out
javac --release 22 -d java/out java/src/main/java/com/ricemath/steam/*.java
jar --create --file java/ricemath-steam.jar -C java/out .
```

Run your program with the jar, the C library and native access on:

```sh
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.steam.lib=target/release/libricemath_steam_capi.so \
  -cp java/ricemath-steam.jar:. YourProgram
```

The system property `ricemath.steam.lib` names the C library.

When the package is on Maven Central, this command installs it:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-steam</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-steam:0.1.2'
```

The jar will hold the C library for each platform, so you install no C library. Platforms in the jar (folder `native/<os>-<arch>/`): linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64 and windows-x86_64. On another platform the loader stops with an error that names the platform and the property `ricemath.steam.lib`.

The package looks for the C library in this order:

1. The file named by the system property `ricemath.steam.lib`.
2. The file named by the environment variable `RICEMATH_STEAM_LIB`.
3. A library packed in the jar.
4. The system library path.

The file is `libricemath_steam_capi.so` on Linux, `libricemath_steam_capi.dylib` on macOS and `ricemath_steam_capi.dll` on Windows. When none works, the error message names the property and this file name.

## Quick start

This program gets a result and shows an error:

```java
import com.ricemath.steam.State;
import com.ricemath.steam.Steam;
import com.ricemath.steam.SteamException;

public final class ReadmeExample {
    public static void main(String[] args) {
        State s = Steam.region1(3.0, 300.0);
        System.out.printf(java.util.Locale.ROOT, "rho = %.6f kg/m3, h = %.6f kJ/kg%n", s.rho(), s.h());
        try {
            Steam.region1(-1.0, 300.0);
        } catch (SteamException e) {
            System.out.println(e.kind() + " " + e.field() + ": " + e.reason());
        }
    }
}
```

```text
rho = 997.852940 kg/m3, h = 115.331273 kJ/kg
INVALID_INPUT p: must be finite and greater than 0
```

## Functions

Every function is a static method of the class `Steam`. Each function has a `double` form and a `float` form. The C library calculates in `double` and rounds each `float` result once. Write your numbers with a decimal point (`3.0`): an `int` argument selects the `float` form, which is less exact.

A *state* is a `State` record (or a `StateF32` record for `float`). It has the fields `p` pressure (MPa), `t` temperature (K), `rho` density (kg/m³), `v` volume (m³/kg), `u` energy (kJ/kg), `h` enthalpy (kJ/kg), `s` entropy (kJ/(kg K)), `cp` and `cv` heat capacities (kJ/(kg K)) and `w` speed of sound (m/s).

Units for all functions: pressure `p` in MPa, temperature `t` in K, density `rho` in kg/m³, enthalpy `h` in kJ/kg, entropy `s` in kJ/(kg K), vapor mass fraction `x` with no unit. `version()` gives the version of the C library.

No function takes a callback or a slice, so none of them needs the special handling for those. Four functions of the C library have no Java method of the same name:

- `rm_steam_error_kind`: the package reads the status of each call itself and gives you `ErrorKind`, never a number.
- `rm_steam_error_kind_name`: `ErrorKind` is an enum and has its own name.
- `rm_steam_steam_state`: It gives a record of several results; the single functions that it joins are in this language.
- `rm_steam_steam_state_f32`: It gives a record of several results; the single functions that it joins are in this language.

### `region1`

- **In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.
- **Call:** `State region1(double p, double t)` and `StateF32 region1(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 100 |
  | `t` | `double` or `float` | K | Temperature | 273.15 to 623.15 |

- **Result:** a `State` (or a `StateF32` for `float` input) with density, energy, enthalpy, entropy, heat capacities and speed of sound (fields `P`, `T`, `Rho`, `V`, `U`, `H`, `S`, `Cp`, `Cv`, `W`; see [Number types](#number-types)).
- **Errors:** `INVALID_INPUT` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OUT_OF_RANGE` if an input is outside its limits: pass values in range. `NO_VALUE` if a result field is not finite. The function does not check that the water is really liquid.
- **Method:** Evaluates the IF97 region 1 equation and its derivatives.

### `region2`

- **In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.
- **Call:** `State region2(double p, double t)` and `StateF32 region2(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 100 |
  | `t` | `double` or `float` | K | Temperature | 273.15 to 1073.15 |

- **Result:** a `State` (or a `StateF32` for `float` input) with density, energy, enthalpy, entropy, heat capacities and speed of sound.
- **Errors:** `INVALID_INPUT` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OUT_OF_RANGE` if an input is outside its limits: pass values in range. `NO_VALUE` if a result field is not finite. The function does not check that the water is really steam.
- **Method:** Evaluates the IF97 region 2 equation and its derivatives.

### `region3`

- **In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.
- **Call:** `State region3(double rho, double t)` and `StateF32 region3(float rho, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `double` or `float` | kg/m³ | Density | more than 0 |
  | `t` | `double` or `float` | K | Temperature | 623.15 to 863.15 |

- **Result:** a `State` (or a `StateF32` for `float` input). Its pressure `P` is the pressure that the equation gives.
- **Errors:** `INVALID_INPUT` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OUT_OF_RANGE` if an input is outside its limits: pass values in range. `NO_VALUE` if a result field is not finite. The function does not check the zone boundaries.
- **Method:** Evaluates the IF97 region 3 equation and its derivatives.

### `region5`

- **In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.
- **Call:** `State region5(double p, double t)` and `StateF32 region5(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 50 |
  | `t` | `double` or `float` | K | Temperature | 1073.15 to 2273.15 |

- **Result:** a `State` (or a `StateF32` for `float` input) with density, energy, enthalpy, entropy, heat capacities and speed of sound.
- **Errors:** `INVALID_INPUT` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OUT_OF_RANGE` if an input is outside its limits: pass values in range. `NO_VALUE` if a result field is not finite.
- **Method:** Evaluates the IF97 region 5 equation and its derivatives.

### `statePt`

- **In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.
- **Call:** `State statePt(double p, double t)` and `StateF32 statePt(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 100 (at most 50 when `t` is above 1073.15) |
  | `t` | `double` or `float` | K | Temperature | 273.15 to 2273.15 |

- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is NaN, infinite or not more than 0. `OUT_OF_RANGE` if an input is outside its limits, or if the point is in region 3 (`p` is named): region 3 needs the density, so use `Region3` for it.
- **Method:** Finds the zone with `RegionOf`, then calls the function of that zone.

### `saturatedLiquid`

- **In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.
- **Call:** `State saturatedLiquid(double t)` and `StateF32 saturatedLiquid(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 273.15 to 623.15 |

- **Result:** a `State` (or a `StateF32` for `float` input) of the liquid on the saturation line.
- **Errors:** `INVALID_INPUT` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OUT_OF_RANGE` if `t` is outside 273.15 to 623.15: pass a value in range. `NO_VALUE` if a field is not finite.
- **Method:** Finds the saturation pressure, then evaluates the liquid equation at that point.

### `saturatedVapor`

- **In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.
- **Call:** `State saturatedVapor(double t)` and `StateF32 saturatedVapor(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 273.15 to 623.15 |

- **Result:** a `State` (or a `StateF32` for `float` input) of the steam on the saturation line.
- **Errors:** `INVALID_INPUT` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OUT_OF_RANGE` if `t` is outside 273.15 to 623.15: pass a value in range. `NO_VALUE` if a field is not finite.
- **Method:** Finds the saturation pressure, then evaluates the steam equation at that point.

### `saturationPressure`

- **In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.
- **Call:** `double saturationPressure(double t)` and `float saturationPressure(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 273.15 to 647.096 |

- **Result:** `double` (`float` for `float` input), the pressure in MPa.
- **Errors:** `INVALID_INPUT` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OUT_OF_RANGE` if `t` is outside 273.15 to 647.096: pass a value in range. `NO_VALUE` if the result is not finite.
- **Method:** Evaluates the IF97 saturation equation.

### `saturationTemperature`

- **In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.
- **Call:** `double saturationTemperature(double p)` and `float saturationTemperature(float p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | 0.000611212 to 22.064 |

- **Result:** `double` (`float` for `float` input), the temperature in K.
- **Errors:** `INVALID_INPUT` if `p` is NaN, infinite or not more than 0: pass a finite number above 0. `OUT_OF_RANGE` if `p` is outside its limits: pass a value in range. `NO_VALUE` if the result is not finite.
- **Method:** Solves the IF97 saturation equation for the temperature.

### `b23Pressure`

- **In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.
- **Call:** `double b23Pressure(double t)` and `float b23Pressure(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` (`float32` or `float64`) | K | Temperature | 623.15 to 863.15 |

- **Result:** `double` (`float` for `float` input), in MPa. It is the pressure on the B23 line.
- **Errors:** `INVALID_INPUT` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OUT_OF_RANGE` if `t` is outside 623.15 to 863.15: pass a value in range. `NO_VALUE` if the result is not finite.
- **Method:** Evaluates the IF97 B23 equation.

### `b23Temperature`

- **In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.
- **Call:** `double b23Temperature(double p)` and `float b23Temperature(float p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | 16.5291643 to 100 |

- **Result:** `double` (`float` for `float` input), in K.
- **Errors:** `INVALID_INPUT` if `p` is NaN, infinite or not more than 0: pass a finite number above 0. `OUT_OF_RANGE` if `p` is outside its limits: pass a value in range. `NO_VALUE` if the result is not finite.
- **Method:** Evaluates the inverse of the IF97 B23 equation.

### `surfaceTension`

- **In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.
- **Call:** `double surfaceTension(double t)` and `float surfaceTension(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 273.15 to 647.096 |

- **Result:** `double` (`float` for `float` input), the surface tension in N/m. It is zero at 647.096 K.
- **Errors:** `INVALID_INPUT` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `OUT_OF_RANGE` if `t` is outside its limits: pass a value in range.
- **Method:** Evaluates the IAPWS surface tension equation.

### `viscosity`

- **In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.
- **Call:** `double viscosity(double rho, double t)` and `float viscosity(float rho, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `double` or `float` | kg/m³ | Density | 0 or more |
  | `t` | `double` or `float` | K | Temperature | 273.15 to 1173.15 |

- **Result:** `double` (`float` for `float` input), the viscosity in Pa s (the industrial form of the IAPWS release).
- **Errors:** `INVALID_INPUT` if `rho` is NaN, infinite or negative, or `t` is NaN, infinite or not more than 0. `OUT_OF_RANGE` if `t` is outside its limits. `NO_VALUE` if the result is not finite.
- **Method:** Evaluates the IAPWS 2008 viscosity equation.

### `thermalConductivityBackground`

- **In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.
- **Call:** `double thermalConductivityBackground(double rho, double t)` and `float thermalConductivityBackground(float rho, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `double` or `float` | kg/m³ | Density | 0 or more |
  | `t` | `double` or `float` | K | Temperature | 273.15 to 1173.15 |

- **Result:** `double` (`float` for `float` input), the thermal conductivity in W/(m K).
- **Errors:** `INVALID_INPUT` if `rho` is NaN, infinite or negative, or `t` is NaN, infinite or not more than 0. `OUT_OF_RANGE` if `t` is outside its limits. `NO_VALUE` if the result is not finite.
- **Method:** Evaluates the IAPWS conductivity equation without the critical enhancement.

### `thermalConductivity`

- **In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.
- **Call:** `double thermalConductivity(double p, double t)` and `float thermalConductivity(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | see the Rust page |
  | `t` | `double` or `float` | K | Temperature | see the Rust page |

- **Result:** `double` (`float` for `float` input`, the thermal conductivity in W/(m K), with the critical enhancement.
- **Errors:** `INVALID_INPUT` for NaN, infinite or negative input. `OUT_OF_RANGE` outside the limits. `NO_VALUE` if the result is not finite. A `SteamException` carries the kind.
- **Method:** IAPWS R15-11, industrial form.

### `thermalConductivityRhoT`

- **In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).
- **Call:** `double thermalConductivityRhoT(double rho, double t)` and `float thermalConductivityRhoT(float rho, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `double` or `float` | kg/m³ | Density | see the Rust page |
  | `t` | `double` or `float` | K | Temperature | see the Rust page |

- **Result:** `double` (`float` for `float` input`, the thermal conductivity in W/(m K), with the critical enhancement.
- **Errors:** `INVALID_INPUT` for NaN, infinite or negative input. `OUT_OF_RANGE` outside the limits. `NO_VALUE` if the result is not finite. A `SteamException` carries the kind.
- **Method:** IAPWS R15-11, industrial form.

### `region2Metastable`

- **In plain words:** Tells you the state of single-phase metastable vapor below saturation.
- **Call:** `State region2Metastable(double p, double t)` and `StateF32 region2Metastable(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | see the Rust page |
  | `t` | `double` or `float` | K | Temperature | see the Rust page |

- **Result:** `State` (`StateF32` for `float` input`, the state, with the units of `region2`.
- **Errors:** `INVALID_INPUT` for NaN, infinite or negative input. `OUT_OF_RANGE` outside the limits. `NO_VALUE` if the result is not finite. A `SteamException` carries the kind.
- **Method:** IAPWS R7-97, section 6.2.

### `dielectricConstant`

- **In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.
- **Call:** `double dielectricConstant(double t, double rho)` and `float dielectricConstant(float t, float rho)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | see the Rust page |
  | `rho` | `double` or `float` | kg/m³ | Density | see the Rust page |

- **Result:** `double` (`float` for `float` input`, the static dielectric constant (no unit).
- **Errors:** `INVALID_INPUT` for NaN, infinite or negative input. `OUT_OF_RANGE` outside the limits. `NO_VALUE` if the result is not finite. A `SteamException` carries the kind.
- **Method:** IAPWS R8-97.

### `refractiveIndex`

- **In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.
- **Call:** `double refractiveIndex(double t, double rho, double wavelength)` and `float refractiveIndex(float t, float rho, float wavelength)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | see the Rust page |
  | `rho` | `double` or `float` | kg/m³ | Density | see the Rust page |
  | `wavelength` | `double` or `float` | µm | Wavelength | 0.2 to 1.1 |

- **Result:** `double` (`float` for `float` input`, the refractive index (no unit).
- **Errors:** `INVALID_INPUT` for NaN, infinite or negative input. `OUT_OF_RANGE` outside the limits. `NO_VALUE` if the result is not finite. A `SteamException` carries the kind.
- **Method:** IAPWS R9-97.

### `regionOf`

- **In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.
- **Call:** `Region regionOf(double p, double t)` and `Region regionOf(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 100 (at most 50 when `t` is above 1073.15) |
  | `t` | `double` or `float` | K | Temperature | 273.15 to 2273.15 |

- **Result:** a `Region`: `LIQUID`, `STEAM`, `DENSE_FLUID` or `HIGH_TEMPERATURE_STEAM`.
- **Errors:** `INVALID_INPUT` if an input is NaN, infinite or not more than 0. `OUT_OF_RANGE` if an input is outside its limits.
- **Method:** Compares the point with the saturation line, the B23 boundary and the temperature limits.

### `saturationPressureSlope`

- **In plain words:** Tells you how fast the boiling pressure rises with temperature, when you know the temperature.
- **Call:** `double saturationPressureSlope(double t)` and `float saturationPressureSlope(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 273.15 to 647.096 |

- **Result:** `double` (`float` for `float` input), the slope dp/dt in MPa/K.
- **Errors:** `INVALID_INPUT` for NaN, infinite or not more than 0. `OUT_OF_RANGE` if `t` is outside its limits. `NO_VALUE` if the result is not finite.
- **Method:** Takes the derivative of the IF97 saturation equation.

### `saturationTemperatureSlope`

- **In plain words:** Tells you how fast the boiling temperature rises with pressure, when you know the pressure.
- **Call:** `double saturationTemperatureSlope(double p)` and `float saturationTemperatureSlope(float p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | 0.000611212 to 22.064 |

- **Result:** `double` (`float` for `float` input), the slope dt/dp in K/MPa.
- **Errors:** `INVALID_INPUT` for NaN, infinite or not more than 0. `OUT_OF_RANGE` if `p` is outside its limits. `NO_VALUE` if the result is not finite.
- **Method:** Inverts the slope of the saturation line at the saturation temperature.

### `vaporizationEnthalpy`

- **In plain words:** Tells you how much heat turns one kilogram of boiling water into steam, when you know the temperature.
- **Call:** `double vaporizationEnthalpy(double t)` and `float vaporizationEnthalpy(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 273.15 to 647.096 |

- **Result:** `double` (`float` for `float` input), the enthalpy difference between steam and liquid, in kJ/kg.
- **Errors:** `INVALID_INPUT` for NaN, infinite or not more than 0. `OUT_OF_RANGE` if `t` is outside its limits. `NO_VALUE` if the result is not finite.
- **Method:** Uses the Clapeyron relation: temperature times the slope of the saturation line times the volume change.

### `region3Pt`

- **In plain words:** Tells you the full state of dense water near the critical point, when you know its pressure and temperature. The function finds the density for you.
- **Call:** `State region3Pt(double p, double t)` and `StateF32 region3Pt(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 100, and not below the B23 line at `t` |
  | `t` | `double` or `float` | K | Temperature | 647.096 to 863.15 |

- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` for NaN, infinite or not more than 0. `OUT_OF_RANGE` if `p` or `t` is outside its limits, or if `p` is on the steam side of the B23 line: pass a point in region 3. `NO_VALUE` if the density search fails or a field is not finite.
- **Method:** Searches the density with bisection (halving an interval), then evaluates the region 3 equation.

### `saturatedLiquidRegion3`

- **In plain words:** Tells you the state of liquid water at its boiling point near the critical point, when you know the temperature.
- **Call:** `State saturatedLiquidRegion3(double t)` and `StateF32 saturatedLiquidRegion3(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 623.15 to 647.0 |

- **Result:** a `State` (or a `StateF32` for `float` input) of the liquid on the saturation line.
- **Errors:** `INVALID_INPUT` for NaN, infinite or not more than 0. `OUT_OF_RANGE` if `t` is outside 623.15 to 647.0: pass a value in range. `NO_VALUE` if the search fails or a field is not finite.
- **Method:** Searches the density at which the saturation pressure and the region 3 pressure agree.

### `saturatedVaporRegion3`

- **In plain words:** Tells you the state of steam at its boiling point near the critical point, when you know the temperature.
- **Call:** `State saturatedVaporRegion3(double t)` and `StateF32 saturatedVaporRegion3(float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` or `float` | K | Temperature | 623.15 to 647.0 |

- **Result:** a `State` (or a `StateF32` for `float` input) of the steam on the saturation line.
- **Errors:** `INVALID_INPUT` for NaN, infinite or not more than 0. `OUT_OF_RANGE` if `t` is outside 623.15 to 647.0: pass a value in range. `NO_VALUE` if the search fails or a field is not finite.
- **Method:** Searches the density at which the saturation pressure and the region 3 pressure agree, on the steam side.

### `region5ThermalCoefficients`

- **In plain words:** Tells you how very hot steam reacts to heat and pressure changes, when you know its pressure and temperature. It gives the expansion, the compressibility and the Joule-Thomson coefficient.
- **Call:** `double[] region5ThermalCoefficients(double p, double t)` and `float[] region5ThermalCoefficients(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 50 |
  | `t` | `double` or `float` | K | Temperature | 1073.15 to 2273.15 |

- **Result:** a `double[3]` (a `float[3]` for `float` input) with `[alpha, kappa, mu]`: thermal expansion (1/K), isothermal compressibility (1/MPa) and Joule-Thomson coefficient (K/MPa).
- **Errors:** `INVALID_INPUT` for NaN, infinite or not more than 0. `OUT_OF_RANGE` if an input is outside its limits. `NO_VALUE` if a value is not finite.
- **Method:** Takes the derivatives of the IF97 region 5 equation.

### `region5Ph`

- **In plain words:** Tells you the state of very hot steam, when you know its pressure and enthalpy. The function finds the temperature for you.
- **Call:** `State region5Ph(double p, double h)` and `StateF32 region5Ph(float p, float h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 50 |
  | `h` | `double` or `float` | kJ/kg | Enthalpy | finite, and the temperature found must be 1073.15 to 2273.15 K |

- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if `p` is not finite and above 0, or `h` is not finite. `OUT_OF_RANGE` if `p` is above 50 or the enthalpy gives a temperature outside region 5: pass an enthalpy that fits. `NO_VALUE` if a field is not finite.
- **Method:** Solves the region 5 enthalpy equation for the temperature by bisection.

### `region5Ps`

- **In plain words:** Tells you the state of very hot steam, when you know its pressure and entropy. The function finds the temperature for you.
- **Call:** `State region5Ps(double p, double s)` and `StateF32 region5Ps(float p, float s)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 50 |
  | `s` | `double` or `float` | kJ/(kg K) | Entropy | finite, and the temperature found must be 1073.15 to 2273.15 K |

- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if `p` is not finite and above 0, or `s` is not finite. `OUT_OF_RANGE` if `p` is above 50 or the entropy gives a temperature outside region 5: pass an entropy that fits. `NO_VALUE` if a field is not finite.
- **Method:** Solves the region 5 entropy equation for the temperature by bisection.

### `statePx`

- **In plain words:** Tells you the state of water when you know its pressure and steam quality.
- **Call:** `State statePx(double p, double x)` and `StateF32 statePx(float p, float x)`
- **Inputs:** `p` in MPa, `x` in dimensionless.
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is not finite. `OUT_OF_RANGE` if no state, or more than one state, fits the pair. A pair with two states is an error, not a guess.

### `stateTx`

- **In plain words:** Tells you the state of water when you know its temperature and steam quality.
- **Call:** `State stateTx(double t, double x)` and `StateF32 stateTx(float t, float x)`
- **Inputs:** `t` in K, `x` in dimensionless.
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is not finite. `OUT_OF_RANGE` if no state, or more than one state, fits the pair. A pair with two states is an error, not a guess.

### `stateTv`

- **In plain words:** Tells you the state of water when you know its temperature and specific volume.
- **Call:** `State stateTv(double t, double v)` and `StateF32 stateTv(float t, float v)`
- **Inputs:** `t` in K, `v` in m3/kg.
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is not finite. `OUT_OF_RANGE` if no state, or more than one state, fits the pair. A pair with two states is an error, not a guess.

### `stateTrho`

- **In plain words:** Tells you the state of water when you know its temperature and density.
- **Call:** `State stateTrho(double t, double rho)` and `StateF32 stateTrho(float t, float rho)`
- **Inputs:** `t` in K, `rho` in kg/m3.
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is not finite. `OUT_OF_RANGE` if no state, or more than one state, fits the pair. A pair with two states is an error, not a guess.

### `statePv`

- **In plain words:** Tells you the state of water when you know its pressure and specific volume.
- **Call:** `State statePv(double p, double v)` and `StateF32 statePv(float p, float v)`
- **Inputs:** `p` in MPa, `v` in m3/kg.
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is not finite. `OUT_OF_RANGE` if no state, or more than one state, fits the pair. A pair with two states is an error, not a guess.

### `stateHs`

- **In plain words:** Tells you the state of water when you know its enthalpy and entropy.
- **Call:** `State stateHs(double h, double s)` and `StateF32 stateHs(float h, float s)`
- **Inputs:** `h` in kJ/kg, `s` in kJ/(kg K).
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is not finite. `OUT_OF_RANGE` if no state, or more than one state, fits the pair. A pair with two states is an error, not a guess.

### `stateTs`

- **In plain words:** Tells you the state of water when you know its temperature and entropy.
- **Call:** `State stateTs(double t, double s)` and `StateF32 stateTs(float t, float s)`
- **Inputs:** `t` in K, `s` in kJ/(kg K).
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is not finite. `OUT_OF_RANGE` if no state, or more than one state, fits the pair. A pair with two states is an error, not a guess.

### `pressuresTs`

- **In plain words:** Gives the pressures of liquid water that have a given temperature and entropy.
- **Call:** `double[] pressuresTs(double t, double s)` and `float[] pressuresTs(float t, float s)`
- **Inputs:** `t` in K, `s` in kJ/(kg K).
- **Result:** an array of two values in MPa. The second is NaN when there is one root. When `stateTs` throws "ambiguous", `expectedValue()` and `foundValue()` of the `SteamException` hold the same two pressures.
- **Errors:** `INVALID_INPUT` or `OUT_OF_RANGE` as for `stateTs`.

### `ionizationPkw`, `ionizationPkwPt`, `ionizationPkwSaturatedLiquid`, `neutralPh`

- **In plain words:** The ionization constant pKw of water, and the neutral pH, from the IAPWS release.
- **Call:** `double ionizationPkw(double t, double rho)`, `double ionizationPkwPt(double p, double t)`, `double ionizationPkwSaturatedLiquid(double t)`, `double neutralPh(double p, double t)`, each also with `float`.
- **Inputs:** `t` in K, `rho` in kg/m3, `p` in MPa.
- **Result:** a number without unit.
- **Errors:** `INVALID_INPUT` or `OUT_OF_RANGE` when the input is outside the limits of the release.

### `property` and `propertyText`

- **In plain words:** Gives any property from any supported pair of inputs. `property` takes integer codes, `propertyText` takes short names such as `"D"`, `"P"`, `"T"` or long names such as `"density"`.
- **Call:** `double property(int output, int input1, double value1, int input2, double value2)` and `double propertyText(String output, String input1, double value1, String input2, double value2)`, each also with `float`.
- **Result:** the property in the unit of the state fields.
- **Errors:** `INVALID_INPUT` for an unknown name or code or a pair that is not supported.

### `statePh`

- **In plain words:** Tells you the state of single-phase water, when you know its pressure and enthalpy. The function finds the temperature for you.
- **Call:** `State statePh(double p, double h)` and `StateF32 statePh(float p, float h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 100 |
  | `h` | `double` or `float` | kJ/kg | Enthalpy | finite; the point must be single-phase, outside region 3, with a temperature from 273.15 to 1073.15 K |

- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if `p` is not finite and above 0, or `h` is not finite. `OUT_OF_RANGE` if `p` is above 100, or the enthalpy is in the two-phase zone, in region 3 or outside the temperature limits: pass a single-phase enthalpy. `NO_VALUE` if a field is not finite.
- **Method:** Inverts the enthalpy equation of the zone by bisection.

### `statePs`

- **In plain words:** Tells you the state of single-phase water, when you know its pressure and entropy. The function finds the temperature for you.
- **Call:** `State statePs(double p, double s)` and `StateF32 statePs(float p, float s)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | more than 0, at most 100 |
  | `s` | `double` or `float` | kJ/(kg K) | Entropy | finite; the point must be single-phase, outside region 3, with a temperature from 273.15 to 1073.15 K |

- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if `p` is not finite and above 0, or `s` is not finite. `OUT_OF_RANGE` if `p` is above 100, or the entropy is in the two-phase zone, in region 3 or outside the temperature limits: pass a single-phase entropy. `NO_VALUE` if a field is not finite.
- **Method:** Inverts the entropy equation of the zone by bisection.

### `thermalCoefficientsPt`

- **In plain words:** Tells you how liquid water or steam reacts to heat and pressure changes, when you know its pressure and temperature. It gives the expansion, the compressibility and the Joule-Thomson coefficient.
- **Call:** `double[] thermalCoefficientsPt(double p, double t)` and `float[] thermalCoefficientsPt(float p, float t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | as for `RegionOf` |
  | `t` | `double` or `float` | K | Temperature | as for `RegionOf`; the point must be in region 1, 2 or 5 |

- **Result:** a `double[3]` (a `float[3]` for `float` input) with `[alpha, kappa, mu]`: thermal expansion (1/K), isothermal compressibility (1/MPa) and Joule-Thomson coefficient (K/MPa).
- **Errors:** `INVALID_INPUT` for NaN, infinite or not more than 0. `OUT_OF_RANGE` if an input is outside its limits, or if the point is in region 3 (`p` is named): the function does not work there. `NO_VALUE` if a value is not finite.
- **Method:** Takes the derivatives of the Gibbs equation of the zone.

### `qualityPh`

- **In plain words:** Tells you how much of wet steam is vapor, when you know its pressure and enthalpy. The answer is a mass fraction from 0 to 1.
- **Call:** `double qualityPh(double p, double h)` and `float qualityPh(float p, float h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
  | `h` | `double` or `float` | kJ/kg | Enthalpy | finite; between the saturated liquid and the saturated vapor at `p` |

- **Result:** `double` (`float` for `float` input), the vapor mass fraction, with no unit.
- **Errors:** `INVALID_INPUT` if `p` is not finite and above 0, or `h` is not finite. `OUT_OF_RANGE` if `p` is outside its limits, or `h` is not between the liquid and the vapor value: the water is not wet steam.
- **Method:** Computes (h − h_liquid) / (h_vapor − h_liquid) from the saturated states at `p`.

### `qualityPs`

- **In plain words:** Tells you how much of wet steam is vapor, when you know its pressure and entropy. The answer is a mass fraction from 0 to 1.
- **Call:** `double qualityPs(double p, double s)` and `float qualityPs(float p, float s)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
  | `s` | `double` or `float` | kJ/(kg K) | Entropy | finite; between the saturated liquid and the saturated vapor at `p` |

- **Result:** `double` (`float` for `float` input), the vapor mass fraction, with no unit.
- **Errors:** `INVALID_INPUT` if `p` is not finite and above 0, or `s` is not finite. `OUT_OF_RANGE` if `p` is outside its limits, or `s` is not between the liquid and the vapor value: the water is not wet steam.
- **Method:** Computes (s − s_liquid) / (s_vapor − s_liquid) from the saturated states at `p`.

### `wetPropertiesPx`

- **In plain words:** Tells you the volume, energy, enthalpy and entropy of wet steam, when you know its pressure and vapor fraction.
- **Call:** `double[] wetPropertiesPx(double p, double x)` and `float[] wetPropertiesPx(float p, float x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | MPa | Pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
  | `x` | `double` or `float` | none | Vapor mass fraction | 0 to 1 |

- **Result:** a `double[4]` (a `float[4]` for `float` input) with `[v, u, h, s]`: volume (m³/kg), energy (kJ/kg), enthalpy (kJ/kg) and entropy (kJ/(kg K)).
- **Errors:** `INVALID_INPUT` for NaN, infinite or not more than 0 in `p`, or a non-finite `x`. `OUT_OF_RANGE` if `p` is outside its limits or `x` is outside 0 to 1.
- **Method:** Mixes the saturated liquid and vapor values: liquid + x × (vapor − liquid).

### `thermalConductivity`

- **In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.
- **Call:** `Steam.thermalConductivity(20.0, 620.0)`. Float arguments select the float overload.
- **Inputs:** `p` in MPa, greater than 0 and at most 100 through 1073.15 K, or at most 50 above it; `t` in K, from 273.15 to 1173.15.
- **Result:** A `double` (`float` for float inputs) in W/(m K).
- **Errors:** Throws `SteamException` with `INVALID_INPUT` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OUT_OF_RANGE` means a stated limit was exceeded; `NO_VALUE` means the result is not finite. Checks follow argument order.
- **Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.15g%n", Steam.thermalConductivity(20.0, 620.0));
```

```text
0.481485195101999
```

- **Method:** Evaluates the IAPWS R15-11 industrial equation, including the critical enhancement. Region 5 uses the background value.

### `thermalConductivityRhoT`

- **In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).
- **Call:** `Steam.thermalConductivityRhoT(222.0, 647.35)`. Float arguments select the float overload.
- **Inputs:** `rho` in kg/m³, greater than 0; `t` in K, from 623.15 to 863.15. The state must yield finite region 3 properties.
- **Result:** A `double` (`float` for float inputs) in W/(m K).
- **Errors:** Throws `SteamException` with `INVALID_INPUT` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OUT_OF_RANGE` means a stated limit was exceeded; `NO_VALUE` means the result is not finite. Checks follow argument order.
- **Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.15g%n", Steam.thermalConductivityRhoT(222.0, 647.35));
```

```text
0.366879411034815
```

- **Method:** Evaluates the IAPWS R15-11 industrial equation with a region 3 state from density and temperature.

### `region2Metastable`

- **In plain words:** Tells you the state of single-phase metastable vapor below saturation.
- **Call:** `Steam.region2Metastable(1.0, 450.0)` returns a `State`. Float arguments select the float overload.
- **Inputs:** `p` in MPa, from 0.000611657 to 10; `t` in K, from the 5% equilibrium moisture line to saturation at that pressure. Bounds are inclusive.
- **Result:** An `State` (`StateF32` for float inputs), with the same fields and units as `region2`. The example prints enthalpy in kJ/kg.
- **Errors:** Throws `SteamException` with `INVALID_INPUT` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OUT_OF_RANGE` means a stated limit was exceeded; `NO_VALUE` means the result is not finite. Checks follow argument order.
- **Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.15g%n", Steam.region2Metastable(1.0, 450.0).h());
```

```text
2768.81115111692
```

- **Method:** Evaluates the IF97 supplementary metastable vapor equation. Use `state_pt` for equilibrium states.

### `dielectricConstant`

- **In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.
- **Call:** `Steam.dielectricConstant(300.0, 997.0)`. Float arguments select the float overload.
- **Inputs:** `t` in K, from 238 to 873; `rho` in kg/m³, from 0 to 1300.
- **Result:** A `double` (`float` for float inputs): relative permittivity, without units.
- **Errors:** Throws `SteamException` with `INVALID_INPUT` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OUT_OF_RANGE` means a stated limit was exceeded; `NO_VALUE` means the result is not finite. Checks follow argument order.
- **Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.15g%n", Steam.dielectricConstant(300.0, 997.0));
```

```text
77.7840616258177
```

- **Method:** Evaluates the IAPWS R8-97 dielectric equation. Pass mass density directly; IF97 density can differ slightly from the IAPWS-95 density used by the release.

### `refractiveIndex`

- **In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.
- **Call:** `Steam.refractiveIndex(273.15, 999.84, 0.589)`. Float arguments select the float overload.
- **Inputs:** `t` in K, from 261.15 to 773.15; `rho` in kg/m³, from 0 to 1060; vacuum `wavelength` in micrometres, from 0.2 to 1.1.
- **Result:** A `double` (`float` for float inputs): refractive index relative to vacuum, without units.
- **Errors:** Throws `SteamException` with `INVALID_INPUT` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OUT_OF_RANGE` means a stated limit was exceeded; `NO_VALUE` means the result is not finite. Checks follow argument order.
- **Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.15g%n", Steam.refractiveIndex(273.15, 999.84, 0.589));
```

```text
1.33434342009622
```

- **Method:** Evaluates the IAPWS R9-97 Lorentz-Lorenz equation. Pass mass density directly; IF97 density can differ slightly from the IAPWS-95 density used by the release.

## Errors

A function throws `SteamException` when the C library rejects the input. It is an unchecked exception. The program does not stop: catch the exception and go on.

- `kind()` gives an `ErrorKind`: `INVALID_INPUT`, `OUT_OF_RANGE`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. The package never gives you the status number of the C library.
- `field()` is the name of the argument, and `reason()` is the rule that failed. `argumentPosition()` is the zero-based place of the argument, or -1 when none is named.
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()` hold more detail. `set()` tells which of them are set, with the flags `HAS_EXPECTED`, `HAS_FOUND`, `HAS_INDEX`, `HAS_EXPECTED_VALUE` and `HAS_FOUND_VALUE`.
- Invalid input means NaN, infinity or a pressure or temperature that is not more than 0. A function checks its arguments in order.

## Threads and memory

Each call uses its own confined arena and keeps no memory after the call. You can call the methods from many threads at once. The tests do it with 4 threads.

## Accuracy

The tests compare every result with a table of reference values for many test points, for `double` and for `float`. Each result stays within the tolerance of its row. The test points do not cover every possible input, so the tests do not prove a bound for all inputs. The measured error of each function is in the [validation report](https://github.com/ricemath/ricemath-steam/blob/main/docs/validation-report.json).

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: b23_pressure_batch, b23_temperature_batch, saturation_pressure_batch, saturation_temperature_batch, batch_kernel

The conductivity, metastable vapor, dielectric and refractive functions are available for both `double` and `float`.

## Numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md) says when to use this, what `std_dev` means and how a warning looks.

You can skip this section. The plain calls above do not change: they take the same arguments and give the same bits as before. A program that has a measured number with a standard deviation can use the `Measured` form of the same method. Give each input as `new Measured(value, stdDev)`, in the order of the plain call. A standard deviation of 0 means an exact input.

The plain call and the uncertain call side by side:

```java
// Plain call
double h = Steam.region1(3.0, 300.0).h();

// Uncertain call: the same method name, with Measured arguments
UncertainResult hu = Steam.region1(new Measured(3.0, 0.05), new Measured(300.0, 2.0)).h();
double value = hu.value();      // the same number as h for the same inputs
double stdDev = hu.stdDev();    // the standard deviation of the result
double[] gradient = hu.gradient(); // the derivative with respect to each input
```

Plain calls do not change. A method with several outputs gives an `UncertainState` (or an array of `UncertainResult`). An optional last argument `double[][] corr` gives the correlation matrix of the inputs. When a result is within 2 standard deviations of an input limit, `warnings()` holds `near_limit: <input>`. When an output jumps at a seam, that output is unavailable and `reason()` says why; the other outputs stay normal. A call that the C library rejects throws a `SteamException` that names the reason and the input. The list of covered methods is in [docs/uncertainty-scope.md](https://github.com/ricemath/ricemath-steam/blob/main/docs/uncertainty-scope.md).

## Bulk call for a whole column

`Steam.bulk(name, columns...)` runs one of the 45 functions of the bulk table on a whole column with one call into the C library. Each input is a `double[]` of the rows, or of one value that is used for every row. It returns `BulkResult` with `outputs()` (one `double[]` for each result) and `status()` (one code for each row: 0 good, 1 invalid_input, 2 out_of_range, 3 no_value). A bad row has NaN results. An unknown name, a wrong number of columns or a length that is not the rows and not 1 throws `IllegalArgumentException`. `Steam.bulk` does not change. The second method `Steam.bulkStats(name, options, columns...)` takes a `BulkStatistics.Options` value (`BulkStatistics.Options.none().withSummary().withLimits(...).withHistogram(low, high, bins).withGroups(ids).withValues(false)`) and returns `BulkStatsResult` with `outputs()`, `status()` and `statistics()`. `statistics()` has the named fields `summary()`, `limits()`, `histogram()` and `groups()`; the library calculates them in the same call, and `merge` joins the statistics of two parts of equal shape. See [docs/guide/bulk-data.md](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/bulk-data.md).

## Release notes

Newest first. The Java package uses the version of the Rust crate. Version 0 makes no stability promise.

- **Unreleased:** The Java package is in this repository. It is not in a package registry. Build it from a checkout.

The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-steam/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-steam/issues). The source of this page is in [the java folder](https://github.com/ricemath/ricemath-steam/tree/main/java).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
