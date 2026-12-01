# ricemath-steam

Water and steam properties in Rust for `f32` and `f64` by IAPWS-IF97: region 1 (liquid), region 2 (vapor),
region 3 (near the critical point, by density and temperature), region 5 (high temperature), the saturation
line, the boundary of regions 2 and 3, the region of a point and the state at a pressure and a temperature;
with the IAPWS viscosity (2008), the thermal conductivity without its critical enhancement (2011) and the
surface tension. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the float trait, the error type, the state type, region 1, the saturation line,
the oracle fixtures of every planned function and the gate. The SkyBuild factory writes the other functions
row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits (a second computation at 100 digits must
agree), against the verification values of the IAPWS releases, and by properties. Units are those of IF97:
pressure in MPa, temperature in K, energies in kJ/kg.

```rust
use ricemath_steam::{region1, saturation_temperature};

let s = region1(3.0_f64, 300.0).unwrap(); // h = 115.331 kJ/kg
let t = saturation_temperature(0.1_f64).unwrap(); // 372.756 K
```

## Functions

The release row fills this table (function, domain, method, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
