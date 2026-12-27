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

Use Go 1.24 or newer. The module path is `ricemath.com/steam`; its package name is `steam`.
Install it from the module proxy:

```sh
go get ricemath.com/steam@latest
```

See [go/README.md](../go/README.md) for the install steps and an example.

Import `"ricemath.com/steam"`. Calls return a value and an `error`; check the error before using the value.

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
| `state_px` | `StatePx` | p, x | State |
| `state_tx` | `StateTx` | t, x | State |
| `state_ts` | `StateTs` | t, s | State |
| `pressures_ts` | `PressuresTs` | t, s | PressuresTsResult (P1, P2, Two) |
| `state_tv` | `StateTv` | t, v | State |
| `state_trho` | `StateTrho` | t, rho | State |
| `state_pv` | `StatePv` | p, v | State |
| `state_hs` | `StateHs` | h, s | State |
| `state_from` | `StateFrom` | two `Property` values and two numbers | State |
| `property` | `PropertyOf` | output, two `Property` values and two numbers | float64 |
| `property_text` | `PropertyText` | output name, two names and two numbers | float64 |
| `ionization_pkw` | `IonizationPkw` | t, rho | pKw |
| `ionization_pkw_pt` | `IonizationPkwPt` | p, t | pKw |
| `ionization_pkw_saturated_liquid` | `IonizationPkwSaturatedLiquid` | t | pKw |
| `neutral_ph` | `NeutralPh` | p, t | pH |
| `saturated_liquid` | `SaturatedLiquid` | t | State |
| `saturated_vapor` | `SaturatedVapor` | t | State |
| `thermal_coefficients_pt` | `ThermalCoefficientsPt` | p, t | [alpha, kappa, mu] |
| `quality_ph` | `QualityPh` | p, h | x |
| `quality_ps` | `QualityPs` | p, s | x |
| `wet_properties_px` | `WetPropertiesPx` | p, x | [v, u, h, s] |
| `surface_tension` | `SurfaceTension` | t | N/m |
| `viscosity` | `Viscosity` | rho, t | Pa s |
| `thermal_conductivity` | `ThermalConductivity` | p, t | W/(m K) |
| `thermal_conductivity_rho_t` | `ThermalConductivityRhoT` | rho, t | W/(m K) |
| `region2_metastable` | `Region2Metastable` | p, t | State |
| `dielectric_constant` | `DielectricConstant` | t, rho | dimensionless |
| `refractive_index` | `RefractiveIndex` | t, rho, wavelength | dimensionless |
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

### States from more input pairs, property by name, ionization constant

These functions are native Go ports of the Rust code (no cgo). The pair functions, such as `StateHs(h, s)`, give a `State`; a wet state has `Cp`, `Cv` and `W` as NaN. `PressuresTs` gives both pressures in a `PressuresTsResult` when two states have one entropy. `PropertyText("D", "P", 10.0, "T", 700.0)` gives the density as a `float64`. Units, limits, errors and examples whose output the tests check are in `go/README.md`. Region 3 is not covered. The errors follow the common rules below.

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

Import `errors`, `fmt`, `math` and `"ricemath.com/steam"` (package `steam`). `go/example_test.go` checks five
examples with fixed output and 10 significant digits. These inputs are the first good B23 row and first saturation error row in
`values.tsv`. `TestDocsGoHoldsTheExample` checks the shown code and output; `TestDocsGoNamesEveryFunction` checks all 35 mapped names.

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

## Uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md) says when to use this, what `std_dev` means and how a warning looks.

The plain calls above do not change: same signatures, same results, same errors. The uncertain calls are separate functions with the
suffix `U`. They take `steam.Measured` values (a value and a standard deviation) and return `steam.Uncertain` with the propagated
standard deviation. `go/example_u_test.go` checks this example; the plain and uncertain calls give the same value.

```go
p, err := steam.B23Pressure(623.15)
if err != nil {
	panic(err)
}
t, err := steam.NewMeasured(623.15, 0.5)
if err != nil {
	panic(err)
}
u, err := steam.B23PressureU(t)
if err != nil {
	panic(err)
}
fmt.Printf("plain: %.10g MPa\n", p)
fmt.Printf("uncertain: %.10g MPa, std_dev %.4g MPa\n", u.Value, u.StdDev)
```

```text
plain: 16.52916425 MPa
uncertain: 16.52916425 MPa, std_dev 0.05158 MPa
```

### Uncertain forms of all functions

Each function of the C uncertainty header has a `U` form and a `Propagate` form in `go/`; the test `tests/go_uncertain_coverage.rs` and the gate check this. This example calls `ThermalConductivity` plain and with an uncertainty (`go/example_u_conductivity_test.go` checks it):

```go
k, err := steam.ThermalConductivity(10.0, 600.0)
if err != nil {
	panic(err)
}
p, err := steam.NewMeasured(10.0, 0.1)
if err != nil {
	panic(err)
}
t, err := steam.NewMeasured(600.0, 1.0)
if err != nil {
	panic(err)
}
u, err := steam.ThermalConductivityU(p, t)
if err != nil {
	panic(err)
}
fmt.Printf("plain: %.6g\n", k)
fmt.Printf("uncertain: %.6g, std_dev %.3g\n", u.Value, u.StdDev)
```

```text
plain: 0.0722471
uncertain: 0.0722471, std_dev 0.000594
```

`tests/data/uncertain_reference.tsv` holds mpmath reference values and gradients. `TestUncertainReferenceReplay` replays every row that
has a Go function at relative tolerance 1e-9, for the value and each gradient component. The original table is read; there is no copy.

## cgo package

Import `ricemath.com/steam/cgo` (package `steamcgo`) for Rust results through the C library. First run `cargo build --release -p ricemath-steam-capi` from the repository root. Enable cgo and provide a C compiler; the package links `target/release/libricemath_steam_capi.a` with `dl`, `pthread` and `m`. Its 15 numeric functions return scalars, `steam.State`, or `steam.Region`, and the same concrete steam errors. Float64 calls use the API table names; float32 calls add `F32`. Each concurrent call owns its output and error detail. Package documentation lists functions without C entry points. With `CGO_ENABLED=0`, only documentation is built. One 100 ms benchmark run on Intel(R) Xeon(R) CPU @ 2.80GHz used each function's first good `values.tsv` row: Reproduce from `go/`: `go test -run '^$' -bench . -benchtime 100ms ./cgo/`. Times include wrapper costs and vary. Choose pure Go by default for its complete API and simple cross builds; choose cgo when exposed functions must return Rust results. Agreement replay found equal bits for 5,181/5,204 successful float64 rows and 5,161/5,161 float32 rows; all met both bounds.

| Benchmark | ns/op |
|---|---:|
| SurfaceTensionGo | 102.2 |
| SurfaceTensionCgo | 463.9 |
| B23PressureGo | 10.73 |
| B23PressureCgo | 462.2 |


The [Go function reference](../go/README.md#thermalconductivity) gives calls, ranges, errors and checked examples for the additions. The optional cgo package retains its existing C API.

### Bulk call for a whole column

`steamcgo.Bulk(name, columns...)` runs one of the 45 functions of the bulk table on a whole column with
one call into the C library (`rm_steam_call_batch`). Inputs are `[]float64`; an input of length 1 is used
for every row. It returns `BulkResult` with `Outputs` (one `[]float64` for each result) and `Status`
(one code for each row: 0, 1 invalid_input, 2 out_of_range, 3 no_value). A bad row has NaN results.
The function `Bulk` does not change.

`steamcgo.BulkStats(name, opts, columns...)` is the second function: the same call with a
`steamcgo.StatsOptions` value (`Summary`, `Limits`, `Histogram`, `Groups`, `NoValues`, `Column`,
`FirstRow`). It returns `BulkStatsResult`, which has the fields of `BulkResult` and `Stats` with the named
fields `Summary`, `Limits`, `Histogram` and `Groups`. The library calculates the statistics in the same
call; nothing is calculated in Go. `steamcgo.StatsMerge(a, b)` joins the statistics of two parts of equal
shape. See [docs/guide/bulk-data.md](guide/bulk-data.md). The pure Go package has no bulk call.
