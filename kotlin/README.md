# steam, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that point. Engineers use it for boilers, turbines, pipes and heating plants. Scientists use it for models and checks. For example, you ask what water is like at 3 MPa and 300 K, and you learn its density and enthalpy.

This package is the Kotlin version, in the package `com.ricemath.steam.kotlin`. It is a thin layer over the Java package of this project. It uses named arguments and default arguments, and it gives results with field names. It does no calculation: the C library of this project does all of it, through the Java package.

## Install

The package is for the desktop and server JVM, with Java 22 or later. It does not run on Android. Install it with Maven or Gradle using the coordinates in `kotlin/pom.xml`. If the registry does not have this version, build it from the source folder with `javac` and `kotlinc`. You need the Rust tools, a JDK 22 or later and `kotlinc`.

```sh
git clone https://github.com/ricemath/ricemath-steam.git
cd ricemath-steam
cargo build --release -p ricemath-steam-capi
mkdir -p kotlin/out
javac --release 22 -d kotlin/out java/src/main/java/com/ricemath/steam/*.java
kotlinc -jvm-target 22 -cp kotlin/out -d kotlin/out kotlin/src/main/kotlin/com/ricemath/steam/kotlin/*.kt
```

Run your program with the class folder, the C library and native access on:

```sh
kotlinc -jvm-target 22 -cp kotlin/out -d kotlin/out YourProgram.kt
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.steam.lib=target/release/libricemath_steam_capi.so \
  -cp kotlin/out:/path/to/kotlin-stdlib.jar YourProgramKt
```

The system property `ricemath.steam.lib` names the C library. It is `libricemath_steam_capi.so` on Linux, `libricemath_steam_capi.dylib` on macOS and `ricemath_steam_capi.dll` on Windows. The file `kotlin-stdlib.jar` is in the `lib` folder of your Kotlin install.

## Quick start

This program gets a result, shows an error and reads a result with a standard deviation:

```kotlin
import com.ricemath.steam.Measured
import com.ricemath.steam.SteamException
import com.ricemath.steam.kotlin.region1
import java.util.Locale

fun main() {
    val s = region1(p = 3.0, t = 300.0)
    println("rho = %.6f kg/m3, h = %.6f kJ/kg".format(Locale.ROOT, s.rho, s.h))
    try {
        region1(p = -1.0, t = 300.0)
    } catch (e: SteamException) {
        println("${e.kind()} ${e.field()}: ${e.reason()}")
    }
    val u = region1(p = Measured(3.0, 0.05), t = Measured(300.0, 2.0)).h
    println("h = %.6f kJ/kg, std dev = %.6f, note = %s".format(Locale.ROOT, u.value(), u.stdDev(), u.warnings()))
}
```

```text
rho = 997.852940 kg/m3, h = 115.331273 kJ/kg
INVALID_INPUT p: must be finite and greater than 0
h = 115.331273 kJ/kg, std dev = 8.346151, note = []
```

## Functions

Every function is a top-level function of the package `com.ricemath.steam.kotlin`. Each function has a `Double` form and a `Float` form. The C library calculates in `double` and rounds each `Float` result once. Write your numbers with a decimal point (`3.0`): an `Int` argument does not compile. Each argument has a name, so you can write `region1(p = 3.0, t = 300.0)`.

A *state* is a `State` (or a `StateF32` for `Float`). It has the fields `p` pressure (MPa), `t` temperature (K), `rho` density (kg/m³), `v` volume (m³/kg), `u` energy (kJ/kg), `h` enthalpy (kJ/kg), `s` entropy (kJ/(kg K)), `cp` and `cv` heat capacities (kJ/(kg K)) and `w` speed of sound (m/s).

Units for all functions: pressure `p` in MPa, temperature `t` in K, density `rho` in kg/m³, enthalpy `h` in kJ/kg, entropy `s` in kJ/(kg K), vapor mass fraction `x` with no unit. `version()` gives the version of the C library.

The `Double` form, the `Float` form and the `Measured` form of a function share one line of the table. A function with a `Measured` form takes an optional last argument `corr`, the correlation matrix of the inputs. Some C functions have no Kotlin function of the same name; each one has a reason in the file `kotlin/not-in-this-package.tsv`.

<!-- functions:begin (written by tools/gen_kotlin.py) -->

| Function | Inputs with units | Result with unit |
|---|---|---|
| `libraryFileName` | none | `String`, the file name of the C library, no unit |
| `bulk` | `name`, `columns` (units of the function) | `BulkResult`, units of the function |
| `bulkStats` | `name`, `options`, `columns` (units of the function) | `BulkStatsResult`, units of the function |
| `functionCount` | none | `Int`, see the section |
| `bulkCalls` | none | `Long`, a count with no unit |
| `version` | none | `String`, the version text, no unit |
| `region1` | `p` MPa, `t` K and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `region2` | `p` MPa, `t` K and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `region3` | `rho` kg/m³, `t` K and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `region5` | `p` MPa, `t` K and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `statePt` | `p` MPa, `t` K and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `saturatedLiquid` | `t` K and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `saturatedVapor` | `t` K and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `saturationPressure` | `t` K and `Measured` form | `Double` or `Float` or `UncertainResult`, MPa |
| `saturationTemperature` | `p` MPa and `Measured` form | `Double` or `Float` or `UncertainResult`, K |
| `b23Pressure` | `t` K and `Measured` form | `Double` or `Float` or `UncertainResult`, MPa |
| `b23Temperature` | `p` MPa and `Measured` form | `Double` or `Float` or `UncertainResult`, K |
| `surfaceTension` | `t` K and `Measured` form | `Double` or `Float` or `UncertainResult`, N/m |
| `viscosity` | `rho` kg/m³, `t` K and `Measured` form | `Double` or `Float` or `UncertainResult`, Pa s |
| `thermalConductivityBackground` | `rho` kg/m³, `t` K and `Measured` form | `Double` or `Float`, W/(m K) |
| `thermalConductivity` | `p` MPa, `t` K and `Measured` form | `Double` or `Float`, W/(m K) |
| `thermalConductivityRhoT` | `rho` kg/m³, `t` K and `Measured` form | `Double` or `Float`, W/(m K) |
| `region2Metastable` | `p` MPa, `t` K and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `dielectricConstant` | `t` K, `rho` kg/m³ and `Measured` form | `Double` or `Float` or `UncertainResult`, no unit |
| `refractiveIndex` | `t` K, `rho` kg/m³, `wavelength` µm and `Measured` form | `Double` or `Float` or `UncertainResult`, no unit |
| `regionOf` | `p` MPa, `t` K | `Region`, no unit |
| `saturationPressureSlope` | `t` K and `Measured` form | `Double` or `Float` or `UncertainResult`, MPa/K |
| `saturationTemperatureSlope` | `p` MPa and `Measured` form | `Double` or `Float` or `UncertainResult`, K/MPa |
| `vaporizationEnthalpy` | `t` K and `Measured` form | `Double` or `Float` or `UncertainResult`, kJ/kg |
| `region3Pt` | `p` MPa, `t` K and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `saturatedLiquidRegion3` | `t` K and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `saturatedVaporRegion3` | `t` K and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `region5ThermalCoefficients` | `p` MPa, `t` K and `Measured` form | `DoubleArray` or `FloatArray` (alpha 1/K, kappa 1/MPa, mu K/MPa) |
| `region5Ph` | `p` MPa, `h` kJ/kg and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `region5Ps` | `p` MPa, `s` kJ/(kg K) and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `statePx` | `p` MPa, `x` no unit | `State` or `StateF32`, fields with the units listed above the table |
| `stateTx` | `t` K, `x` no unit | `State` or `StateF32`, fields with the units listed above the table |
| `stateTv` | `t` K, `v` m³/kg | `State` or `StateF32`, fields with the units listed above the table |
| `stateTrho` | `t` K, `rho` kg/m³ | `State` or `StateF32`, fields with the units listed above the table |
| `statePv` | `p` MPa, `v` m³/kg | `State` or `StateF32`, fields with the units listed above the table |
| `stateHs` | `h` kJ/kg, `s` kJ/(kg K) | `State` or `StateF32`, fields with the units listed above the table |
| `stateTs` | `t` K, `s` kJ/(kg K) | `State` or `StateF32`, fields with the units listed above the table |
| `ionizationPkw` | `t` K, `rho` kg/m³ | `Double` or `Float`, no unit |
| `ionizationPkwPt` | `p` MPa, `t` K | `Double` or `Float`, no unit |
| `ionizationPkwSaturatedLiquid` | `t` K | `Double` or `Float`, no unit |
| `neutralPh` | `p` MPa, `t` K | `Double` or `Float`, no unit |
| `pressuresTs` | `t` K, `s` kJ/(kg K) | `DoubleArray` or `FloatArray`, MPa |
| `property` | `output`, `input1`, `value1`, `input2`, `value2` (value units as the inputs) | `Double` or `Float`, the unit of the state fields |
| `propertyText` | `output`, `input1`, `value1`, `input2`, `value2` (value units as the inputs) | `Double` or `Float`, the unit of the state fields |
| `statePh` | `p` MPa, `h` kJ/kg and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `statePs` | `p` MPa, `s` kJ/(kg K) and `Measured` form | `State` or `StateF32` or `UncertainState`, fields with the units listed above the table |
| `thermalCoefficientsPt` | `p` MPa, `t` K and `Measured` form | `DoubleArray` or `FloatArray` (alpha 1/K, kappa 1/MPa, mu K/MPa) |
| `qualityPh` | `p` MPa, `h` kJ/kg and `Measured` form | `Double` or `Float` or `UncertainResult`, no unit |
| `qualityPs` | `p` MPa, `s` kJ/(kg K) and `Measured` form | `Double` or `Float` or `UncertainResult`, no unit |
| `wetPropertiesPx` | `p` MPa, `x` no unit and `Measured` form | `DoubleArray` or `FloatArray` (v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K)) |
| `bulkOptions` | `summary`, `limits`, `histogram`, `groups`, `values`, `column`, `firstRow` (no unit) | `BulkStatistics.Options`, no unit |

### `region1`

**In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.
- **Call:** `State region1(double p, double t)` and `StateF32 region1(float p, float t)`
- **Inputs:**

### `region2`

**In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.
- **Call:** `State region2(double p, double t)` and `StateF32 region2(float p, float t)`
- **Inputs:**

### `region3`

**In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.
- **Call:** `State region3(double rho, double t)` and `StateF32 region3(float rho, float t)`
- **Inputs:**

### `region5`

**In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.
- **Call:** `State region5(double p, double t)` and `StateF32 region5(float p, float t)`
- **Inputs:**

### `statePt`

**In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.
- **Call:** `State statePt(double p, double t)` and `StateF32 statePt(float p, float t)`
- **Inputs:**

### `saturatedLiquid`

**In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.
- **Call:** `State saturatedLiquid(double t)` and `StateF32 saturatedLiquid(float t)`
- **Inputs:**

### `saturatedVapor`

**In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.
- **Call:** `State saturatedVapor(double t)` and `StateF32 saturatedVapor(float t)`
- **Inputs:**

### `saturationPressure`

**In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.
- **Call:** `double saturationPressure(double t)` and `float saturationPressure(float t)`
- **Inputs:**

### `saturationTemperature`

**In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.
- **Call:** `double saturationTemperature(double p)` and `float saturationTemperature(float p)`
- **Inputs:**

### `b23Pressure`

**In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.
- **Call:** `double b23Pressure(double t)` and `float b23Pressure(float t)`
- **Inputs:**

### `b23Temperature`

**In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.
- **Call:** `double b23Temperature(double p)` and `float b23Temperature(float p)`
- **Inputs:**

### `surfaceTension`

**In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.
- **Call:** `double surfaceTension(double t)` and `float surfaceTension(float t)`
- **Inputs:**

### `viscosity`

**In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.
- **Call:** `double viscosity(double rho, double t)` and `float viscosity(float rho, float t)`
- **Inputs:**

### `thermalConductivityBackground`

**In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.
- **Call:** `double thermalConductivityBackground(double rho, double t)` and `float thermalConductivityBackground(float rho, float t)`
- **Inputs:**

### `thermalConductivity`

**In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.
- **Call:** `double thermalConductivity(double p, double t)` and `float thermalConductivity(float p, float t)`
- **Inputs:**

### `thermalConductivityRhoT`

**In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).
- **Call:** `double thermalConductivityRhoT(double rho, double t)` and `float thermalConductivityRhoT(float rho, float t)`
- **Inputs:**

### `region2Metastable`

**In plain words:** Tells you the state of single-phase metastable vapor below saturation.
- **Call:** `State region2Metastable(double p, double t)` and `StateF32 region2Metastable(float p, float t)`
- **Inputs:**

### `dielectricConstant`

**In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.
- **Call:** `double dielectricConstant(double t, double rho)` and `float dielectricConstant(float t, float rho)`
- **Inputs:**

### `refractiveIndex`

**In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.
- **Call:** `double refractiveIndex(double t, double rho, double wavelength)` and `float refractiveIndex(float t, float rho, float wavelength)`
- **Inputs:**

### `regionOf`

**In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.
- **Call:** `Region regionOf(double p, double t)` and `Region regionOf(float p, float t)`
- **Inputs:**

### `saturationPressureSlope`

**In plain words:** Tells you how fast the boiling pressure rises with temperature, when you know the temperature.
- **Call:** `double saturationPressureSlope(double t)` and `float saturationPressureSlope(float t)`
- **Inputs:**

### `saturationTemperatureSlope`

**In plain words:** Tells you how fast the boiling temperature rises with pressure, when you know the pressure.
- **Call:** `double saturationTemperatureSlope(double p)` and `float saturationTemperatureSlope(float p)`
- **Inputs:**

### `vaporizationEnthalpy`

**In plain words:** Tells you how much heat turns one kilogram of boiling water into steam, when you know the temperature.
- **Call:** `double vaporizationEnthalpy(double t)` and `float vaporizationEnthalpy(float t)`
- **Inputs:**

### `region3Pt`

**In plain words:** Tells you the full state of dense water near the critical point, when you know its pressure and temperature. The function finds the density for you.
- **Call:** `State region3Pt(double p, double t)` and `StateF32 region3Pt(float p, float t)`
- **Inputs:**

### `saturatedLiquidRegion3`

**In plain words:** Tells you the state of liquid water at its boiling point near the critical point, when you know the temperature.
- **Call:** `State saturatedLiquidRegion3(double t)` and `StateF32 saturatedLiquidRegion3(float t)`
- **Inputs:**

### `saturatedVaporRegion3`

**In plain words:** Tells you the state of steam at its boiling point near the critical point, when you know the temperature.
- **Call:** `State saturatedVaporRegion3(double t)` and `StateF32 saturatedVaporRegion3(float t)`
- **Inputs:**

### `region5ThermalCoefficients`

**In plain words:** Tells you how very hot steam reacts to heat and pressure changes, when you know its pressure and temperature. It gives the expansion, the compressibility and the Joule-Thomson coefficient.
- **Call:** `double[] region5ThermalCoefficients(double p, double t)` and `float[] region5ThermalCoefficients(float p, float t)`
- **Inputs:**

### `region5Ph`

**In plain words:** Tells you the state of very hot steam, when you know its pressure and enthalpy. The function finds the temperature for you.
- **Call:** `State region5Ph(double p, double h)` and `StateF32 region5Ph(float p, float h)`
- **Inputs:**

### `region5Ps`

**In plain words:** Tells you the state of very hot steam, when you know its pressure and entropy. The function finds the temperature for you.
- **Call:** `State region5Ps(double p, double s)` and `StateF32 region5Ps(float p, float s)`
- **Inputs:**

### `statePx`

**In plain words:** Tells you the state of water when you know its pressure and steam quality.
- **Call:** `State statePx(double p, double x)` and `StateF32 statePx(float p, float x)`
- **Inputs:** `p` in MPa, `x` in dimensionless.
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is not finite. `OUT_OF_RANGE` if no state, or more than one state, fits the pair. A pair with two states is an error, not a guess.

### `stateTx`

**In plain words:** Tells you the state of water when you know its temperature and steam quality.
- **Call:** `State stateTx(double t, double x)` and `StateF32 stateTx(float t, float x)`
- **Inputs:** `t` in K, `x` in dimensionless.
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is not finite. `OUT_OF_RANGE` if no state, or more than one state, fits the pair. A pair with two states is an error, not a guess.

### `stateTv`

**In plain words:** Tells you the state of water when you know its temperature and specific volume.
- **Call:** `State stateTv(double t, double v)` and `StateF32 stateTv(float t, float v)`
- **Inputs:** `t` in K, `v` in m3/kg.
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is not finite. `OUT_OF_RANGE` if no state, or more than one state, fits the pair. A pair with two states is an error, not a guess.

### `stateTrho`

**In plain words:** Tells you the state of water when you know its temperature and density.
- **Call:** `State stateTrho(double t, double rho)` and `StateF32 stateTrho(float t, float rho)`
- **Inputs:** `t` in K, `rho` in kg/m3.
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is not finite. `OUT_OF_RANGE` if no state, or more than one state, fits the pair. A pair with two states is an error, not a guess.

### `statePv`

**In plain words:** Tells you the state of water when you know its pressure and specific volume.
- **Call:** `State statePv(double p, double v)` and `StateF32 statePv(float p, float v)`
- **Inputs:** `p` in MPa, `v` in m3/kg.
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is not finite. `OUT_OF_RANGE` if no state, or more than one state, fits the pair. A pair with two states is an error, not a guess.

### `stateHs`

**In plain words:** Tells you the state of water when you know its enthalpy and entropy.
- **Call:** `State stateHs(double h, double s)` and `StateF32 stateHs(float h, float s)`
- **Inputs:** `h` in kJ/kg, `s` in kJ/(kg K).
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is not finite. `OUT_OF_RANGE` if no state, or more than one state, fits the pair. A pair with two states is an error, not a guess.

### `stateTs`

**In plain words:** Tells you the state of water when you know its temperature and entropy.
- **Call:** `State stateTs(double t, double s)` and `StateF32 stateTs(float t, float s)`
- **Inputs:** `t` in K, `s` in kJ/(kg K).
- **Result:** a `State` (or a `StateF32` for `float` input).
- **Errors:** `INVALID_INPUT` if an input is not finite. `OUT_OF_RANGE` if no state, or more than one state, fits the pair. A pair with two states is an error, not a guess.

### `pressuresTs`

**In plain words:** Gives the pressures of liquid water that have a given temperature and entropy.
- **Call:** `double[] pressuresTs(double t, double s)` and `float[] pressuresTs(float t, float s)`
- **Inputs:** `t` in K, `s` in kJ/(kg K).
- **Result:** an array of two values in MPa. The second is NaN when there is one root. When `stateTs` throws "ambiguous", `expectedValue()` and `foundValue()` of the `SteamException` hold the same two pressures.
- **Errors:** `INVALID_INPUT` or `OUT_OF_RANGE` as for `stateTs`.

### `ionizationPkw`, `ionizationPkwPt`, `ionizationPkwSaturatedLiquid`, `neutralPh`

**In plain words:** The ionization constant pKw of water, and the neutral pH, from the IAPWS release.
- **Call:** `double ionizationPkw(double t, double rho)`, `double ionizationPkwPt(double p, double t)`, `double ionizationPkwSaturatedLiquid(double t)`, `double neutralPh(double p, double t)`, each also with `float`.
- **Inputs:** `t` in K, `rho` in kg/m3, `p` in MPa.
- **Result:** a number without unit.
- **Errors:** `INVALID_INPUT` or `OUT_OF_RANGE` when the input is outside the limits of the release.

### `property` and `propertyText`

**In plain words:** Gives any property from any supported pair of inputs. `property` takes integer codes, `propertyText` takes short names such as `"D"`, `"P"`, `"T"` or long names such as `"density"`.
- **Call:** `double property(int output, int input1, double value1, int input2, double value2)` and `double propertyText(String output, String input1, double value1, String input2, double value2)`, each also with `float`.
- **Result:** the property in the unit of the state fields.
- **Errors:** `INVALID_INPUT` for an unknown name or code or a pair that is not supported.

### `statePh`

**In plain words:** Tells you the state of single-phase water, when you know its pressure and enthalpy. The function finds the temperature for you.
- **Call:** `State statePh(double p, double h)` and `StateF32 statePh(float p, float h)`
- **Inputs:**

### `statePs`

**In plain words:** Tells you the state of single-phase water, when you know its pressure and entropy. The function finds the temperature for you.
- **Call:** `State statePs(double p, double s)` and `StateF32 statePs(float p, float s)`
- **Inputs:**

### `thermalCoefficientsPt`

**In plain words:** Tells you how liquid water or steam reacts to heat and pressure changes, when you know its pressure and temperature. It gives the expansion, the compressibility and the Joule-Thomson coefficient.
- **Call:** `double[] thermalCoefficientsPt(double p, double t)` and `float[] thermalCoefficientsPt(float p, float t)`
- **Inputs:**

### `qualityPh`

**In plain words:** Tells you how much of wet steam is vapor, when you know its pressure and enthalpy. The answer is a mass fraction from 0 to 1.
- **Call:** `double qualityPh(double p, double h)` and `float qualityPh(float p, float h)`
- **Inputs:**

### `qualityPs`

**In plain words:** Tells you how much of wet steam is vapor, when you know its pressure and entropy. The answer is a mass fraction from 0 to 1.
- **Call:** `double qualityPs(double p, double s)` and `float qualityPs(float p, float s)`
- **Inputs:**

### `wetPropertiesPx`

**In plain words:** Tells you the volume, energy, enthalpy and entropy of wet steam, when you know its pressure and vapor fraction.
- **Call:** `double[] wetPropertiesPx(double p, double x)` and `float[] wetPropertiesPx(float p, float x)`
- **Inputs:**

### `thermalConductivity`

**In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.
- **Call:** `Steam.thermalConductivity(20.0, 620.0)`. Float arguments select the float overload.
- **Inputs:** `p` in MPa, greater than 0 and at most 100 through 1073.15 K, or at most 50 above it; `t` in K, from 273.15 to 1173.15.
- **Result:** A `double` (`float` for float inputs) in W/(m K).
- **Errors:** Throws `SteamException` with `INVALID_INPUT` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OUT_OF_RANGE` means a stated limit was exceeded; `NO_VALUE` means the result is not finite. Checks follow argument order.
- **Example:**

### `thermalConductivityRhoT`

**In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).
- **Call:** `Steam.thermalConductivityRhoT(222.0, 647.35)`. Float arguments select the float overload.
- **Inputs:** `rho` in kg/m³, greater than 0; `t` in K, from 623.15 to 863.15. The state must yield finite region 3 properties.
- **Result:** A `double` (`float` for float inputs) in W/(m K).
- **Errors:** Throws `SteamException` with `INVALID_INPUT` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OUT_OF_RANGE` means a stated limit was exceeded; `NO_VALUE` means the result is not finite. Checks follow argument order.
- **Example:**

### `region2Metastable`

**In plain words:** Tells you the state of single-phase metastable vapor below saturation.
- **Call:** `Steam.region2Metastable(1.0, 450.0)` returns a `State`. Float arguments select the float overload.
- **Inputs:** `p` in MPa, from 0.000611657 to 10; `t` in K, from the 5% equilibrium moisture line to saturation at that pressure. Bounds are inclusive.
- **Result:** An `State` (`StateF32` for float inputs), with the same fields and units as `region2`. The example prints enthalpy in kJ/kg.
- **Errors:** Throws `SteamException` with `INVALID_INPUT` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OUT_OF_RANGE` means a stated limit was exceeded; `NO_VALUE` means the result is not finite. Checks follow argument order.
- **Example:**

### `dielectricConstant`

**In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.
- **Call:** `Steam.dielectricConstant(300.0, 997.0)`. Float arguments select the float overload.
- **Inputs:** `t` in K, from 238 to 873; `rho` in kg/m³, from 0 to 1300.
- **Result:** A `double` (`float` for float inputs): relative permittivity, without units.
- **Errors:** Throws `SteamException` with `INVALID_INPUT` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OUT_OF_RANGE` means a stated limit was exceeded; `NO_VALUE` means the result is not finite. Checks follow argument order.
- **Example:**

### `refractiveIndex`

**In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.
- **Call:** `Steam.refractiveIndex(273.15, 999.84, 0.589)`. Float arguments select the float overload.
- **Inputs:** `t` in K, from 261.15 to 773.15; `rho` in kg/m³, from 0 to 1060; vacuum `wavelength` in micrometres, from 0.2 to 1.1.
- **Result:** A `double` (`float` for float inputs): refractive index relative to vacuum, without units.
- **Errors:** Throws `SteamException` with `INVALID_INPUT` for nonfinite inputs, nonpositive temperature or pressure, or invalid density or wavelength. `OUT_OF_RANGE` means a stated limit was exceeded; `NO_VALUE` means the result is not finite. Checks follow argument order.
- **Example:**

<!-- functions:end -->

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: b23_pressure_batch, b23_temperature_batch, saturation_pressure_batch, saturation_temperature_batch, batch_kernel

## Errors

A function throws `SteamException` when the C library rejects the input. It is an unchecked exception. The program does not stop: catch the exception and go on.

- `kind()` gives an `ErrorKind`: `INVALID_INPUT`, `OUT_OF_RANGE`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `field()` is the name of the argument, and `reason()` is the rule that failed. `argumentPosition()` is the zero-based place of the argument, or -1 when none is named.
- In the example above, `region1(p = -1.0, t = 300.0)` gives `INVALID_INPUT p: must be finite and greater than 0`.

## Numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md) says when to use this, what `std_dev` means and how a warning looks.

In the example above, the last line shows the value, the standard deviation and the note: `note = []` means that there is no warning. You can skip this section. A program that has a measured number with a standard deviation gives each input as `Measured(value, stdDev)` to the same function. The function gives an `UncertainState` (or an `UncertainResult`, or an array of them). Each `UncertainResult` has `value()`, `stdDev()`, `gradient()` (the derivative with respect to each input) and `warnings()`. When the result is within 2 standard deviations of a limit of the formulation, `warnings()` holds a note that names it. When the result has no value, `isAvailable()` is false and `reason()` says why.

## Bulk call for a whole column

`bulk(name, columns...)` runs one function of the bulk table on a whole column with one call into the C library. Each column is a `DoubleArray` of the rows, or of one value that is used for every row. It gives a `BulkResult` with `outputs()` and `status()`. `bulkStats(name, options, columns...)` also gives statistics; make the options with `bulkOptions(summary = true)`. `bulkCalls()` counts the calls.

## Release notes

Newest first. The Kotlin package uses the version of the Rust crate. Version 0 makes no stability promise.

- **Unreleased:** Install with the Maven or Gradle coordinates in the Install section. If the registry does not have this version, build it from a checkout.

The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-steam/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-steam/issues). The source of this page is in [the kotlin folder](https://github.com/ricemath/ricemath-steam/tree/main/kotlin).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
