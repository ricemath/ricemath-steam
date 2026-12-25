# steam, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/steam.svg)](https://pkg.go.dev/ricemath.com/steam)

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that point. Engineers use it for boilers, turbines, pipes and heating plants. Scientists use it for models and checks. For example, you ask what water is like at 3 MPa and 300 K. The library says the water is liquid and gives its density and its energy. The library uses the standard equations of IAPWS (the International Association for the Properties of Water and Steam).

This package is the Go version. It is pure Go. It needs no cgo and no other module.

## Install

Install the package with `go get ricemath.com/steam@v0.1.2`. To build the package from a checkout of the repository instead:

```sh
git clone https://github.com/ricemath/ricemath-steam.git
cd ricemath-steam/go
go build ./...
go test ./...
```

To use the package in your own module, point your `go.mod` at the checkout:

```sh
go mod edit -require=ricemath.com/steam@v0.0.0 -replace=ricemath.com/steam=/your/checkout/ricemath-steam/go
```

- Go version: 1.24 or later (the `go` line of `go.mod`).
- Platforms: any platform that Go supports. The tests cross build for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- Import line: `import steam "ricemath.com/steam"`

## Quick start

This program gets a result:

```go
package main

import (
	"fmt"

	steam "ricemath.com/steam"
)

func main() {
	p, err := steam.B23Pressure(623.15)
	if err != nil {
		panic(err)
	}
	fmt.Printf("B23 pressure: %.10g MPa\n", p)
}
```

```text
B23 pressure: 16.52916425 MPa
```

This program shows an error and how to test it:

```go
package main

import (
	"errors"
	"fmt"
	"math"

	steam "ricemath.com/steam"
)

func main() {
	_, err := steam.SaturationPressure(math.NaN())
	fmt.Printf("Invalid input: %t\n", errors.Is(err, steam.ErrInvalidInput))
	var detail *steam.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("Argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("Error: %v\n", err)
}
```

```text
Invalid input: true
Argument: t; reason: must be finite and greater than 0
Error: invalid input t: must be finite and greater than 0
```

## Functions

Each function returns a value and an `error`. Check the error before you use the value. In this list, a *state* is a `State` struct (see [Number types](#number-types)).

| Function | What it does |
|---|---|
| [`B23Pressure`](#b23pressure), [`B23Temperature`](#b23temperature) | Region 2 and 3 boundary |
| [`Region1`](#region1), [`Region2`](#region2), [`Region3`](#region3), [`Region3Pt`](#region3pt), [`Region5`](#region5) | State in one region |
| [`Region5Ph`](#region5ph), [`Region5Ps`](#region5ps), [`Region5ThermalCoefficients`](#region5thermalcoefficients) | Region 5 inverse states and coefficients |
| [`SaturatedLiquidRegion3`](#saturatedliquidregion3), [`SaturatedVaporRegion3`](#saturatedvaporregion3) | Saturated states in region 3 |
| [`SaturationPressure`](#saturationpressure), [`SaturationTemperature`](#saturationtemperature) | Saturation line |
| [`SaturationPressureSlope`](#saturationpressureslope), [`SaturationTemperatureSlope`](#saturationtemperatureslope) | Slope of the saturation line |
| [`VaporizationEnthalpy`](#vaporizationenthalpy) | Enthalpy of vaporization |
| [`RegionOf`](#regionof) | Region of a point |
| [`StatePt`](#statept), [`StatePh`](#stateph), [`StatePs`](#stateps) | State from pressure and temperature, enthalpy or entropy |
| [`SaturatedLiquid`](#saturatedliquid), [`SaturatedVapor`](#saturatedvapor) | Saturated states from temperature |
| [`ThermalCoefficientsPt`](#thermalcoefficientspt) | Expansion, compressibility and Joule-Thomson coefficients |
| [`QualityPh`](#qualityph), [`QualityPs`](#qualityps), [`WetPropertiesPx`](#wetpropertiespx) | Wet steam |
| `ThermalConductivity`, `ThermalConductivityRhoT` | Conductivity with critical enhancement |
| `Region2Metastable` | Metastable vapor state |
| `DielectricConstant`, `RefractiveIndex` | Electrical and optical properties |
| [`StatePx`](#statepx), [`StateTx`](#statetx), [`StateTs`](#statets), [`PressuresTs`](#pressurests), [`StateTv`](#statetv), [`StateTrho`](#statetrho), [`StatePv`](#statepv), [`StateHs`](#statehs) | State from other pairs of inputs |
| [`StateFrom`](#statefrom), [`PropertyOf`](#propertyof), [`PropertyText`](#propertytext) | Property by name |
| [`IonizationPkw`](#ionizationpkw), [`IonizationPkwPt`](#ionizationpkwpt), [`IonizationPkwSaturatedLiquid`](#ionizationpkwsaturatedliquid), [`NeutralPh`](#neutralph) | Ionization constant of water |
| [`SurfaceTension`](#surfacetension), [`Viscosity`](#viscosity), [`ThermalConductivityBackground`](#thermalconductivitybackground) | Transport properties |

Units for all functions: pressure `p` in MPa, temperature `t` in K, density `rho` in kg/m³, enthalpy `h` in kJ/kg, entropy `s` in kJ/(kg K), vapor mass fraction `x` with no unit.

### `B23Pressure`

- **In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.
- **Call:** `func B23Pressure[T Float](t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` (`float32` or `float64`) | K | Temperature | 623.15 to 863.15 |

- **Result:** `T`, in MPa. It is the pressure on the B23 line.
- **Errors:** `ErrInvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `ErrOutOfRange` if `t` is outside 623.15 to 863.15: pass a value in range. `ErrNoValue` if the result is not finite.
- **Example:**

  ```go
  p, err := steam.B23Pressure(700.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("p = %.6f MPa\n", p)
  ```

  ```text
  p = 30.477197 MPa
  ```

- **Method:** Evaluates the IF97 B23 equation.

### `B23Temperature`

- **In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.
- **Call:** `func B23Temperature[T Float](p T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | 16.5291643 to 100 |

- **Result:** `T`, in K.
- **Errors:** `ErrInvalidInput` if `p` is NaN, infinite or not more than 0: pass a finite number above 0. `ErrOutOfRange` if `p` is outside its limits: pass a value in range. `ErrNoValue` if the result is not finite.
- **Example:**

  ```go
  t, err := steam.B23Temperature(25.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("t = %.6f K\n", t)
  ```

  ```text
  t = 676.810486 K
  ```

- **Method:** Evaluates the inverse of the IF97 B23 equation.

### `Region1`

- **In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.
- **Call:** `func Region1[T Float](p, t T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | more than 0, at most 100 |
  | `t` | `T` | K | Temperature | 273.15 to 623.15 |

- **Result:** `State[T]` with density, energy, enthalpy, entropy, heat capacities and speed of sound (fields `P`, `T`, `Rho`, `V`, `U`, `H`, `S`, `Cp`, `Cv`, `W`; see [Number types](#number-types)).
- **Errors:** `ErrInvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `ErrOutOfRange` if an input is outside its limits: pass values in range. `ErrNoValue` if a result field is not finite. The function does not check that the water is really liquid.
- **Example:**

  ```go
  s, err := steam.Region1(3.0, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("h = %.6f kJ/kg, rho = %.6f kg/m3\n", s.H, s.Rho)
  ```

  ```text
  h = 115.331273 kJ/kg, rho = 997.852940 kg/m3
  ```

- **Method:** Evaluates the IF97 region 1 equation and its derivatives.

### `Region2`

- **In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.
- **Call:** `func Region2[T Float](p, t T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | more than 0, at most 100 |
  | `t` | `T` | K | Temperature | 273.15 to 1073.15 |

- **Result:** `State[T]` with density, energy, enthalpy, entropy, heat capacities and speed of sound.
- **Errors:** `ErrInvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `ErrOutOfRange` if an input is outside its limits: pass values in range. `ErrNoValue` if a result field is not finite. The function does not check that the water is really steam.
- **Example:**

  ```go
  s, err := steam.Region2(1.0, 500.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("h = %.6f kJ/kg, rho = %.6f kg/m3\n", s.H, s.Rho)
  ```

  ```text
  h = 2891.276565 kJ/kg, rho = 4.532542 kg/m3
  ```

- **Method:** Evaluates the IF97 region 2 equation and its derivatives.

### `Region3`

- **In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.
- **Call:** `func Region3[T Float](rho, t T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `T` | kg/m³ | Density | more than 0 |
  | `t` | `T` | K | Temperature | 623.15 to 863.15 |

- **Result:** `State[T]`. Its pressure `P` is the pressure that the equation gives.
- **Errors:** `ErrInvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `ErrOutOfRange` if an input is outside its limits: pass values in range. `ErrNoValue` if a result field is not finite. The function does not check the zone boundaries.
- **Example:**

  ```go
  s, err := steam.Region3(500.0, 650.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("p = %.6f MPa, h = %.6f kJ/kg\n", s.P, s.H)
  ```

  ```text
  p = 25.583702 MPa, h = 1863.430190 kJ/kg
  ```

- **Method:** Evaluates the IF97 region 3 equation and its derivatives.

### `Region3Pt`

- **In plain words:** Tells you the full state of dense water near the critical point, when you know its pressure and temperature. The function finds the density for you.
- **Call:** `func Region3Pt[T Float](p, t T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | more than 0, at most 100, and not below the B23 line at `t` |
  | `t` | `T` | K | Temperature | 647.096 to 863.15 |

- **Result:** `State[T]`.
- **Errors:** `ErrInvalidInput` for NaN, infinite or not more than 0. `ErrOutOfRange` if `p` or `t` is outside its limits, or if `p` is on the steam side of the B23 line: pass a point in region 3. `ErrNoValue` if the density search fails or a field is not finite.
- **Example:**

  ```go
  s, err := steam.Region3Pt(25.0, 650.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("rho = %.6f kg/m3, h = %.6f kJ/kg\n", s.Rho, s.H)
  ```

  ```text
  rho = 488.875052 kg/m3, h = 1876.359123 kJ/kg
  ```

- **Method:** Searches the density with bisection (halving an interval), then evaluates the region 3 equation.

### `Region5`

- **In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.
- **Call:** `func Region5[T Float](p, t T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | more than 0, at most 50 |
  | `t` | `T` | K | Temperature | 1073.15 to 2273.15 |

- **Result:** `State[T]` with density, energy, enthalpy, entropy, heat capacities and speed of sound.
- **Errors:** `ErrInvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `ErrOutOfRange` if an input is outside its limits: pass values in range. `ErrNoValue` if a result field is not finite.
- **Example:**

  ```go
  s, err := steam.Region5(1.0, 1500.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("h = %.6f kJ/kg, rho = %.6f kg/m3\n", s.H, s.Rho)
  ```

  ```text
  h = 5218.862893 kJ/kg, rho = 1.444539 kg/m3
  ```

- **Method:** Evaluates the IF97 region 5 equation and its derivatives.

### `Region5Ph`

- **In plain words:** Tells you the state of very hot steam, when you know its pressure and enthalpy. The function finds the temperature for you.
- **Call:** `func Region5Ph[T Float](p, h T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | more than 0, at most 50 |
  | `h` | `T` | kJ/kg | Enthalpy | finite, and the temperature found must be 1073.15 to 2273.15 K |

- **Result:** `State[T]`.
- **Errors:** `ErrInvalidInput` if `p` is not finite and above 0, or `h` is not finite. `ErrOutOfRange` if `p` is above 50 or the enthalpy gives a temperature outside region 5: pass an enthalpy that fits. `ErrNoValue` if a field is not finite.
- **Example:**

  ```go
  s, err := steam.Region5Ph(1.0, 5000.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("t = %.6f K\n", s.T)
  ```

  ```text
  t = 1415.636198 K
  ```

- **Method:** Solves the region 5 enthalpy equation for the temperature by bisection.

### `Region5Ps`

- **In plain words:** Tells you the state of very hot steam, when you know its pressure and entropy. The function finds the temperature for you.
- **Call:** `func Region5Ps[T Float](p, s T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | more than 0, at most 50 |
  | `s` | `T` | kJ/(kg K) | Entropy | finite, and the temperature found must be 1073.15 to 2273.15 K |

- **Result:** `State[T]`.
- **Errors:** `ErrInvalidInput` if `p` is not finite and above 0, or `s` is not finite. `ErrOutOfRange` if `p` is above 50 or the entropy gives a temperature outside region 5: pass an entropy that fits. `ErrNoValue` if a field is not finite.
- **Example:**

  ```go
  s, err := steam.Region5Ps(1, 9.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("t = %.6f K\n", s.T)
  ```

  ```text
  t = 1597.450039 K
  ```

- **Method:** Solves the region 5 entropy equation for the temperature by bisection.

### `Region5ThermalCoefficients`

- **In plain words:** Tells you how very hot steam reacts to heat and pressure changes, when you know its pressure and temperature. It gives the expansion, the compressibility and the Joule-Thomson coefficient.
- **Call:** `func Region5ThermalCoefficients[T Float](p, t T) ([3]T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | more than 0, at most 50 |
  | `t` | `T` | K | Temperature | 1073.15 to 2273.15 |

- **Result:** `[3]T` with `[alpha, kappa, mu]`: thermal expansion (1/K), isothermal compressibility (1/MPa) and Joule-Thomson coefficient (K/MPa).
- **Errors:** `ErrInvalidInput` for NaN, infinite or not more than 0. `ErrOutOfRange` if an input is outside its limits. `ErrNoValue` if a value is not finite.
- **Example:**

  ```go
  c, err := steam.Region5ThermalCoefficients(1.0, 1500.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("alpha = %.6g 1/K, kappa = %.6g 1/MPa, mu = %.6g K/MPa\n", c[0], c[1], c[2])
  ```

  ```text
  alpha = 0.000668411 1/K, kappa = 1.00004 1/MPa, mu = 0.691736 K/MPa
  ```

- **Method:** Takes the derivatives of the IF97 region 5 equation.

### `SaturatedLiquidRegion3`

- **In plain words:** Tells you the state of liquid water at its boiling point near the critical point, when you know the temperature.
- **Call:** `func SaturatedLiquidRegion3[T Float](t T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 623.15 to 647.0 |

- **Result:** `State[T]` of the liquid on the saturation line.
- **Errors:** `ErrInvalidInput` for NaN, infinite or not more than 0. `ErrOutOfRange` if `t` is outside 623.15 to 647.0: pass a value in range. `ErrNoValue` if the search fails or a field is not finite.
- **Example:**

  ```go
  s, err := steam.SaturatedLiquidRegion3(630.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("p = %.6f MPa, rho = %.6f kg/m3\n", s.P, s.Rho)
  ```

  ```text
  p = 17.969098 MPa, rho = 544.328377 kg/m3
  ```

- **Method:** Searches the density at which the saturation pressure and the region 3 pressure agree.

### `SaturatedVaporRegion3`

- **In plain words:** Tells you the state of steam at its boiling point near the critical point, when you know the temperature.
- **Call:** `func SaturatedVaporRegion3[T Float](t T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 623.15 to 647.0 |

- **Result:** `State[T]` of the steam on the saturation line.
- **Errors:** `ErrInvalidInput` for NaN, infinite or not more than 0. `ErrOutOfRange` if `t` is outside 623.15 to 647.0: pass a value in range. `ErrNoValue` if the search fails or a field is not finite.
- **Example:**

  ```go
  s, err := steam.SaturatedVaporRegion3(630.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("p = %.6f MPa, rho = %.6f kg/m3\n", s.P, s.Rho)
  ```

  ```text
  p = 17.969098 MPa, rho = 132.894478 kg/m3
  ```

- **Method:** Searches the density at which the saturation pressure and the region 3 pressure agree, on the steam side.

### `SaturationPressure`

- **In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.
- **Call:** `func SaturationPressure[T Float](t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 273.15 to 647.096 |

- **Result:** `T`, the pressure in MPa.
- **Errors:** `ErrInvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `ErrOutOfRange` if `t` is outside 273.15 to 647.096: pass a value in range. `ErrNoValue` if the result is not finite.
- **Example:**

  ```go
  p, err := steam.SaturationPressure(373.15)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("p = %.6f MPa\n", p)
  ```

  ```text
  p = 0.101418 MPa
  ```

- **Method:** Evaluates the IF97 saturation equation.

### `SaturationTemperature`

- **In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.
- **Call:** `func SaturationTemperature[T Float](p T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | 0.000611212 to 22.064 |

- **Result:** `T`, the temperature in K.
- **Errors:** `ErrInvalidInput` if `p` is NaN, infinite or not more than 0: pass a finite number above 0. `ErrOutOfRange` if `p` is outside its limits: pass a value in range. `ErrNoValue` if the result is not finite.
- **Example:**

  ```go
  t, err := steam.SaturationTemperature(1.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("t = %.6f K\n", t)
  ```

  ```text
  t = 453.035632 K
  ```

- **Method:** Solves the IF97 saturation equation for the temperature.

### `SaturationPressureSlope`

- **In plain words:** Tells you how fast the boiling pressure rises with temperature, when you know the temperature.
- **Call:** `func SaturationPressureSlope[T Float](t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 273.15 to 647.096 |

- **Result:** `T`, the slope dp/dt in MPa/K.
- **Errors:** `ErrInvalidInput` for NaN, infinite or not more than 0. `ErrOutOfRange` if `t` is outside its limits. `ErrNoValue` if the result is not finite.
- **Example:**

  ```go
  d, err := steam.SaturationPressureSlope(373.15)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("dp/dt = %.6f MPa/K\n", d)
  ```

  ```text
  dp/dt = 0.003619 MPa/K
  ```

- **Method:** Takes the derivative of the IF97 saturation equation.

### `SaturationTemperatureSlope`

- **In plain words:** Tells you how fast the boiling temperature rises with pressure, when you know the pressure.
- **Call:** `func SaturationTemperatureSlope[T Float](p T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | 0.000611212 to 22.064 |

- **Result:** `T`, the slope dt/dp in K/MPa.
- **Errors:** `ErrInvalidInput` for NaN, infinite or not more than 0. `ErrOutOfRange` if `p` is outside its limits. `ErrNoValue` if the result is not finite.
- **Example:**

  ```go
  d, err := steam.SaturationTemperatureSlope(1.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("dt/dp = %.6f K/MPa\n", d)
  ```

  ```text
  dt/dp = 43.455390 K/MPa
  ```

- **Method:** Inverts the slope of the saturation line at the saturation temperature.

### `VaporizationEnthalpy`

- **In plain words:** Tells you how much heat turns one kilogram of boiling water into steam, when you know the temperature.
- **Call:** `func VaporizationEnthalpy[T Float](t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 273.15 to 647.096 |

- **Result:** `T`, the enthalpy difference between steam and liquid, in kJ/kg.
- **Errors:** `ErrInvalidInput` for NaN, infinite or not more than 0. `ErrOutOfRange` if `t` is outside its limits. `ErrNoValue` if the result is not finite.
- **Example:**

  ```go
  h, err := steam.VaporizationEnthalpy(373.15)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("h_fg = %.6f kJ/kg\n", h)
  ```

  ```text
  h_fg = 2256.472874 kJ/kg
  ```

- **Method:** Uses the Clapeyron relation: temperature times the slope of the saturation line times the volume change.

### `RegionOf`

- **In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.
- **Call:** `func RegionOf[T Float](p, t T) (Region, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | more than 0, at most 100 (at most 50 when `t` is above 1073.15) |
  | `t` | `T` | K | Temperature | 273.15 to 2273.15 |

- **Result:** a `Region`: `RegionOne`, `RegionTwo`, `RegionThree` or `RegionFive`. Its `String` method gives the name.
- **Errors:** `ErrInvalidInput` if an input is NaN, infinite or not more than 0. `ErrOutOfRange` if an input is outside its limits.
- **Example:**

  ```go
  r, err := steam.RegionOf(3.0, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("region = %d\n", int(r))
  ```

  ```text
  region = 1
  ```

- **Method:** Compares the point with the saturation line, the B23 boundary and the temperature limits.

### `StatePt`

- **In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.
- **Call:** `func StatePt[T Float](p, t T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | more than 0, at most 100 (at most 50 when `t` is above 1073.15) |
  | `t` | `T` | K | Temperature | 273.15 to 2273.15 |

- **Result:** `State[T]`.
- **Errors:** `ErrInvalidInput` if an input is NaN, infinite or not more than 0. `ErrOutOfRange` if an input is outside its limits, or if the point is in region 3 (`p` is named): region 3 needs the density, so use `Region3` for it.
- **Example:**

  ```go
  s, err := steam.StatePt(3.0, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("h = %.6f kJ/kg\n", s.H)
  ```

  ```text
  h = 115.331273 kJ/kg
  ```

- **Method:** Finds the zone with `RegionOf`, then calls the function of that zone.

### `StatePh`

- **In plain words:** Tells you the state of single-phase water, when you know its pressure and enthalpy. The function finds the temperature for you.
- **Call:** `func StatePh[T Float](p, h T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | more than 0, at most 100 |
  | `h` | `T` | kJ/kg | Enthalpy | finite; the point must be single-phase, outside region 3, with a temperature from 273.15 to 1073.15 K |

- **Result:** `State[T]`.
- **Errors:** `ErrInvalidInput` if `p` is not finite and above 0, or `h` is not finite. `ErrOutOfRange` if `p` is above 100, or the enthalpy is in the two-phase zone, in region 3 or outside the temperature limits: pass a single-phase enthalpy. `ErrNoValue` if a field is not finite.
- **Example:**

  ```go
  s, err := steam.StatePh(3.0, 500.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("t = %.6f K\n", s.T)
  ```

  ```text
  t = 391.791991 K
  ```

- **Method:** Inverts the enthalpy equation of the zone by bisection.

### `StatePs`

- **In plain words:** Tells you the state of single-phase water, when you know its pressure and entropy. The function finds the temperature for you.
- **Call:** `func StatePs[T Float](p, s T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | more than 0, at most 100 |
  | `s` | `T` | kJ/(kg K) | Entropy | finite; the point must be single-phase, outside region 3, with a temperature from 273.15 to 1073.15 K |

- **Result:** `State[T]`.
- **Errors:** `ErrInvalidInput` if `p` is not finite and above 0, or `s` is not finite. `ErrOutOfRange` if `p` is above 100, or the entropy is in the two-phase zone, in region 3 or outside the temperature limits: pass a single-phase entropy. `ErrNoValue` if a field is not finite.
- **Example:**

  ```go
  s, err := steam.StatePs(3, 1.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("t = %.6f K\n", s.T)
  ```

  ```text
  t = 390.811580 K
  ```

- **Method:** Inverts the entropy equation of the zone by bisection.

### `SaturatedLiquid`

- **In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.
- **Call:** `func SaturatedLiquid[T Float](t T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 273.15 to 623.15 |

- **Result:** `State[T]` of the liquid on the saturation line.
- **Errors:** `ErrInvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `ErrOutOfRange` if `t` is outside 273.15 to 623.15: pass a value in range. `ErrNoValue` if a field is not finite.
- **Example:**

  ```go
  s, err := steam.SaturatedLiquid(373.15)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("p = %.6f MPa, h = %.6f kJ/kg\n", s.P, s.H)
  ```

  ```text
  p = 0.101418 MPa, h = 419.099155 kJ/kg
  ```

- **Method:** Finds the saturation pressure, then evaluates the liquid equation at that point.

### `SaturatedVapor`

- **In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.
- **Call:** `func SaturatedVapor[T Float](t T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 273.15 to 623.15 |

- **Result:** `State[T]` of the steam on the saturation line.
- **Errors:** `ErrInvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `ErrOutOfRange` if `t` is outside 273.15 to 623.15: pass a value in range. `ErrNoValue` if a field is not finite.
- **Example:**

  ```go
  s, err := steam.SaturatedVapor(373.15)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("p = %.6f MPa, h = %.6f kJ/kg\n", s.P, s.H)
  ```

  ```text
  p = 0.101418 MPa, h = 2675.572029 kJ/kg
  ```

- **Method:** Finds the saturation pressure, then evaluates the steam equation at that point.

### `ThermalCoefficientsPt`

- **In plain words:** Tells you how liquid water or steam reacts to heat and pressure changes, when you know its pressure and temperature. It gives the expansion, the compressibility and the Joule-Thomson coefficient.
- **Call:** `func ThermalCoefficientsPt[T Float](p, t T) ([3]T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | as for `RegionOf` |
  | `t` | `T` | K | Temperature | as for `RegionOf`; the point must be in region 1, 2 or 5 |

- **Result:** `[3]T` with `[alpha, kappa, mu]`: thermal expansion (1/K), isothermal compressibility (1/MPa) and Joule-Thomson coefficient (K/MPa).
- **Errors:** `ErrInvalidInput` for NaN, infinite or not more than 0. `ErrOutOfRange` if an input is outside its limits, or if the point is in region 3 (`p` is named): the function does not work there. `ErrNoValue` if a value is not finite.
- **Example:**

  ```go
  c, err := steam.ThermalCoefficientsPt(3.0, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("alpha = %.6g 1/K, kappa = %.6g 1/MPa, mu = %.6g K/MPa\n", c[0], c[1], c[2])
  ```

  ```text
  alpha = 0.000277355 1/K, kappa = 0.000446382 1/MPa, mu = -0.220169 K/MPa
  ```

- **Method:** Takes the derivatives of the Gibbs equation of the zone.

### `QualityPh`

- **In plain words:** Tells you how much of wet steam is vapor, when you know its pressure and enthalpy. The answer is a mass fraction from 0 to 1.
- **Call:** `func QualityPh[T Float](p, h T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
  | `h` | `T` | kJ/kg | Enthalpy | finite; between the saturated liquid and the saturated vapor at `p` |

- **Result:** `T`, the vapor mass fraction, with no unit.
- **Errors:** `ErrInvalidInput` if `p` is not finite and above 0, or `h` is not finite. `ErrOutOfRange` if `p` is outside its limits, or `h` is not between the liquid and the vapor value: the water is not wet steam.
- **Example:**

  ```go
  x, err := steam.QualityPh(1.0, 1500.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("x = %.6f\n", x)
  ```

  ```text
  x = 0.366017
  ```

- **Method:** Computes (h − h_liquid) / (h_vapor − h_liquid) from the saturated states at `p`.

### `QualityPs`

- **In plain words:** Tells you how much of wet steam is vapor, when you know its pressure and entropy. The answer is a mass fraction from 0 to 1.
- **Call:** `func QualityPs[T Float](p, s T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
  | `s` | `T` | kJ/(kg K) | Entropy | finite; between the saturated liquid and the saturated vapor at `p` |

- **Result:** `T`, the vapor mass fraction, with no unit.
- **Errors:** `ErrInvalidInput` if `p` is not finite and above 0, or `s` is not finite. `ErrOutOfRange` if `p` is outside its limits, or `s` is not between the liquid and the vapor value: the water is not wet steam.
- **Example:**

  ```go
  x, err := steam.QualityPs(1.0, 4.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("x = %.6f\n", x)
  ```

  ```text
  x = 0.418655
  ```

- **Method:** Computes (s − s_liquid) / (s_vapor − s_liquid) from the saturated states at `p`.

### `WetPropertiesPx`

- **In plain words:** Tells you the volume, energy, enthalpy and entropy of wet steam, when you know its pressure and vapor fraction.
- **Call:** `func WetPropertiesPx[T Float](p, x T) ([4]T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
  | `x` | `T` | none | Vapor mass fraction | 0 to 1 |

- **Result:** `[4]T` with `[v, u, h, s]`: volume (m³/kg), energy (kJ/kg), enthalpy (kJ/kg) and entropy (kJ/(kg K)).
- **Errors:** `ErrInvalidInput` for NaN, infinite or not more than 0 in `p`, or a non-finite `x`. `ErrOutOfRange` if `p` is outside its limits or `x` is outside 0 to 1.
- **Example:**

  ```go
  w, err := steam.WetPropertiesPx(1, 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("v = %.6g m3/kg, h = %.6f kJ/kg\n", w[0], w[2])
  ```

  ```text
  v = 0.0977381 m3/kg, h = 1769.901191 kJ/kg
  ```

- **Method:** Mixes the saturated liquid and vapor values: liquid + x × (vapor − liquid).

### `SurfaceTension`

- **In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.
- **Call:** `func SurfaceTension[T Float](t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 273.15 to 647.096 |

- **Result:** `T`, the surface tension in N/m. It is zero at 647.096 K.
- **Errors:** `ErrInvalidInput` if `t` is NaN, infinite or not more than 0: pass a finite number above 0. `ErrOutOfRange` if `t` is outside its limits: pass a value in range.
- **Example:**

  ```go
  sigma, err := steam.SurfaceTension(300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("sigma = %.6f N/m\n", sigma)
  ```

  ```text
  sigma = 0.071686 N/m
  ```

- **Method:** Evaluates the IAPWS surface tension equation.

### `Viscosity`

- **In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.
- **Call:** `func Viscosity[T Float](rho, t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `T` | kg/m³ | Density | 0 or more |
  | `t` | `T` | K | Temperature | 273.15 to 1173.15 |

- **Result:** `T`, the viscosity in Pa s (the industrial form of the IAPWS release).
- **Errors:** `ErrInvalidInput` if `rho` is NaN, infinite or negative, or `t` is NaN, infinite or not more than 0. `ErrOutOfRange` if `t` is outside its limits. `ErrNoValue` if the result is not finite.
- **Example:**

  ```go
  mu, err := steam.Viscosity(1000.0, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("mu = %.9f Pa s\n", mu)
  ```

  ```text
  mu = 0.000853131 Pa s
  ```

- **Method:** Evaluates the IAPWS 2008 viscosity equation.

### `ThermalConductivityBackground`

- **In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.
- **Call:** `func ThermalConductivityBackground[T Float](rho, t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `T` | kg/m³ | Density | 0 or more |
  | `t` | `T` | K | Temperature | 273.15 to 1173.15 |

- **Result:** `T`, the thermal conductivity in W/(m K).
- **Errors:** `ErrInvalidInput` if `rho` is NaN, infinite or negative, or `t` is NaN, infinite or not more than 0. `ErrOutOfRange` if `t` is outside its limits. `ErrNoValue` if the result is not finite.
- **Example:**

  ```go
  k, err := steam.ThermalConductivityBackground(1000.0, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("k = %.6f W/(m K)\n", k)
  ```

  ```text
  k = 0.613785 W/(m K)
  ```

- **Method:** Evaluates the IAPWS conductivity equation without the critical enhancement.

### `ThermalConductivity`

- **In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.
- **Call:** `func ThermalConductivity[T Float](p, t T) (T, error)`
- **Inputs:** p in MPa; t in K. Use 273.15..1173.15 K and the IF97 pressure limits.
- **Result:** T, conductivity in W/(m K).
- **Errors:** `ErrInvalidInput` for nonfinite or nonpositive temperature/pressure (negative density); `ErrOutOfRange` outside the stated bounds; `ErrNoValue` for a nonfinite result. Inputs are checked in call order. Bounds and results round to T.
- **Example:** `v, err := steam.ThermalConductivity(20.0, 620.0)`; after checking `err`, `fmt.Printf("%.6f\n", v)` prints `0.481485`.
- **Method:** IAPWS R15-11, with critical enhancement.

### `ThermalConductivityRhoT`

- **In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).
- **Call:** `func ThermalConductivityRhoT[T Float](rho, t T) (T, error)`
- **Inputs:** rho > 0 in kg/m³; t in 623.15..863.15 K, region 3.
- **Result:** T, conductivity in W/(m K).
- **Errors:** `ErrInvalidInput` for nonfinite or nonpositive temperature/pressure (negative density); `ErrOutOfRange` outside the stated bounds; `ErrNoValue` for a nonfinite result. Inputs are checked in call order. Bounds and results round to T.
- **Example:** `v, err := steam.ThermalConductivityRhoT(222.0, 647.35)`; after checking `err`, `fmt.Printf("%.6f\n", v)` prints `0.366879`.
- **Method:** IAPWS R15-11, with critical enhancement.

### `Region2Metastable`

- **In plain words:** Tells you the state of single-phase metastable vapor below saturation.
- **Call:** `func Region2Metastable[T Float](p, t T) (State[T], error)`
- **Inputs:** p in 0.000611657..10 MPa; t in K, between the 5% equilibrium moisture line and saturation.
- **Result:** State[T]; field units match Region2.
- **Errors:** `ErrInvalidInput` for nonfinite or nonpositive temperature/pressure (negative density); `ErrOutOfRange` outside the stated bounds; `ErrNoValue` for a nonfinite result. Inputs are checked in call order. Bounds and results round to T.
- **Example:** `s, err := steam.Region2Metastable(1.0, 450.0)`; after checking `err`, `fmt.Printf("%.6f\n", s.H)` prints `2768.811151`.
- **Method:** IF97 metastable Gibbs equation; equilibrium selection is unchanged.

### `DielectricConstant`

- **In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.
- **Call:** `func DielectricConstant[T Float](t, rho T) (T, error)`
- **Inputs:** t in 238..873 K; rho in 0..1300 kg/m³.
- **Result:** T, dimensionless relative permittivity.
- **Errors:** `ErrInvalidInput` for nonfinite or nonpositive temperature/pressure (negative density); `ErrOutOfRange` outside the stated bounds; `ErrNoValue` for a nonfinite result. Inputs are checked in call order. Bounds and results round to T.
- **Example:** `v, err := steam.DielectricConstant(300.0, 55.31735*18.015268)`; after checking `err`, `fmt.Printf("%.5f\n", v)` prints `77.74735`.
- **Method:** IAPWS R8-97.

### `RefractiveIndex`

- **In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.
- **Call:** `func RefractiveIndex[T Float](t, rho, wavelength T) (T, error)`
- **Inputs:** t in 261.15..773.15 K; rho in 0..1060 kg/m³; wavelength in 0.2..1.1 µm.
- **Result:** T, dimensionless refractive index.
- **Errors:** `ErrInvalidInput` for nonfinite or nonpositive temperature/pressure (negative density); `ErrOutOfRange` outside the stated bounds; `ErrNoValue` for a nonfinite result. Inputs are checked in call order. Bounds and results round to T.
- **Example:** `v, err := steam.RefractiveIndex(273.15, 999.84, 0.589)`; after checking `err`, `fmt.Printf("%.6f\n", v)` prints `1.334343`.
- **Method:** IAPWS R9-97.

### `StatePx`

- **In plain words:** Tells you the state of wet steam, when you know its pressure and vapor fraction.
- **Call:** `func StatePx[T Float](p, x T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
  | `x` | `T` | none | Vapor mass fraction | 0 to 1 |

- **Result:** `State[T]` with `P` (MPa), `T` (K), `Rho` (kg/m³), `V` (m³/kg), `U`, `H` (kJ/kg), `S` (kJ/(kg K)), `Cp`, `Cv` (kJ/(kg K)) and `W` (m/s). A wet state has `Cp`, `Cv` and `W` as NaN.
- **Errors:** `ErrInvalidInput` if `p` or `x` is not finite. `ErrOutOfRange` if `p` or `x` is outside its limits.
- **Example:**

  ```go
  s, err := steam.StatePx(1.0, 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("t = %.4f K, h = %.6f kJ/kg\n", s.T, s.H)
  ```

  ```text
  t = 453.0356 K, h = 1769.901191 kJ/kg
  ```

- **Method:** Mixes the saturated liquid and vapor: liquid + x × (vapor − liquid). A value within 1e-12 of an end counts as that end.

### `StateTx`

- **In plain words:** Tells you the state of wet steam, when you know its temperature and vapor fraction.
- **Call:** `func StateTx[T Float](t, x T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 273.15 to 623.15 |
  | `x` | `T` | none | Vapor mass fraction | 0 to 1 |

- **Result:** `State[T]` with `P` (MPa), `T` (K), `Rho` (kg/m³), `V` (m³/kg), `U`, `H` (kJ/kg), `S` (kJ/(kg K)), `Cp`, `Cv` (kJ/(kg K)) and `W` (m/s). A wet state has `Cp`, `Cv` and `W` as NaN.
- **Errors:** `ErrInvalidInput` if `t` or `x` is not finite. `ErrOutOfRange` if `t` or `x` is outside its limits.
- **Example:**

  ```go
  s, err := steam.StateTx(373.15, 1.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("p = %.6f MPa\n", s.P)
  ```

  ```text
  p = 0.101418 MPa
  ```

- **Method:** Takes the saturation pressure at `t` and mixes the saturated liquid and vapor.

### `StateTs`

- **In plain words:** Tells you the state, when you know its temperature and entropy.
- **Call:** `func StateTs[T Float](t, s T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 273.15 to 2273.15 |
  | `s` | `T` | kJ/(kg K) | Entropy | finite |

- **Result:** `State[T]` with `P` (MPa), `T` (K), `Rho` (kg/m³), `V` (m³/kg), `U`, `H` (kJ/kg), `S` (kJ/(kg K)), `Cp`, `Cv` (kJ/(kg K)) and `W` (m/s). A wet state has `Cp`, `Cv` and `W` as NaN.
- **Errors:** `ErrInvalidInput` if `t` or `s` is not finite. `ErrOutOfRange` if `t` is outside its limits, if no state has this entropy, or if two states have it (the reason starts with `ambiguous`; liquid below 277.2 K). Region 3 is not covered.
- **Example:**

  ```go
  r, err := steam.Region2(1.0, 700.0)
  if err != nil {
  	panic(err)
  }
  s, err := steam.StateTs(r.T, r.S)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("p = %.6f MPa\n", s.P)
  ```

  ```text
  p = 1.000000 MPa
  ```

- **Method:** A wet state when `s` is between the saturated entropies at `t`. Else a scan and a Brent solve of `s(p, t) = s` for the pressure.

### `PressuresTs`

- **In plain words:** Tells you the pressures of the single-phase states that have a given temperature and entropy. Use it when `StateTs` says `ambiguous`.
- **Call:** `func PressuresTs[T Float](t, s T) (PressuresTsResult[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 273.15 to 2273.15 |
  | `s` | `T` | kJ/(kg K) | Entropy | finite |

- **Result:** `PressuresTsResult[T]` with `P1` (MPa), `P2` (MPa) and `Two`. `Two` is true when a second state exists; then `P2` is set.
- **Errors:** `ErrInvalidInput` if `t` or `s` is not finite. `ErrOutOfRange` if `t` is outside its limits, if no state has this entropy, or if three or more have it.
- **Example:**

  ```go
  c, err := steam.Region1(2.0, 275.0)
  if err != nil {
  	panic(err)
  }
  q, err := steam.PressuresTs(275.0, c.S)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("p1 = %.6f MPa, p2 = %.4f MPa, two = %v\n", q.P1, q.P2, q.Two)
  ```

  ```text
  p1 = 2.000000 MPa, p2 = 18.8866 MPa, two = true
  ```

- **Method:** The same scan as `StateTs`. Two roots are the result, not an error.

### `StateTv`

- **In plain words:** Tells you the state, when you know its temperature and specific volume.
- **Call:** `func StateTv[T Float](t, v T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 273.15 to 2273.15 |
  | `v` | `T` | m³/kg | Specific volume | finite and above 0 |

- **Result:** `State[T]` with `P` (MPa), `T` (K), `Rho` (kg/m³), `V` (m³/kg), `U`, `H` (kJ/kg), `S` (kJ/(kg K)), `Cp`, `Cv` (kJ/(kg K)) and `W` (m/s). A wet state has `Cp`, `Cv` and `W` as NaN.
- **Errors:** `ErrInvalidInput` if `t` or `v` is not finite or not above 0. `ErrOutOfRange` if `t` is outside its limits or no state has this volume. Region 3 is not covered.
- **Example:**

  ```go
  r, err := steam.Region2(1.0, 700.0)
  if err != nil {
  	panic(err)
  }
  s, err := steam.StateTv(r.T, r.V)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("p = %.6f MPa\n", s.P)
  ```

  ```text
  p = 1.000000 MPa
  ```

- **Method:** A wet state when `v` is between the saturated volumes at `t`. Else a scan and a Brent solve for the pressure.

### `StateTrho`

- **In plain words:** Tells you the state, when you know its temperature and density.
- **Call:** `func StateTrho[T Float](t, rho T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 273.15 to 2273.15 |
  | `rho` | `T` | kg/m³ | Density | finite and above 0 |

- **Result:** `State[T]` with `P` (MPa), `T` (K), `Rho` (kg/m³), `V` (m³/kg), `U`, `H` (kJ/kg), `S` (kJ/(kg K)), `Cp`, `Cv` (kJ/(kg K)) and `W` (m/s). A wet state has `Cp`, `Cv` and `W` as NaN.
- **Errors:** `ErrInvalidInput` if `t` or `rho` is not finite or not above 0. Else as `StateTv`.
- **Example:**

  ```go
  r, err := steam.Region2(1.0, 700.0)
  if err != nil {
  	panic(err)
  }
  s, err := steam.StateTrho(r.T, r.Rho)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("p = %.6f MPa\n", s.P)
  ```

  ```text
  p = 1.000000 MPa
  ```

- **Method:** Calls `StateTv` with `v = 1/rho`.

### `StatePv`

- **In plain words:** Tells you the state, when you know its pressure and specific volume.
- **Call:** `func StatePv[T Float](p, v T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | above 0 and at most 100 |
  | `v` | `T` | m³/kg | Specific volume | finite and above 0 |

- **Result:** `State[T]` with `P` (MPa), `T` (K), `Rho` (kg/m³), `V` (m³/kg), `U`, `H` (kJ/kg), `S` (kJ/(kg K)), `Cp`, `Cv` (kJ/(kg K)) and `W` (m/s). A wet state has `Cp`, `Cv` and `W` as NaN.
- **Errors:** `ErrInvalidInput` if `p` or `v` is not finite or not above 0. `ErrOutOfRange` if `p` is above 100 MPa, if no state has this volume, or if two do (`ambiguous`, near 4 °C). Region 3 is not covered.
- **Example:**

  ```go
  r, err := steam.Region2(1.0, 700.0)
  if err != nil {
  	panic(err)
  }
  s, err := steam.StatePv(r.P, r.V)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("t = %.6f K\n", s.T)
  ```

  ```text
  t = 700.000000 K
  ```

- **Method:** A wet state when `v` is between the saturated volumes at `p`. Else a scan of the temperature (0.5 K steps) and a Brent solve.

### `StateHs`

- **In plain words:** Tells you the state, when you know its enthalpy and entropy. Use it for a turbine or a compressor.
- **Call:** `func StateHs[T Float](h, s T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `h` | `T` | kJ/kg | Enthalpy | finite |
  | `s` | `T` | kJ/(kg K) | Entropy | finite |

- **Result:** `State[T]` with `P` (MPa), `T` (K), `Rho` (kg/m³), `V` (m³/kg), `U`, `H` (kJ/kg), `S` (kJ/(kg K)), `Cp`, `Cv` (kJ/(kg K)) and `W` (m/s). A wet state has `Cp`, `Cv` and `W` as NaN.
- **Errors:** `ErrInvalidInput` if `h` or `s` is not finite. `ErrOutOfRange` if no state in the supported regions has this pair (region 3 is not covered).
- **Example:**

  ```go
  r, err := steam.Region2(1.0, 700.0)
  if err != nil {
  	panic(err)
  }
  s, err := steam.StateHs(r.H, r.S)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("p = %.6f MPa\n", s.P)
  ```

  ```text
  p = 1.000000 MPa
  ```

- **Method:** Finds the pressure on the line of constant entropy where the enthalpy matches (48 grid points and one Brent solve).

### `StateFrom`

- **In plain words:** Tells you the state, when you give two known properties by their `Property` value, in either order.
- **Call:** `func StateFrom[T Float](input1 Property, value1 T, input2 Property, value2 T) (State[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `input1, input2` | `Property` | none | The two known properties, in either order | one of the supported pairs |
  | `value1, value2` | `T` | unit of the property | The two values | as the state function of the pair |

- **Result:** `State[T]` with `P` (MPa), `T` (K), `Rho` (kg/m³), `V` (m³/kg), `U`, `H` (kJ/kg), `S` (kJ/(kg K)), `Cp`, `Cv` (kJ/(kg K)) and `W` (m/s). A wet state has `Cp`, `Cv` and `W` as NaN.
- **Errors:** `ErrInvalidInput` named `input` for a pair that is not supported. Else the error of the function of the pair.
- **Example:**

  ```go
  r, err := steam.Region2(1.0, 700.0)
  if err != nil {
  	panic(err)
  }
  s, err := steam.StateFrom(steam.PropEnthalpy, r.H, steam.PropEntropy, r.S)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("t = %.6f K\n", s.T)
  ```

  ```text
  t = 700.000000 K
  ```

- **Method:** Pairs: (P, T), (P, H), (P, S), (P, Q), (T, Q), (T, S), (T, V), (T, D), (P, V) and (H, S). It calls `StatePt`, `StatePh`, `StatePs`, `StatePx`, `StateTx`, `StateTs`, `StateTv`, `StateTrho`, `StatePv` or `StateHs`.

### `PropertyOf`

- **In plain words:** Tells you one property of water, when you know two other properties.
- **Call:** `func PropertyOf[T Float](output, input1 Property, value1 T, input2 Property, value2 T) (float64, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `output` | `Property` | none | Property to return | a `Prop…` constant |
  | `input1, input2` | `Property` | none | The two known properties, in either order | one of the supported pairs |
  | `value1, value2` | `T` | unit of the property | The two values | as the state function of the pair |

- **Result:** `float64`: temperature K, pressure MPa, enthalpy and energy kJ/kg, entropy, `Cp` and `Cv` kJ/(kg K), volume m³/kg, density kg/m³, speed of sound m/s, quality and Prandtl number with no unit, viscosity Pa s, conductivity W/(m K), surface tension N/m.
- **Errors:** `ErrInvalidInput` for a pair that is not supported. `ErrNoValue` for the quality of a single-phase state, and for viscosity, conductivity and Prandtl number of wet steam. Else the error of the state function.
- **Example:**

  ```go
  d, err := steam.PropertyOf(steam.PropDensity, steam.PropPressure, 10.0, steam.PropTemperature, 700.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("rho = %.6f kg/m3\n", d)
  ```

  ```text
  rho = 35.350700 kg/m3
  ```

- **Method:** Builds the state with `StateFrom`, then reads the field. Values are IAPWS-IF97, not IAPWS-95 as in CoolProp.

### `PropertyText`

- **In plain words:** Tells you one property of water by name, when you know two other properties by name. Names are not case sensitive.
- **Call:** `func PropertyText[T Float](output, input1 string, value1 T, input2 string, value2 T) (float64, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `output` | `string` | none | Name of the result | a full name or a letter |
  | `input1, input2` | `string` | none | Names of the known properties | a full name or a letter |
  | `value1, value2` | `T` | unit of the property | The two values | as `PropertyOf` |

- **Result:** `float64`, as `PropertyOf`.
- **Errors:** `ErrInvalidInput` named `output`, `input1` or `input2` for an unknown name (the reason lists the valid names). Else as `PropertyOf`.
- **Example:**

  ```go
  d, err := steam.PropertyText("D", "P", 10.0, "T", 700.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("rho = %.6f kg/m3\n", d)
  ```

  ```text
  rho = 35.350700 kg/m3
  ```

- **Method:** Names: temperature, pressure, enthalpy, entropy, volume, density, internal_energy, cp, cv, speed_of_sound, quality, viscosity, thermal_conductivity, surface_tension, prandtl; letters T, P, H, S, D, U, Q, C, O, A, V, L, I.

### `IonizationPkw`

- **In plain words:** Tells you the ionization constant of water as pKw, when you know temperature and density.
- **Call:** `func IonizationPkw[T Float](t, rho T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 273.15 to 1273.15 |
  | `rho` | `T` | kg/m³ | Density | 0 to 1690 |

- **Result:** `T`, pKw with no unit.
- **Errors:** `ErrInvalidInput` if `t` or `rho` is not finite. `ErrOutOfRange` if one is outside its limits.
- **Example:**

  ```go
  k, err := steam.IonizationPkw(300.0, 1000.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("pKw = %.6f\n", k)
  ```

  ```text
  pKw = 13.906672
  ```

- **Method:** IAPWS R11-24. Computes pKw from the temperature and the density of water.

### `IonizationPkwPt`

- **In plain words:** Tells you pKw of water, when you know pressure and temperature.
- **Call:** `func IonizationPkwPt[T Float](p, t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | above 0 and at most 1000 |
  | `t` | `T` | K | Temperature | 273.15 to 1273.15 |

- **Result:** `T`, pKw with no unit.
- **Errors:** `ErrInvalidInput` if `p` or `t` is not finite. `ErrOutOfRange` if one is outside its limits, or `StatePt` has no state there (region 3).
- **Example:**

  ```go
  k, err := steam.IonizationPkwPt(10.0, 400.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("pKw = %.6f\n", k)
  ```

  ```text
  pKw = 11.850010
  ```

- **Method:** Takes the density from `StatePt`, then as `IonizationPkw`.

### `IonizationPkwSaturatedLiquid`

- **In plain words:** Tells you pKw of saturated liquid water, when you know the temperature.
- **Call:** `func IonizationPkwSaturatedLiquid[T Float](t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | Temperature | 273.15 to 647.096 |

- **Result:** `T`, pKw with no unit.
- **Errors:** `ErrInvalidInput` if `t` is not finite. `ErrOutOfRange` if `t` is outside its limits.
- **Example:**

  ```go
  k, err := steam.IonizationPkwSaturatedLiquid(300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("pKw = %.6f\n", k)
  ```

  ```text
  pKw = 13.933993
  ```

- **Method:** Takes the density from `SaturatedLiquid`, then as `IonizationPkw`.

### `NeutralPh`

- **In plain words:** Tells you the pH of neutral water, when you know pressure and temperature.
- **Call:** `func NeutralPh[T Float](p, t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | MPa | Pressure | above 0 and at most 1000 |
  | `t` | `T` | K | Temperature | 273.15 to 1273.15 |

- **Result:** `T`, pH with no unit.
- **Errors:** As `IonizationPkwPt`.
- **Example:**

  ```go
  h, err := steam.NeutralPh(10.0, 400.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("pH = %.6f\n", h)
  ```

  ```text
  pH = 5.925005
  ```

- **Method:** pKw / 2.

## Errors

Each function returns a value and an `error`. The error is `nil` when the call works.

- Test the kind with `errors.Is` and one of `steam.ErrInvalidInput`, `steam.ErrOutOfRange` or `steam.ErrNoValue`. It works for wrapped errors too.
- Read the details with `errors.As` and a pointer to `*steam.InvalidInputError`, `*steam.OutOfRangeError` or `*steam.NoValueError`.
- `InvalidInputError` and `OutOfRangeError` have the fields `Name` (the argument) and `Reason` (the rule that failed). `NoValueError` has the field `Reason` only.
- The text of the error is `invalid input {name}: {reason}`, `out of range {name}: {reason}` or `no value: {reason}`.
- Invalid input means NaN, infinity or a pressure or temperature that is not more than 0. The transport functions accept a density of 0. A function checks its arguments in order.

## Number types

- Each function accepts `float32`, `float64` and named types with these underlying types (the constraint `Float`). All arguments of one call have one type. An untyped float constant such as `300.0` selects `float64`. An integer constant such as `300` does not compile: write `300.0`.
- For `float32` input, the function returns `float32`. The package calculates in `float64` and rounds the result. Example: `steam.Region1(float32(3), float32(300))` returns `State[float32]`.
- `State[T]` has these fields: `P` pressure (MPa), `T` temperature (K), `Rho` density (kg/m³), `V` volume (m³/kg), `U` energy (kJ/kg), `H` enthalpy (kJ/kg), `S` entropy (kJ/(kg K)), `Cp` and `Cv` heat capacities (kJ/(kg K)), `W` speed of sound (m/s).
- `Region` is `RegionOne`, `RegionTwo`, `RegionThree` or `RegionFive`.
- `steam.Version` is the version of the Rust crate that the package follows.

## Accuracy

The Go results can differ from the Rust results in the last bits. They are not bit-identical, because Go does not use the same math routines. The tests compare every result with the Rust result for many test points, and each result stays within the tolerance of its test row. The test points do not cover every possible input, so the tests do not prove a bound for all inputs. The measured error of each function is in the [validation report](https://github.com/ricemath/ricemath-steam/blob/main/docs/validation-report.json).

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: b23_pressure_batch, b23_temperature_batch, saturation_pressure_batch, saturation_temperature_batch, batch_kernel


The five additions above use native Go code. The optional cgo package has the older C API and does not expose them.

## Release notes

Newest first. The Go package uses the version of the Rust crate. Version 0 makes no stability promise.

- **Unreleased:** Plain-language pages with a description of every function.
- **0.1.1 (2026-12-13):** The Go package is in this repository. Version 0.1.2 is on proxy.golang.org, so `go get ricemath.com/steam@v0.1.2` works. Build 0.1.1 from a checkout.
- **0.1.0 (2026-12-08):** First release of the Rust crate. The Go package follows its functions.

The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-steam/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-steam/issues).

## Technical notes

- The package is a port of the Rust crate of this repository to pure Go. The Go functions follow the steps of the Rust code.
- Each release is a git tag of the form `go/vX.Y.Z`.
- Products that feed a sum are written with an explicit conversion, so that no processor fuses a multiply and an add.
- More notes: [docs/go.md](https://github.com/ricemath/ricemath-steam/blob/main/docs/go.md) and [pkg.go.dev](https://pkg.go.dev/ricemath.com/steam).
- The package `ricemath.com/steam/cgo` calls the Rust library through the C library. It needs cgo.
- Licence files: [LICENSE-MIT](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
