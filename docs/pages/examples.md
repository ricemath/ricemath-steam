# Worked examples

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

Each example shows one task from daily steam work, with its units, its code in Rust and Python, and its result.

## Find the boiling point of water at normal air pressure

Air pressure is 0.101325 MPa. Water boils at the saturation temperature for this pressure.

```rust
use ricemath_steam::{Error, saturation_temperature};

fn main() -> Result<(), Error> {
    let t = saturation_temperature(0.101_325_f64)?; // MPa
    println!("t = {:.3} K", t);
    Ok(())
}
```

```python
from pyrmathsteam import saturation_temperature

t = saturation_temperature(0.101325)  # MPa
print(f"t = {t:.3f} K")
```

The printed result:

```text
t = 373.124 K
```

The result is the boiling temperature in kelvin. Subtract 273.15 to get degrees Celsius.

## Find the density and the enthalpy of steam at 1 MPa and 500 K

The pressure is 1 MPa. The temperature is 500 K.

```rust
use ricemath_steam::{Error, state_pt};

fn main() -> Result<(), Error> {
    let steam = state_pt(1.0_f64, 500.0)?; // MPa, K
    println!("rho = {:.4} kg/m³", steam.rho);
    println!("h = {:.3} kJ/kg", steam.h);
    Ok(())
}
```

```python
from pyrmathsteam import state_pt

steam = state_pt(1.0, 500.0)  # MPa, K
print(f"rho = {steam.rho:.4f} kg/m³")
print(f"h = {steam.h:.3f} kJ/kg")
```

The printed result:

```text
rho = 4.5325 kg/m³
h = 2891.277 kJ/kg
```

The density shows the mass in one cubic metre. The enthalpy shows the energy in one kilogram.

## Find the dynamic viscosity of water at 1000 kg/m³ and 300 K

The density is 1000 kg/m³. The temperature is 300 K.

```rust
use ricemath_steam::{Error, viscosity};

fn main() -> Result<(), Error> {
    let mu = viscosity(1000.0_f64, 300.0)?; // kg/m³, K
    println!("mu = {:.7} Pa s", mu);
    Ok(())
}
```

```python
from pyrmathsteam import viscosity

mu = viscosity(1000.0, 300.0)  # kg/m³, K
print(f"mu = {mu:.7f} Pa s")
```

The printed result:

```text
mu = 0.0008531 Pa s
```

The viscosity shows how strongly the water resists flow at this state.

## Find the surface tension of water at 300 K

The temperature is 300 K.

```rust
use ricemath_steam::{Error, surface_tension};

fn main() -> Result<(), Error> {
    let sigma = surface_tension(300.0_f64)?; // K
    println!("sigma = {:.6} N/m", sigma);
    Ok(())
}
```

```python
from pyrmathsteam import surface_tension

sigma = surface_tension(300.0)  # K
print(f"sigma = {sigma:.6f} N/m")
```

The printed result:

```text
sigma = 0.071686 N/m
```

The surface tension shows the pull on the surface of the water. Use it when the size of a drop or a film matters.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
