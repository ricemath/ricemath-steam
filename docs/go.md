# Go library

`go/` ports every public Rust function to pure Go package `steam`, using only the standard library.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, float types, state, errors and fixture helpers | Done |
| 2 | B23 boundary | Done |
| 3 | Regions 1 and 2 and background conductivity | Done |
| 4 | Region 3, density solve and saturated region 3 states | Done |
| 5 | Saturation pressure, temperature, slopes and vaporization enthalpy | Done |
| 6 | Region 5, selection, inverse states and wet properties | Done |
| 7 | Surface tension and viscosity; complete function map | Done |
| 8 | This document and checked examples | Done |
| 9 | cgo package | Done |

## Use

Use Go 1.24 or newer. The module path is `github.com/ricemath/ricemath-steam-rust/go`; its package name is `steam`. Nothing is published.
Use a clone and a local replacement in your application's `go.mod`:

```go
module example.com/water
go 1.24
require github.com/ricemath/ricemath-steam-rust/go v0.0.0
replace github.com/ricemath/ricemath-steam-rust/go => /path/to/ricemath-steam-rust/go
```

Import `"github.com/ricemath/ricemath-steam-rust/go"`. Calls return a value and an `error`; check the error before using the value.

## API

Numeric functions accept `float32`, `float64` and named types through `Float` (`~float32 | ~float64`).
Arguments share one type; untyped floating constants select `float64`. For example, `steam.Region1(float32(3), float32(300))`
returns `State[float32]`. Bounds round to the input type. `Version` identifies the Rust crate version ported.

| Rust function | Go function | Inputs | Result |
|---|---|---|---|
| `b23_pressure` | `B23Pressure` | t | p |
| `b23_temperature` | `B23Temperature` | p | t |
| `region1` | `Region1` | p, t | State |
| `region2` | `Region2` | p, t | State |
| `region3` | `Region3` | rho, t | State |
| `region3_pt` | `Region3Pt` | p, t | State |
| `saturated_liquid_region3` | `SaturatedLiquidRegion3` | t | State |
| `saturated_vapor_region3` | `SaturatedVaporRegion3` | t | State |
| `region5` | `Region5` | p, t | State |
| `region5_ph` | `Region5Ph` | p, h | State |
| `region5_ps` | `Region5Ps` | p, s | State |
| `region5_thermal_coefficients` | `Region5ThermalCoefficients` | p, t | [alpha, kappa, mu] |
| `saturation_pressure` | `SaturationPressure` | t | p |
| `saturation_temperature` | `SaturationTemperature` | p | t |
| `saturation_pressure_slope` | `SaturationPressureSlope` | t | dp/dt, MPa/K |
| `saturation_temperature_slope` | `SaturationTemperatureSlope` | p | dt/dp, K/MPa |
| `vaporization_enthalpy` | `VaporizationEnthalpy` | t | h difference |
| `region_of` | `RegionOf` | p, t | Region |
| `state_pt` | `StatePt` | p, t | State |
| `state_ph` | `StatePh` | p, h | State |
| `state_ps` | `StatePs` | p, s | State |
| `saturated_liquid` | `SaturatedLiquid` | t | State |
| `saturated_vapor` | `SaturatedVapor` | t | State |
| `thermal_coefficients_pt` | `ThermalCoefficientsPt` | p, t | [alpha, kappa, mu] |
| `quality_ph` | `QualityPh` | p, h | x |
| `quality_ps` | `QualityPs` | p, s | x |
| `wet_properties_px` | `WetPropertiesPx` | p, x | [v, u, h, s] |
| `surface_tension` | `SurfaceTension` | t | N/m |
| `viscosity` | `Viscosity` | rho, t | Pa s |
| `thermal_conductivity_background` | `ThermalConductivityBackground` | rho, t | W/(m K) |

| Rust type or variant | Go name |
|---|---|
| `Float` | `Float` |
| `State<T>` | `State[T]` |
| `Region` | `Region` |
| `Region::One`, `Region::Two`, `Region::Three`, `Region::Five` | `RegionOne`, `RegionTwo`, `RegionThree`, `RegionFive` |
| `Error` | `error` with one of the concrete pointer types below |
| `Error::InvalidInput` | `*InvalidInputError`, sentinel `ErrInvalidInput` |
| `Error::OutOfRange` | `*OutOfRangeError`, sentinel `ErrOutOfRange` |
| `Error::NoValue` | `*NoValueError`, sentinel `ErrNoValue` |

State fields and function arguments use IF97 units (MPa and kJ):

| Go field | Rust field / input symbol | Meaning | Unit |
|---|---|---|---|
| P | p | Pressure | MPa |
| T | t | Temperature | K |
| Rho | rho | Density | kg/m³ |
| V | v | Specific volume | m³/kg |
| U | u | Specific internal energy | kJ/kg |
| H | h | Specific enthalpy | kJ/kg |
| S | s | Specific entropy | kJ/(kg K) |
| Cp | cp | Isobaric heat capacity | kJ/(kg K) |
| Cv | cv | Isochoric heat capacity | kJ/(kg K) |
| W | w | Speed of sound | m/s |

Quality x is a unitless vapor mass fraction from 0 to 1. Thermal coefficient arrays give expansion alpha (1/K), isothermal compressibility
kappa (1/MPa), and Joule-Thomson coefficient mu (K/MPa), in that order.

## Errors

Use `errors.Is` with `steam.ErrInvalidInput`, `steam.ErrOutOfRange` or `steam.ErrNoValue`, including for wrapped errors.
Use `errors.As` with `var detail *steam.InvalidInputError`, `*steam.OutOfRangeError` or `*steam.NoValueError`.
The first two types hold `Name` and `Reason`; `NoValueError` holds `Reason` only. Checks follow argument order.
Invalid input includes NaN, infinity and nonpositive pressure or temperature; transport density may be zero.
Inverse enthalpy and entropy require finiteness. Out-of-range arguments give `ErrOutOfRange`; nonfinite results give `ErrNoValue`.

The concrete error texts equal Rust `Display` (substitute the stored name and reason):

```text
invalid input {name}: {reason}
out of range {name}: {reason}
no value: {reason}
```

## Results and bits

Go functions follow the steps of the Rust code. Go's `math` transcendental functions do not use Rust's `libm` algorithms. Go also computes
`float32` calls in `float64` and rounds their results. Go results can therefore differ from Rust results in the last bits; they are not
bit-identical. The Go tests hold every replayed result within each fixture row's tolerance, using the same bounds as the Rust tests. Fixture
coverage is not a bound for every possible input.

Products that feed a sum are written `T(x*y) + z`, with an explicit conversion to the calculation type (normally `float64`). This forces
rounding of the product so no architecture fuses the multiply and add into an FMA.

## Tests

From the clone, run `cd go && go test -race ./...`. Replays use `tests/fixtures/values.tsv` and `values_f32.tsv`, plus paired files in
`tests/data/` named `region3_pt.tsv`, `saturation_region3.tsv`, `saturation_slope.tsv`, `region5_inverse.tsv`, `region5_coefficients.tsv`,
`state_ph.tsv`, `thermal_coefficients.tsv` and `wet_steam.tsv`. Each paired file has a `_f32.tsv` version. The fixtures are generated; never
edit their numbers.

The Go steps of `tools/gate.sh` run the following from `go/`, with offline module lookup:

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

Formatting commands must print nothing. `golangci-lint` uses `go/.golangci.yml`. The gate skips optional tools that are absent; without a C
compiler it runs plain tests and benchmarks with `CGO_ENABLED=0` because the race detector needs a C compiler. It cross builds with
`CGO_ENABLED=0` for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x, then runs `go vet` for linux/s390x:

```sh
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

Run the full project check from the repository root with `nice -n 10 tools/gate.sh`. Its final line must be `GATE GREEN`.

## Example

Import `errors`, `fmt`, `math` and `"github.com/ricemath/ricemath-steam-rust/go"` (package `steam`). `go/example_test.go` checks five
examples with fixed output and 10 significant digits. These inputs are the first good B23 row and first saturation error row in
`values.tsv`. `TestDocsGoHoldsTheExample` checks the shown code and output; `TestDocsGoNamesEveryFunction` checks all 30 mapped names.

```go
p, err := steam.B23Pressure(623.15)
if err != nil {
	panic(err)
}
fmt.Printf("B23 pressure: %.10g MPa\n", p)
```

```go
_, err := steam.SaturationPressure(math.NaN())
fmt.Printf("Invalid input: %t\n", errors.Is(err, steam.ErrInvalidInput))
var detail *steam.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("Argument: %s; reason: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("Error: %v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
B23 pressure: 16.52916425 MPa
Invalid input: true
Argument: t; reason: must be finite and greater than 0
Error: invalid input t: must be finite and greater than 0
```

## cgo package

The optional package `github.com/ricemath/ricemath-steam-rust/go/cgo` (package `steamcgo`) returns the Rust results through the C library.
Build the static library before building or testing this package, from the repository root:

```sh
cargo build --release -p ricemath-steam-capi
```

Enable cgo and provide a C compiler. The package links `target/release/libricemath_steam_capi.a` with `dl`, `pthread` and `m`.
Its 15 numeric functions cover the C header's scalar, state and region results. Float64 calls have the names in the API table;
float32 calls add `F32`, for example `steamcgo.Region1F32(p, t)`. They return `steam.State[float32]` or `steam.State[float64]`,
`steam.Region`, and the same concrete steam errors. Each call has its own output and error detail record, including concurrent calls.
The package documentation lists the 15 Rust functions that have no C entry point and remain available only in pure Go.
With `CGO_ENABLED=0`, only the package documentation is built; cross builds do not link the native library.

One benchmark run used Go's benchmark loop for 100 ms per function on an Intel(R) Xeon(R) CPU @ 2.80GHz.
Inputs came from the first good row of each function in `tests/fixtures/values.tsv`:

| Benchmark | ns/op |
|---|---:|
| SurfaceTensionGo | 76.81 |
| SurfaceTensionCgo | 403.8 |
| B23PressureGo | 9.223 |
| B23PressureCgo | 200.9 |

Reproduce from `go/` with `go test -run '^$' -bench . -benchtime 100ms ./cgo/`.
These measurements include the C boundary and wrapper costs; timings vary between runs.
Choose pure Go by default for the complete API, simple builds and cross compilation.
Choose cgo when the functions exposed by the C library must return the Rust results, accepting native build requirements and call overhead.
The agreement tests replay both precision fixtures: 5,181 of 5,204 successful float64 rows and all 5,161 successful float32 rows had equal bits.
All results met the oracle and cross-package agreement bounds; these counts describe fixture rows, not every possible input.
