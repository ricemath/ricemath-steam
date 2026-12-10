# steam

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/steam.svg)](https://pkg.go.dev/ricemath.com/steam)

This package calculates water and steam properties with the IAPWS-IF97 equations, and viscosity, thermal conductivity and surface tension. It is a port of the Rust crate of this repository to pure Go.

## Install

```sh
go get ricemath.com/steam@latest
```

Use the Go version of the `go` line of go.mod (Go 1.24 or later). The package needs no cgo and no other module.

## Example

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

## Functions

| Function or type | Purpose |
|---|---|
| `B23Pressure`, `B23Temperature` | Region 2 and 3 boundary |
| `Region1`, `Region2`, `Region3`, `Region3Pt`, `Region5` | State in one region |
| `Region5Ph`, `Region5Ps`, `Region5ThermalCoefficients` | Region 5 inverse states and coefficients |
| `SaturatedLiquidRegion3`, `SaturatedVaporRegion3` | Saturated states in region 3 |
| `SaturationPressure`, `SaturationTemperature` | Saturation line |
| `SaturationPressureSlope`, `SaturationTemperatureSlope` | Slope of the saturation line |
| `VaporizationEnthalpy` | Enthalpy of vaporization |
| `RegionOf` | Region of a point |
| `StatePt`, `StatePh`, `StatePs` | State from pressure and temperature, enthalpy or entropy |
| `SaturatedLiquid`, `SaturatedVapor` | Saturated states from temperature |
| `ThermalCoefficientsPt` | Expansion, compressibility and Joule-Thomson coefficients |
| `QualityPh`, `QualityPs`, `WetPropertiesPx` | Wet steam |
| `SurfaceTension`, `Viscosity`, `ThermalConductivityBackground` | Transport properties |
| `State`, `Region`, `Float` | Types |

## Errors

Each function returns a value and an `error`. Use `errors.Is` with `ErrInvalidInput`, `ErrOutOfRange` or `ErrNoValue`. Use `errors.As` with `*InvalidInputError`, `*OutOfRangeError` or `*NoValueError` to read the name and the reason.

## Accuracy

Go results can differ from Rust results in the last bits. They are not bit-identical. The tests hold every replayed result within the tolerance of each fixture row. Fixture coverage is not a bound for every possible input.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version 0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/steam
- https://github.com/ricemath/ricemath-steam/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
