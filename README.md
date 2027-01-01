# ricemath-steam

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that point. Engineers use it for boilers, turbines, pipes and heating plants. Scientists use it for models and checks. For example, you ask what water is like at 3 MPa and 300 K. The library says the water is liquid and gives its density and its energy. The library uses the standard equations of IAPWS (the International Association for the Properties of Water and Steam).

- It supports `no_std`.
- It allocates nothing.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- It accepts `f32` and `f64`.
- It gives the same bits on every platform, because all transcendental math uses `libm`.

## Install

Run this command in your project:

```sh
cargo add ricemath-steam
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-steam = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.
The crate is on crates.io.
It works on every platform that Rust supports, because it has no native code.
Import the items from the crate root, for example `use ricemath_steam::{Error, state_pt};`.

This page is for Rust. The other languages are in the Languages line at the top:

- Python: `pip install pyrmathsteam` (PyPI).
- JavaScript and TypeScript: `npm install @ricemath/steam` (npm, Node 22 or later).
- Go: `go get ricemath.com/steam@v0.1.2` (proxy.golang.org). To build it from a checkout instead, see [the Go page](https://github.com/ricemath/ricemath-steam/blob/main/docs/go.md).
- Perl: `cpanm Math::RiceMath::Steam` (CPAN). See [the Perl page](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) for the C library and the install steps.
- C, MATLAB and Octave, and Excel: build them from a checkout using the install steps on their pages.

Worked examples from daily steam work are on [the examples page](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/examples.md).

## Quick start

Put each program in a function that returns `Result<(), Error>`.
The first program gets a result:

```rust
use ricemath_steam::{
    Error, Region, region_of, saturation_temperature, state_pt,
};
let water = state_pt(3.0_f64, 300.0)?; // MPa, K
let steam = state_pt(1.0_f64, 500.0)?;
let boiling = saturation_temperature(1.0_f64)?; // K
assert_eq!(region_of(water.p, water.t)?, Region::One);
assert_eq!(region_of(steam.p, steam.t)?, Region::Two);
assert!(water.h > water.u); // kJ/kg
assert!(steam.rho < water.rho); // kg/m³
assert!(boiling < steam.t);
println!("water h = {:.3} kJ/kg", water.h);
println!("water rho = {:.3} kg/m³", water.rho);
println!("boiling point at 1 MPa: {:.3} K", boiling);
Ok::<(), Error>(())
```

It prints:

```text
water h = 115.331 kJ/kg
water rho = 997.853 kg/m³
boiling point at 1 MPa: 453.036 K
```

The second program shows an error:

```rust
use ricemath_steam::{Error, state_pt};
// The pressure is negative, so the call fails.
if let Err(error) = state_pt(-1.0_f64, 300.0) {
    println!("error: {error}");
}
// A valid call works. Use `?` to pass an error to the caller.
let state = state_pt(3.0_f64, 300.0)?; // MPa, K
println!("h = {:.3} kJ/kg", state.h);
Ok::<(), Error>(())
```

It prints:

```text
error: invalid input p: must be finite and greater than 0
h = 115.331 kJ/kg
```

## Functions

Each function at the crate root returns `Result<…, Error>`.
Each function accepts `f32` and `f64` through the trait `Float`.
The units follow IF97: MPa and kJ, not Pa and J.
This index links to the section of each function.

| Function | Returns | Inputs (units) |
|---|---|---|
| [`region1`](#region1) | `State` | `p` (MPa), `t` (K) |
| [`region2`](#region2) | `State` | `p` (MPa), `t` (K) |
| [`region3`](#region3) | `State` | `rho` (kg/m³), `t` (K) |
| [`region5`](#region5) | `State` | `p` (MPa), `t` (K) |
| [`region_of`](#region_of) | `Region` | `p` (MPa), `t` (K) |
| [`state_pt`](#state_pt) | `State` | `p` (MPa), `t` (K) |
| [`saturated_liquid`](#saturated_liquid) | `State` | `t` (K) |
| [`saturated_vapor`](#saturated_vapor) | `State` | `t` (K) |
| [`saturation_pressure`](#saturation_pressure) | The pressure in MPa | `t` (K) |
| [`saturation_temperature`](#saturation_temperature) | The temperature in K | `p` (MPa) |
| [`b23_pressure`](#b23_pressure) | The pressure in MPa | `t` (K) |
| [`b23_temperature`](#b23_temperature) | The temperature in K | `p` (MPa) |
| [`viscosity`](#viscosity) | The viscosity in Pa s | `rho` (kg/m³), `t` (K) |
| [`thermal_conductivity_background`](#thermal_conductivity_background) | The thermal conductivity in W/(m K) | `rho` (kg/m³), `t` (K) |
| [`thermal_conductivity`](#thermal_conductivity) | Full conductivity in W/(m K) | `p` (MPa), `t` (K) |
| [`thermal_conductivity_rho_t`](#thermal_conductivity_rho_t) | Full conductivity in region 3, W/(m K) | `rho` (kg/m³), `t` (K) |
| [`surface_tension`](#surface_tension) | The surface tension in N/m | `t` (K) |

The guides explain how to pick a function:

- [Guide index and “Which function do I need?” map](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/index.md)
- [Water and steam states from pressure and temperature](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/water-steam-state-from-pressure-temperature.md)
- [Saturation pressure, boiling temperature and saturated states](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/saturation-pressure-and-boiling-temperature.md)
- [Dense water states from density and temperature](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/water-state-from-density-temperature.md)
- [An IF97 region and the B23 boundary](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/if97-region-and-b23-boundary.md)
- [Water viscosity, thermal conductivity and surface tension](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/water-viscosity-conductivity-surface-tension.md)

### `region1`

- **In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.
- **Call:**

  ```rust,ignore
  pub fn region1<T: Float>(p: T, t: T) -> Result<State<T>, Error>
  ```

- **Inputs:**

  - `p` (`T` (`f32` or `f64`), unit MPa): Pressure. Limits: more than 0, at most 100.
  - `t` (`T` (`f32` or `f64`), unit K): Temperature. Limits: 273.15 to 623.15.

- **Result:** A `State<T>`. 

  Each field has type `T`:

  | Field | Unit | Meaning |
  |---|---|---|
  | `p` | MPa | pressure |
  | `t` | K | temperature |
  | `rho` | kg/m³ | density |
  | `v` | m³/kg | specific volume |
  | `u` | kJ/kg | specific internal energy |
  | `h` | kJ/kg | specific enthalpy |
  | `s` | kJ/(kg K) | specific entropy |
  | `cp` | kJ/(kg K) | heat capacity at fixed pressure |
  | `cv` | kJ/(kg K) | heat capacity at fixed volume |
  | `w` | m/s | speed of sound |
- **Errors:**

  - `InvalidInput { name, reason }`: `p` or `t` is NaN, infinite or not more than 0. Give a finite number above 0.
  - `OutOfRange { name, reason }`: `p` or `t` is a valid number but outside the limits in the table. Give a value inside the limits.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, region1};
  let water = region1(3.0_f64, 300.0)?; // MPa, K
  println!("h = {:.3} kJ/kg", water.h);
  println!("rho = {:.3} kg/m³", water.rho);
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  h = 115.331 kJ/kg
  rho = 997.853 kg/m³
  ```

- **Method:** Evaluates the IF97 region 1 equation and its derivatives.

### `region2`

- **In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.
- **Call:**

  ```rust,ignore
  pub fn region2<T: Float>(p: T, t: T) -> Result<State<T>, Error>
  ```

- **Inputs:**

  - `p` (`T` (`f32` or `f64`), unit MPa): Pressure. Limits: more than 0, at most 100.
  - `t` (`T` (`f32` or `f64`), unit K): Temperature. Limits: 273.15 to 1073.15.

- **Result:** A `State<T>`. 

  The fields are the same as for `region1`.
- **Errors:**

  - `InvalidInput { name, reason }`: `p` or `t` is NaN, infinite or not more than 0. Give a finite number above 0.
  - `OutOfRange { name, reason }`: `p` or `t` is a valid number but outside the limits in the table. Give a value inside the limits.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, region2};
  let steam = region2(1.0_f64, 500.0)?; // MPa, K
  println!("h = {:.3} kJ/kg", steam.h);
  println!("w = {:.3} m/s", steam.w);
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  h = 2891.277 kJ/kg
  w = 535.667 m/s
  ```

- **Method:** Evaluates the IF97 region 2 equation and its derivatives.

### `region2_metastable`

**In plain words:** Tells you the state of single-phase metastable vapor below saturation.

**Call:** `region2_metastable(p, t)`; for example `ricemath_steam::region2_metastable(1.0_f64, 450.0)`.

**Inputs:** Pressure in MPa from 0.000611657 to 10; temperature in K between the 5% equilibrium moisture line and saturation, inclusive. Both float types compute in f64 and round once.

**Result:** A `State` with the same fields and units as `region2`.

**Errors:** `InvalidInput` for nonpositive or nonfinite inputs, `OutOfRange` outside the pressure or temperature domain, `NoValue` for a nonfinite result. The first bad argument is reported.

**Example:** The call above gives enthalpy approximately 2768.81115 kJ/kg. Automatic equilibrium selection remains available through `state_pt`.

**Method:** IAPWS R7-97(2012), section 6.2, equations (18) and (19), with the ideal coefficients adjusted as specified in table 10. [Function details](#region2_metastable).

### `region3`

- **In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.
- **Call:**

  ```rust,ignore
  pub fn region3<T: Float>(rho: T, t: T) -> Result<State<T>, Error>
  ```

- **Inputs:**

  - `rho` (`T` (`f32` or `f64`), unit kg/m³): Density. Limits: more than 0.
  - `t` (`T` (`f32` or `f64`), unit K): Temperature. Limits: 623.15 to 863.15.

- **Result:** A `State<T>`. Its `p` is the pressure that the equation gives.

  The fields are the same as for `region1`.
- **Errors:**

  - `InvalidInput { name, reason }`: `rho` or `t` is NaN, infinite or not more than 0. Give a finite number above 0.
  - `OutOfRange { name, reason }`: `rho` or `t` is a valid number but outside the limits in the table. Give a value inside the limits.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, region3};
  let dense = region3(500.0_f64, 650.0)?; // kg/m³, K
  println!("p = {:.3} MPa", dense.p);
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  p = 25.584 MPa
  ```

- **Method:** Evaluates the IF97 region 3 equation and its derivatives.

### `region5`

- **In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.
- **Call:**

  ```rust,ignore
  pub fn region5<T: Float>(p: T, t: T) -> Result<State<T>, Error>
  ```

- **Inputs:**

  - `p` (`T` (`f32` or `f64`), unit MPa): Pressure. Limits: more than 0, at most 50.
  - `t` (`T` (`f32` or `f64`), unit K): Temperature. Limits: 1073.15 to 2273.15.

- **Result:** A `State<T>`. 

  The fields are the same as for `region1`.
- **Errors:**

  - `InvalidInput { name, reason }`: `p` or `t` is NaN, infinite or not more than 0. Give a finite number above 0.
  - `OutOfRange { name, reason }`: `p` or `t` is a valid number but outside the limits in the table. Give a value inside the limits.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, region5};
  let hot = region5(0.5_f64, 1500.0)?; // MPa, K
  println!("h = {:.3} kJ/kg", hot.h);
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  h = 5219.769 kJ/kg
  ```

- **Method:** Evaluates the IF97 region 5 equation and its derivatives.

### `region_of`

- **In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.
- **Call:**

  ```rust,ignore
  pub fn region_of<T: Float>(p: T, t: T) -> Result<Region, Error>
  ```

- **Inputs:**

  - `p` (`T` (`f32` or `f64`), unit MPa): Pressure. Limits: more than 0, at most 100 (at most 50 when `t` is above 1073.15).
  - `t` (`T` (`f32` or `f64`), unit K): Temperature. Limits: 273.15 to 2273.15.

- **Result:** A `Region`, which has no unit.

  The enum `Region` has four variants:

  - `One`: liquid water (IF97 region 1).
  - `Two`: steam (IF97 region 2).
  - `Three`: dense water near the critical point (IF97 region 3).
  - `Five`: very hot steam (IF97 region 5).
- **Errors:**

  - `InvalidInput { name, reason }`: `p` or `t` is NaN, infinite or not more than 0. Give a finite number above 0.
  - `OutOfRange { name, reason }`: `p` or `t` is a valid number but outside the limits in the table. Give a value inside the limits.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, region_of};
  let zone = region_of(3.0_f64, 300.0)?; // MPa, K
  println!("{zone:?}");
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  One
  ```

- **Method:** Compares the point with the saturation line, the B23 boundary and the temperature limits.

### `state_pt`

- **In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.
- **Call:**

  ```rust,ignore
  pub fn state_pt<T: Float>(p: T, t: T) -> Result<State<T>, Error>
  ```

- **Inputs:**

  - `p` (`T` (`f32` or `f64`), unit MPa): Pressure. Limits: more than 0, at most 100 (at most 50 when `t` is above 1073.15).
  - `t` (`T` (`f32` or `f64`), unit K): Temperature. Limits: 273.15 to 2273.15.

- **Result:** A `State<T>`. 

  The fields are the same as for `region1`.
- **Errors:**

  - `InvalidInput { name, reason }`: `p` or `t` is NaN, infinite or not more than 0. Give a finite number above 0.
  - `OutOfRange { name, reason }`: `p` or `t` is a valid number but outside the limits in the table. Give a value inside the limits.
  - In region 3 the function gives `OutOfRange` on `p`. Call `region3` with density and temperature instead.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, state_pt};
  let steam = state_pt(1.0_f64, 500.0)?; // MPa, K
  println!("rho = {:.4} kg/m³", steam.rho);
  println!("h = {:.3} kJ/kg", steam.h);
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  rho = 4.5325 kg/m³
  h = 2891.277 kJ/kg
  ```

- **Method:** Finds the zone with `region_of`, then calls the function of that zone.

### `saturated_liquid`

- **In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.
- **Call:**

  ```rust,ignore
  pub fn saturated_liquid<T: Float>(t: T) -> Result<State<T>, Error>
  ```

- **Inputs:**

  - `t` (`T` (`f32` or `f64`), unit K): Temperature. Limits: 273.15 to 623.15.

- **Result:** A `State<T>`. It is on the saturation line.

  The fields are the same as for `region1`.
- **Errors:**

  - `InvalidInput { name, reason }`: `t` is NaN, infinite or not more than 0. Give a finite number above 0.
  - `OutOfRange { name, reason }`: `t` is a valid number but outside the limits in the table. Give a value inside the limits.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, saturated_liquid};
  let edge = saturated_liquid(373.15_f64)?; // K
  println!("p = {:.5} MPa", edge.p);
  println!("h = {:.2} kJ/kg", edge.h);
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  p = 0.10142 MPa
  h = 419.10 kJ/kg
  ```

- **Method:** Finds the saturation pressure, then evaluates the liquid equation at that point.

### `saturated_vapor`

- **In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.
- **Call:**

  ```rust,ignore
  pub fn saturated_vapor<T: Float>(t: T) -> Result<State<T>, Error>
  ```

- **Inputs:**

  - `t` (`T` (`f32` or `f64`), unit K): Temperature. Limits: 273.15 to 623.15.

- **Result:** A `State<T>`. It is on the saturation line.

  The fields are the same as for `region1`.
- **Errors:**

  - `InvalidInput { name, reason }`: `t` is NaN, infinite or not more than 0. Give a finite number above 0.
  - `OutOfRange { name, reason }`: `t` is a valid number but outside the limits in the table. Give a value inside the limits.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, saturated_vapor};
  let edge = saturated_vapor(373.15_f64)?; // K
  println!("p = {:.5} MPa", edge.p);
  println!("h = {:.2} kJ/kg", edge.h);
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  p = 0.10142 MPa
  h = 2675.57 kJ/kg
  ```

- **Method:** Finds the saturation pressure, then evaluates the steam equation at that point.

### `saturation_pressure`

- **In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.
- **Call:**

  ```rust,ignore
  pub fn saturation_pressure<T: Float>(t: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `t` (`T` (`f32` or `f64`), unit K): Temperature. Limits: 273.15 to 647.096.

- **Result:** The pressure in MPa (type `T`).
- **Errors:**

  - `InvalidInput { name, reason }`: `t` is NaN, infinite or not more than 0. Give a finite number above 0.
  - `OutOfRange { name, reason }`: `t` is a valid number but outside the limits in the table. Give a value inside the limits.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, saturation_pressure};
  let p = saturation_pressure(373.15_f64)?; // K
  println!("p = {:.5} MPa", p);
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  p = 0.10142 MPa
  ```

- **Method:** Evaluates the IF97 saturation equation.

### `saturation_temperature`

- **In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.
- **Call:**

  ```rust,ignore
  pub fn saturation_temperature<T: Float>(p: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `p` (`T` (`f32` or `f64`), unit MPa): Pressure. Limits: 0.000611212 to 22.064.

- **Result:** The temperature in K (type `T`).
- **Errors:**

  - `InvalidInput { name, reason }`: `p` is NaN, infinite or not more than 0. Give a finite number above 0.
  - `OutOfRange { name, reason }`: `p` is a valid number but outside the limits in the table. Give a value inside the limits.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, saturation_temperature};
  let t = saturation_temperature(0.101_325_f64)?; // MPa
  println!("t = {:.3} K", t);
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  t = 373.124 K
  ```

- **Method:** Solves the IF97 saturation equation for the temperature.

### `b23_pressure`

- **In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.
- **Call:**

  ```rust,ignore
  pub fn b23_pressure<T: Float>(t: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `t` (`T` (`f32` or `f64`), unit K): Temperature. Limits: 623.15 to 863.15.

- **Result:** The pressure in MPa (type `T`).
- **Errors:**

  - `InvalidInput { name, reason }`: `t` is NaN, infinite or not more than 0. Give a finite number above 0.
  - `OutOfRange { name, reason }`: `t` is a valid number but outside the limits in the table. Give a value inside the limits.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, b23_pressure};
  let p = b23_pressure(650.0_f64)?; // K
  println!("p = {:.4} MPa", p);
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  p = 20.0339 MPa
  ```

- **Method:** Evaluates the IF97 B23 equation.

### `b23_temperature`

- **In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.
- **Call:**

  ```rust,ignore
  pub fn b23_temperature<T: Float>(p: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `p` (`T` (`f32` or `f64`), unit MPa): Pressure. Limits: 16.5291643 to 100.

- **Result:** The temperature in K (type `T`).
- **Errors:**

  - `InvalidInput { name, reason }`: `p` is NaN, infinite or not more than 0. Give a finite number above 0.
  - `OutOfRange { name, reason }`: `p` is a valid number but outside the limits in the table. Give a value inside the limits.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, b23_temperature};
  let t = b23_temperature(25.0_f64)?; // MPa
  println!("t = {:.3} K", t);
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  t = 676.810 K
  ```

- **Method:** Evaluates the inverse of the IF97 B23 equation.

### `viscosity`

- **In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.
- **Call:**

  ```rust,ignore
  pub fn viscosity<T: Float>(rho: T, t: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `rho` (`T` (`f32` or `f64`), unit kg/m³): Density. Limits: 0 or more.
  - `t` (`T` (`f32` or `f64`), unit K): Temperature. Limits: 273.15 to 1173.15.

- **Result:** The viscosity in Pa s (type `T`). It is the industrial form of the IAPWS release.
- **Errors:**

  - `InvalidInput { name, reason }`: `rho` is NaN, infinite or negative, or `t` is NaN, infinite or not more than 0. Give finite numbers: `rho` of 0 or more and `t` more than 0.
  - `OutOfRange { name, reason }`: `rho` or `t` is a valid number but outside the limits in the table. Give a value inside the limits.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, viscosity};
  let mu = viscosity(1000.0_f64, 300.0)?; // kg/m³, K
  println!("mu = {:.6e} Pa s", mu);
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  mu = 8.531315e-4 Pa s
  ```

- **Method:** Evaluates the IAPWS 2008 viscosity equation.

### `thermal_conductivity_background`

- **In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.
- **Call:**

  ```rust,ignore
  pub fn thermal_conductivity_background<T: Float>(
      rho: T,
      t: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `rho` (`T` (`f32` or `f64`), unit kg/m³): Density. Limits: 0 or more.
  - `t` (`T` (`f32` or `f64`), unit K): Temperature. Limits: 273.15 to 1173.15.

- **Result:** The thermal conductivity in W/(m K) (type `T`). It has no critical enhancement, so the true value is larger near the critical point.
- **Errors:**

  - `InvalidInput { name, reason }`: `rho` is NaN, infinite or negative, or `t` is NaN, infinite or not more than 0. Give finite numbers: `rho` of 0 or more and `t` more than 0.
  - `OutOfRange { name, reason }`: `rho` or `t` is a valid number but outside the limits in the table. Give a value inside the limits.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, thermal_conductivity_background};
  let k =
      thermal_conductivity_background(1000.0_f64, 300.0)?; // kg/m³, K
  println!("k = {:.5} W/(m K)", k);
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  k = 0.61378 W/(m K)
  ```

- **Method:** Evaluates the IAPWS conductivity equation without the critical enhancement.

### `thermal_conductivity`

**In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.

**Call:** `thermal_conductivity(20.0_f64, 620.0)`

**Inputs:**
- `p`: pressure in MPa, more than 0 (up to 100 MPa below 1073.15 K, 50 MPa above)
- `t`: temperature in K, from 273.15 to 1173.15

**Result:** The thermal conductivity in W/(m K). Example: 20 MPa and 620 K give 0.481485 W/(m K).

**Errors:** `p` or `t` is NaN, infinite or not more than 0, a value is outside its range, or the result is not finite.

**Example:** `thermal_conductivity(20.0_f64, 620.0)` gives approximately 0.481485 W/(m K).

**Method:** Evaluates the IAPWS R15-11 industrial equation with the critical enhancement.

### `thermal_conductivity_rho_t`

**In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).

**Call:** `thermal_conductivity_rho_t(222.0_f64, 647.35)`

**Inputs:**
- `rho`: density in kg/m³, more than 0
- `t`: temperature in K, within region 3

**Result:** The thermal conductivity in W/(m K). Example: 222 kg/m³ and 647.35 K give 0.366879 W/(m K).

**Errors:** `rho` is NaN, infinite or not more than 0, the state is outside region 3, or the result is not finite.

**Example:** `thermal_conductivity_rho_t(222.0_f64, 647.35)` gives approximately 0.366879 W/(m K).

**Method:** Evaluates the IAPWS R15-11 industrial equation with the critical enhancement.

### `surface_tension`

- **In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.
- **Call:**

  ```rust,ignore
  pub fn surface_tension<T: Float>(t: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `t` (`T` (`f32` or `f64`), unit K): Temperature. Limits: 273.15 to 647.096.

- **Result:** The surface tension in N/m (type `T`). It is zero at 647.096 K.
- **Errors:**

  - `InvalidInput { name, reason }`: `t` is NaN, infinite or not more than 0. Give a finite number above 0.
  - `OutOfRange { name, reason }`: `t` is a valid number but outside the limits in the table. Give a value inside the limits.
  - `NoValue { reason }`: the result is not a finite number in the output type. Try `f64`, or move the point away from the limit.

- **Example:**

  ```rust
  use ricemath_steam::{Error, surface_tension};
  let sigma = surface_tension(300.0_f64)?; // K
  println!("sigma = {:.6} N/m", sigma);
  Ok::<(), Error>(())
  ```

  This prints:

  ```text
  sigma = 0.071686 N/m
  ```

- **Method:** Evaluates the IAPWS surface tension equation.

### Extra functions

The crate has 15 extra functions. It has 30 public functions in all.
Call an extra function by its module path, for example `ricemath_steam::select::state_ph`.
Each one takes and gives the same types as the functions above.

- `region3_pt`: returns `State`; inputs `p` (MPa), `t` (K). Module `region3`.
- `saturated_liquid_region3`, `saturated_vapor_region3`: returns Saturated `State` above 623.15 K; inputs `t` (K). Module `region3`.
- `saturation_pressure_slope`: returns dp/dT (MPa/K); inputs `t` (K). Module `region4`.
- `saturation_temperature_slope`: returns dT/dp (K/MPa); inputs `p` (MPa). Module `region4`.
- `vaporization_enthalpy`: returns kJ/kg; inputs `t` (K). Module `region4`.
- `region5_thermal_coefficients`: returns expansion (1/K), compressibility (1/MPa), Joule–Thomson (K/MPa); inputs `p` (MPa), `t` (K). Module `region5`.
- `region5_ph`, `region5_ps`: returns `State`; inputs `p` (MPa), `h` (kJ/kg) or `s` (kJ/(kg K)). Module `region5`.
- `state_ph`, `state_ps`: returns `State`; inputs `p` (MPa), `h` (kJ/kg) or `s` (kJ/(kg K)). Module `select`.
- `thermal_coefficients_pt`: returns expansion (1/K), compressibility (1/MPa), Joule–Thomson (K/MPa); inputs `p` (MPa), `t` (K). Module `select`.
- `quality_ph`, `quality_ps`: returns vapor quality (unitless, 0 to 1); inputs `p` (MPa), `h` (kJ/kg) or `s` (kJ/(kg K)). Module `select`.
- `wet_properties_px`: returns `v` (m³/kg), `u`, `h` (kJ/kg), `s` (kJ/(kg K)); inputs `p` (MPa), `x` (unitless). Module `select`.

`state_ph`, `state_ps`, `region5_ph` and `region5_ps` solve the forward equations by bisection.
They are not the IF97 backward equations.
`saturated_liquid` and `saturated_vapor` stop at 623.15 K.
`saturated_liquid_region3` and `saturated_vapor_region3` cover 623.15 K to the critical temperature.

## Electrical and optical properties

[dielectric_constant](#dielectric_constant) | [refractive_index](#refractive_index)

### `dielectric_constant`

**In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.

**Call:** `ricemath_steam::dielectric_constant(300.0_f64, 55.317_35 * 18.015_268)` gives about 77.74735.

**Inputs:** Temperature `t` in K, from 238 to 873, and mass density `rho` in kg/m³, from 0 to 1300. The density limit is a crate bound; the IAPWS release states a pressure limit of 1000 MPa. Density and temperature alone do not check that pressure limit.

**Result:** The static dielectric constant (relative permittivity), without units. At zero density it is 1.

**Errors:** an input is NaN or infinite, `t` is not positive, or `rho` is negative (`InvalidInput`); an input is outside the stated bounds (`OutOfRange`); or the result is not finite (`NoValue`). Input errors name `t` or `rho`, checked in that order.

**Method:** Evaluates the IAPWS R8-97 correlation factor and dielectric equation. Both `f32` and `f64` inputs are evaluated in `f64` and rounded once to the input type. It supports `no_std` and allocates nothing.

**Example:** Use the call above with a density in kg/m³ and a temperature in K.

**Density:** Pass density directly. `state_pt(p, t)?.rho` supplies IF97 density where that function is valid. The release uses IAPWS-95 density, so using IF97 density changes the result slightly.

### `refractive_index`

**In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.

**Call:** `ricemath_steam::refractive_index(273.15_f64, 999.84, 0.589)` gives about 1.334344.

**Inputs:** Temperature `t` in K, from 261.15 to 773.15; mass density `rho` in kg/m³, from 0 to 1060; and vacuum wavelength `wavelength` in micrometres, from 0.2 to 1.1.

**Result:** The refractive index relative to vacuum, without units. At zero density it is 1.

**Errors:** an input is NaN or infinite, `t` or `wavelength` is not positive, or `rho` is negative (`InvalidInput`); an input is outside the stated bounds (`OutOfRange`); or the result is not finite (`NoValue`). Input errors name `t`, `rho` or `wavelength`, checked in that order.

**Method:** Evaluates the IAPWS R9-97 Lorentz-Lorenz equation. Both `f32` and `f64` inputs are evaluated in `f64` and rounded once to the input type. It supports `no_std` and allocates nothing.

**Example:** Use the call above with a density in kg/m³ and a temperature in K.

**Density:** Pass density directly. `state_pt(p, t)?.rho` supplies IF97 density where that function is valid. The release uses IAPWS-95 density, so using IF97 density changes the result slightly.

## Errors

[`Error`](https://github.com/ricemath/ricemath-steam/blob/main/src/error.rs) is non-exhaustive. Functions check the arguments in signature order.

- `InvalidInput { name, reason }`: an input is NaN, infinity or not positive. Transport density can be zero. A negative density is invalid. Give a finite number.
- `OutOfRange { name, reason }`: a finite, valid argument is outside the bounds of the equation. `state_pt` also returns this on `p` in region 3. In that case, use `region3` with density and temperature.
- `NoValue { reason }`: a result is not finite in the output type. An example is the speed of sound of an unstable state.

The direct region equations check their numeric limits.
They do not check every physical region boundary.
For transport functions, you must make sure that the density and temperature pair is physically valid.
Viscosity uses the industrial form.
Background conductivity omits the critical enhancement.
Thus the true conductivity is larger near the critical point.

## Number types

Use `3.0_f64` or `3.0_f32` to select the type.
All arguments of one call have that type.
Both types calculate in `f64` and round the results at the end.
Range bounds round to the input type.
Thus the crate accepts an `f32` that equals the `f32` form of a bound.

Each function `name` takes `f64`. The function `name_f32` takes `f32` and rounds the result one time. The function `name_u` takes measured numbers, each with its standard deviation. The function `name_ratio` takes integers and exact ratios, given as a pair such as `(3, 2)` for 1.5.

The result of `name_ratio` is exact only when the list gives the function a formula. Otherwise it is rounded one time to `f64`. A 64-bit integer that `f64` cannot hold, such as `9_007_199_254_740_993`, is an error: its conversion to `f64` gives no value.

Example of the `f64` form: `saturation_temperature(1.0_f64)` gives 453.03563239146666 K.

Example of the `f32` form: `saturation_temperature(1.0_f32)` gives 453.03564 K. A function that is generic over the float type takes `f32` directly, so it has no separate `_f32` name.

Example of the ratio form: `saturation_temperature_ratio((3, 2))` gives 471.4452428824144 K for 1.5 MPa.

The file `docs/number-forms.tsv` has the list of the forms of each function.

## Numbers with an uncertainty

You can skip this section. The plain calls above do not change. If an input is a measured number with a standard deviation, call the `_u` form of the same function. Give each input as one `Measured`, in the order of the plain call.

The `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` types are shared by the ricemath libraries (they come from `ricemath_core::measured`), so a measured value of one library goes into a `_u` function of another with no conversion. `Measured::from_fraction` makes an input with no uncertainty from an exact `Fraction`.

```rust,noplayground
use ricemath_steam::select::{state_pt, state_pt_u};
use ricemath_steam::uncertain::{Measured, UncertainError};
let plain = state_pt(10.0_f64, 500.0)?; // MPa, K
let p = Measured::new(10.0_f64, 0.1)?; // value, std_dev
let t = Measured::new(500.0, 1.0)?;
let measured = state_pt_u(p, t)?;
if let Ok(rho) = measured.rho {
    println!("plain rho = {:.6} kg/m³", plain.rho);
    println!("rho = {:.6} +/- {:.6} kg/m³", rho.value, rho.std_dev);
}
Ok::<(), UncertainError>(())
```

It prints:

```text
plain rho = 838.033574 kg/m³
rho = 838.033574 +/- 1.312901 kg/m³
```

The value is the same as the plain value. A warning `near_limit` comes with the result when an input is within 2 standard deviations of its range. See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md).

The Rust crate has two dependencies: `libm` for elementary functions, and `ricemath-core` for shared numeric types, uncertainty propagation and bulk statistics.

## Accuracy

The authors compared the crate with a separate high-precision calculation.
[The validation report](https://github.com/ricemath/ricemath-steam/blob/main/docs/validation-report.json) records the property results for each type, with the number of error cases.
The report counts each field separately, not each unique input point.
Some documented functions are not in the report. `tests/validation_report_coverage.rs` lists them with a reason.

- The first comparison uses a 60-digit calculation made with mpmath.
- The second comparison checks that calculation again at 100 digits, with separate derivatives or root solves.
- The third comparison checks the printed IAPWS verification values: 97 checks for `f64` and 65 for `f32`.
- Rust tests also check monotonicity, thermodynamic identities and round trips.

The `worst` value in the report is |result − reference| / (epsilon × scale).
It is not a relative error. Epsilon is the rounding step of the type.
The report gives the largest value for each function and each type.
These measurements cover the test points, not all inputs.
Region 3 near the critical point is ill-conditioned.

Not measured by the report:

- The 15 extra functions have no value in the report. These are `region3_pt`, `saturated_liquid_region3`, `saturated_vapor_region3`, `saturation_pressure_slope`, `saturation_temperature_slope`, `vaporization_enthalpy`, `region5_thermal_coefficients`, `region5_ph`, `region5_ps`, `state_ph`, `state_ps`, `thermal_coefficients_pt`, `quality_ph`, `quality_ps` and `wet_properties_px`.
- Fresh points, round trips and identities in `tests/sverif.rs` check these functions.
- The report does not measure inputs between the test points, or speed.

## Sources

The crate uses these methods and sources:

- IAPWS-IF97 (release R7-97(2012)): the equations for regions 1, 2, 3, 4 and 5 and the B23 boundary.
- IAPWS release R12-08: the industrial viscosity.
- IAPWS release R15-11: the background thermal conductivity.
- IAPWS release R1-76(2014): the surface tension.

The authors wrote the Rust code new from these equations. They did not copy code of another steam library.
Nobody read the release documents while writing the crate. The authors recalled the coefficients and checked them against each other and against the printed verification values.
[PROVENANCE.md](https://github.com/ricemath/ricemath-steam/blob/main/PROVENANCE.md) has the details and the table of citations.
The [NOTICE](https://github.com/ricemath/ricemath-steam/blob/main/NOTICE) also records mpmath and numpy (BSD-3-Clause), which the test generator uses, and `libm` (MIT OR Apache-2.0), the Rust dependency.

## More forms with a standard deviation

The remaining measured-input forms are in `uncertain_rest`. Their units and ranges
are those of the corresponding plain functions; state results give marginal standard
deviations, with unavailable fields for undefined wet properties.

| Forms | Result |
|---|---|
| `property_u`, `property_text_u` | Selected property and its standard deviation (selected units) |
| `ionization_pkw_u`, `ionization_pkw_pt_u`, `ionization_pkw_saturated_liquid_u`, `neutral_ph_u` | Dimensionless value and standard deviation |
| `state_from_u`, `state_px_u`, `state_tx_u`, `state_ts_u`, `state_tv_u`, `state_trho_u`, `state_pv_u`, `state_hs_u` | `select::UncertainState`, in the plain state's units |

Precision: first-order independent-input propagation with checked f64 numerical slopes;
the nominal values retain the plain result bits. See [the method](https://github.com/ricemath/ricemath-steam/blob/main/docs/methods/uncertain_rest.md).

## Bulk call for a whole column

`ricemath_steam::bulk::call_batch` runs one of 45 functions on a whole column of rows with one
call. An input of length 1 is used for every row. A bad row gives NaN and a status code; the other
rows are good. Each value has the same bits as the plain call. The call is also in C
(`rm_steam_call_batch`) and in Python (`call_batch` and `call_array`), R (`steam_bulk`), MATLAB (`ricemath_steam_bulk`), Fortran (`steam_bulk`), Go (`steamcgo.Bulk`, package `ricemath.com/steam/cgo`) JavaScript (`bulk` of the loaded wasm module), Java (`Steam.bulk`) and C# (`Steam.Bulk`). Ada, Perl, COBOL and Excel do not have it yet. See the guide
[docs/guide/bulk-data.md](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/bulk-data.md) and the numbers in
[docs/benchmarks.md](https://github.com/ricemath/ricemath-steam/blob/main/docs/benchmarks.md).

Bulk statistics (`call_batch_stats`; in Go `steamcgo.BulkStats` with `StatsOptions`, in Java `Steam.bulkStats` with `BulkStatistics.Options`; in Python `summary=True`, `limits`, `histogram`, `groups`, `values=False`, `first_row`) give the count, mean, deviation, smallest and largest value of the results in the same pass, with no result array if you want none. They describe the results of the formula, not the uncertainty of the inputs; a failed row is counted and left out; a percentile from a histogram is a range between two bin edges. See [docs/guide/bulk-data.md](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/bulk-data.md).

## Rust batch functions

[b23_pressure_batch](#b23_pressure_batch) | [b23_temperature_batch](#b23_temperature_batch) | [saturation_pressure_batch](#saturation_pressure_batch) | [saturation_temperature_batch](#saturation_temperature_batch) | [batch_kernel](#batch_kernel)

Pass equally sized input and output slices. Empty slices are valid. Each output has the scalar bits or error. A length error leaves all outputs unchanged. Both float types use `f64` arithmetic, with at most 64 stack lanes and no allocation.

### Feature `simd`

Turn on the feature `simd` to use vector kernels (AVX2 on x86-64, NEON on ARM64):

```text
cargo build --features simd
```

The feature is off by default. Without it the build has no unsafe code. The feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only. The batch functions pick the kernel at run time. `batch_kernel()` names it.
Results do not change. Each lane has the same bits as the scalar function. The vector kernel can be slower than the scalar kernel.
See [docs/benchmarks.md](https://github.com/ricemath/ricemath-steam/blob/main/docs/benchmarks.md) for the measured times.

### `b23_pressure_batch`

**In plain words:** Gives boundary pressures for a list of temperatures.

**Call:** `b23_pressure_batch<T: Float>(input: &[T], output: &mut [Result<T, Error>]) -> Result<(), BatchError>` **Inputs:** Temperatures from 623.15 to 863.15 K; output pressures in MPa.

**Result:** One scalar `Result` per lane. **Errors:** `BatchError::LengthMismatch { input, output }`. **Method:** Calls the scalar function under the slice rules above.

**Example:** `let mut out = [Ok(0.0_f64)]; ricemath_steam::b23_pressure_batch(&[700.0], &mut out)?;`

### `b23_temperature_batch`

**In plain words:** Gives boundary temperatures for a list of pressures.

**Call:** `b23_temperature_batch<T: Float>(input: &[T], output: &mut [Result<T, Error>]) -> Result<(), BatchError>` **Inputs:** Pressures from 16.5291643 to 100 MPa; output temperatures in K.

**Result:** One scalar `Result` per lane. **Errors:** `BatchError::LengthMismatch { input, output }`. **Method:** Calls the scalar function under the slice rules above.

**Example:** `let mut out = [Ok(0.0_f64)]; ricemath_steam::b23_temperature_batch(&[30.0], &mut out)?;`

### `saturation_pressure_batch`

**In plain words:** Gives saturation pressures for a list of temperatures.

**Call:** `saturation_pressure_batch<T: Float>(input: &[T], output: &mut [Result<T, Error>]) -> Result<(), BatchError>` **Inputs:** Temperatures from 273.15 to 647.096 K; output pressures in MPa.

**Result:** One scalar `Result` per lane. **Errors:** `BatchError::LengthMismatch { input, output }`. **Method:** Calls the scalar function under the slice rules above.

**Example:** `let mut out = [Ok(0.0_f64)]; ricemath_steam::saturation_pressure_batch(&[300.0], &mut out)?;`

### `saturation_temperature_batch`

**In plain words:** Gives saturation temperatures for a list of pressures.

**Call:** `saturation_temperature_batch<T: Float>(input: &[T], output: &mut [Result<T, Error>]) -> Result<(), BatchError>` **Inputs:** Pressures from 0.000611212 to 22.064 MPa; output temperatures in K.

**Result:** One scalar `Result` per lane. **Errors:** `BatchError::LengthMismatch { input, output }`. **Method:** Calls the scalar function under the slice rules above.

**Example:** `let mut out = [Ok(0.0_f64)]; ricemath_steam::saturation_temperature_batch(&[1.0], &mut out)?;`

### `batch_kernel`

**In plain words:** Tells which batch kernel is active. It returns `"scalar"` and takes no inputs.

**Call:** `batch_kernel() -> &'static str` **Inputs:** No inputs. **Result:** `"scalar"`. **Errors:** None. **Method:** Returns the kernel name.

**Example:** `assert_eq!(ricemath_steam::batch_kernel(), "scalar");`

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-steam/blob/main/CHANGELOG.md) has every change for all languages.

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions `b23_pressure_batch`, `b23_temperature_batch`, `saturation_pressure_batch` and `saturation_temperature_batch`: one call for many inputs. Each result has the same bits as the function for one input, or its error. If a slice has the wrong length, the call gives `BatchError` and does not change the output. `batch_kernel` gives the name of the code that they use.
- No change to the other functions or their results.

### 0.1.1 (2026-12-08)

- Second release of the crate on crates.io. The changelog lists no other change that a Rust user can see.

### 0.1.0 (2026-12-08)

- First release of the Rust crate `ricemath-steam` on crates.io.
- Water and steam states: `region1`, `region2`, `region3` (density and temperature), and `region5`.
- Saturation line: `saturation_pressure` and `saturation_temperature`.
- Region 2/3 boundary: `b23_pressure` and `b23_temperature`.
- Region selection and states: `region_of`, `state_pt`, `saturated_liquid`, and `saturated_vapor`. `state_pt` rejects region 3. Saturated states stop at 623.15 K.
- Transport and surface properties: `viscosity` (industrial form), `thermal_conductivity_background` (without critical enhancement), and `surface_tension`.
- One `Float`, `Error` and `State` API for `f32` and `f64`. It works with `no_std`, allocates nothing and uses `libm` for the math.
- [Validation report](https://github.com/ricemath/ricemath-steam/blob/main/docs/validation-report.json): the measured error of every function for both float types.

## Help

Ask a question or report a problem on [the issues page](https://github.com/ricemath/ricemath-steam/issues).
The licence is MIT OR Apache-2.0, as [Cargo.toml](https://github.com/ricemath/ricemath-steam/blob/main/Cargo.toml) declares.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
