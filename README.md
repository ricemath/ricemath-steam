# ricemath-steam

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md <<cut 1493 chars by kit>>

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that  <<cut 368 chars by kit>>

- It supports `no_std`.
- It allocates nothing.
- It has no unsafe code.
- It accepts `f32` and `f64`.
- It gives the same bits on every platform, because all transcendental math uses `libm`.
- Its only dependency is `libm`.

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
The crate has three releases on crates.io: 0.1.0, 0.1.1 and 0.1.2.
It works on every platform that Rust supports, because it has no native code.
Import the items from the crate root, for example `use ricemath_steam::{Error, state_pt};`.

This page is for Rust. The other languages are in the Languages line at the top:

- Python: `pip install pyrmathsteam` (PyPI, version 0.1.2).
- JavaScript and TypeScript: `npm install @ricemath/steam` (npm, version 0.1.1, Node 22 or later).
- Go: not released yet, so `go get` does not work. Build it from a checkout, as [the Go page](https://github.com/ricemath/ricemath-steam/blob/main/docs/go.md) shows.
- Perl: `cpanm Math::RiceMath::Steam` (CPAN). See [the Perl page](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) for the C library and the install steps.
- C, MATLAB and Octave, and Excel: they are in this repository and in no package registry. Build them from a checkout.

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

  - `InvalidInput { name, reason }`: `p` or `t` is NaN, infinite or not more than 0. 
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 26669 bytes)
