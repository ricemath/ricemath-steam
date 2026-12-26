# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

You can skip this page. Use it when your pressure, temperature or density comes from a measurement, and you want to know how far the result can be wrong.

The `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` types are shared by the ricemath libraries (they come from `ricemath_core::measured`), so a measured value of one library goes into a `_u` function of another with no conversion.

## When to use it

Use a number with an uncertainty when an input is measured and has a known spread. Give each such input as a pair: the value and its standard deviation (`std_dev`). The call then gives each result with a `std_dev` too.

- `std_dev` is one standard deviation of the input, in the unit of the input.
- For a temperature, `std_dev` is a difference in kelvin, not a temperature.
- `std_dev` of 0 means that the input is exact. When all inputs are exact, the result has `std_dev` 0.
- The value of the result is the same, bit for bit, as the value of the plain call.
- A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

## Without uncertainty nothing changes

The plain call stays as it is. It has the same name, the same arguments, the same error messages and the same result type as before. It gives the same bits, and its speed is the same. There is no new argument and nothing more to install. A program that never uses a number with an uncertainty does not see this feature at all.

To change from the plain call to the uncertain call, replace each input by one pair (value, `std_dev`), in the order of the plain function.

## A worked example

The most used function is `state_pt`. The inputs are a pressure of 10 MPa with `std_dev` 0.1 MPa, and a temperature of 500 K with `std_dev` 1 K. The plain call is first, and the uncertain call is next to it.

### Rust

<!-- example: worked -->
```rust
use ricemath_steam::select::{state_pt, state_pt_u};
use ricemath_steam::uncertain::{Measured, UncertainError};
// Plain call
let plain = state_pt(10.0_f64, 500.0)?; // MPa, K
// Uncertain call: each input is (value, std_dev)
let measured = state_pt_u(Measured::new(10.0_f64, 0.1)?, Measured::new(500.0, 1.0)?)?;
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

### Other languages

| Language | Plain call | Uncertain call |
|---|---|---|
| Python | `steam.state_pt(10.0, 500.0)` | `steam.state_pt(Measured(10.0, 0.1), Measured(500.0, 1.0))`, then `.rho.nominal` and `.rho.std_dev` |
| Java | `Steam.region1(3.0, 300.0).h()` | `Steam.region1(new Measured(3.0, 0.05), new Measured(300.0, 2.0)).h()`, then `value()` and `stdDev()` |
| Perl | `state_pt( 10, 500 )` | `state_pt( { value => 10, std_dev => 0.1 }, { value => 500, std_dev => 1 } )` |
| MATLAB and Octave | `ricemath.steam.state_pt(10, 500)` | `ricemath.steam.state_pt(struct('value', 10, 'std_dev', 0.1), struct('value', 500, 'std_dev', 1))` |
| Ada | `Surface.Surface_Tension (373.15)` | `Surface.Surface_Tension ((Value => 373.15, Std_Dev => 0.5))` |
| C# | `Steam.Region1(3.0, 300.0).H` | `Steam.Region1(new Measured(3.0, 0.05), new Measured(300.0, 2.0)).H`, then `Value` and `StdDev` |

In JavaScript, Perl and MATLAB the inputs count as independent. The call takes the correlation as the identity matrix. When your inputs are not independent, use the gradient of the result with your own correlation (see "Correlated inputs").

For the same example in each language, see the page of that language: [Python](../../python/README.md#measured-inputs), [R](../../r/README.md#measured-inputs), [Java](../../java/README.md#numbers-with-an-uncertainty), [Perl](../perl.md#numbers-with-an-uncertainty), [MATLAB and Octave](../matlab.md#numbers-with-an-uncertainty) and [Ada](../ada.md#inputs-with-an-uncertainty) and [C#](../../csharp/README.md#numbers-with-an-uncertainty). The Python example gives `rho` 838.033574 with `std_dev` 1.312901 for these inputs, as the Perl and MATLAB tables do.

## An exact input

An input with `std_dev` 0 adds nothing to the result. With all inputs exact, the value is the plain value and `std_dev` is 0.

<!-- example: exact -->
```rust
use ricemath_steam::select::{state_pt, state_pt_u};
use ricemath_steam::uncertain::{Measured, UncertainError};
let plain = state_pt(10.0_f64, 500.0)?;
let exact = state_pt_u(Measured::exact(10.0_f64), Measured::exact(500.0))?;
let rho = exact.rho.map_err(UncertainError::Unavailable)?;
println!("same bits: {}", rho.value.to_bits() == plain.rho.to_bits());
println!("std_dev = {}", rho.std_dev);
Ok::<(), UncertainError>(())
```

It prints:

```text
same bits: true
std_dev = 0
```

## A wrong std_dev

A `std_dev` that is negative, infinite or NaN is an error that names `std_dev`:

<!-- example: error -->
```rust
use ricemath_steam::uncertain::Measured;
if let Err(error) = Measured::new(10.0_f64, -1.0) {
    println!("error: {error}");
}
```

It prints:

```text
error: std_dev is negative, infinite or NaN
```

## What the warning looks like

A nominal value that is inside its range, but whose interval of plus or minus 2 `std_dev` leaves the range, gives the full result and a warning `near_limit` that names the input. It is not a failure. The temperature below is 273.5 K, and the lowest temperature is 273.15 K:

<!-- example: warning -->
```rust
use ricemath_steam::select::state_pt_u;
use ricemath_steam::uncertain::{Measured, UncertainError};
let measured = state_pt_u(Measured::new(10.0_f64, 0.1)?, Measured::new(273.5, 1.0)?)?;
if let Ok(h) = measured.h {
    println!("h = {:.6} +/- {:.6} kJ/kg", h.value, h.std_dev);
    if let Some(warning) = h.warning {
        println!("warning: {warning}");
    }
}
Ok::<(), UncertainError>(())
```

It prints:

```text
h = 11.529508 +/- 4.172771 kJ/kg
warning: near_limit: t
```

A nominal value outside the range is an error, as in the plain call.

In the other languages the warning is a field of the result, with the same words `near_limit` and the name of the input: `near_limit: t`. In Python it is a `NearLimitWarning`. In Perl, MATLAB and Ada it is a note on the output.

Where the formula changes (for example at the saturation line, or at 1073.15 K), the library checks the step of the output across the change. When the step is small (at most 1 % of the result `std_dev`), the result comes with the same warning, and the larger `+/-` of the two sides is given, so a result is never too sure. When the step is larger, see the next section.

## An output that is unavailable

At a jump (the output changes by more than the `std_dev` allows) no `+/-` is right. That output is unavailable, and the reason says why. The other outputs of the same call are normal. In Rust the output is `Err(Unavailable { reason })`. In Python it is `None`, with the reason in `unavailable`. In Java the method `reason()` gives it. In Perl, MATLAB and Ada a note says `unavailable: <reason>`.

What to do then:

- Move the nominal value away from the jump, or reduce its `std_dev`.
- Call the plain function on each side, and decide which side your state is on.
- A function with only one output gives an error. A call with no output left gives an error.

## Correlated inputs

The variance of an output is the sum over `i` and `j` of `g[i] g[j] u[i] u[j] r[i][j]`. Here `g` is the partial derivative, `u` the standard deviation and `r` the correlation matrix. When you give no matrix, `r` is the identity: the inputs are independent. If two inputs come from one instrument, give the matrix of your own. In Rust the `_propagate` form takes the matrix as its last argument and returns the gradient too. In Java the optional last argument `double[][] corr` does the same.

## The method is first order

The `std_dev` of a result uses the first derivative only. It is exact when the result is a straight line over the spread of the inputs. When `std_dev` is large compared to the range over which the result bends, the answer is an estimate. The distribution of the result is not given.

Which functions have an uncertain form, and the limits and seams of each, are in the [function list](../pages/functions.md). The plain calls come first on each page. See also the [guide index](index.md).

## Release notes

This page is new. It describes the uncertain forms that each language page already has.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
