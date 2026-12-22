# Math::RiceMath::Steam, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md <<cut 1493 chars by kit>>

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that  <<cut 368 chars by kit>>

`Math::RiceMath::Steam` is the Perl version. It calls the shared C library of this repository (through FFI::Platypus, a Perl module that calls C code). The C library runs the Rust code. There is no separate Perl copy of the equations.

## Install

Install the Perl module from CPAN with `cpanm`:

```sh
cpanm Math::RiceMath::Steam
```

The CPAN page is at [https://metacpan.org/pod/Math::RiceMath::Steam](https://metacpan.org/pod/Math::RiceMath::Steam).

The module loads the shared C library at run time. Use one of these ways to provide it:

- Download a prebuilt C library from [https://github.com/ricemath/ricemath-steam/releases](https://github.com/ricemath/ricemath-steam/releases). Set `RICEMATH_STEAM_LIB` to the absolute path of `libricemath_steam_capi.so` (or `.dylib`) befo <<cut 18 chars by kit>>
- Install the shared library in a system library folder that your loader searches. Then `RICEMATH_STEAM_LIB` is not needed.

## Build from source

Use a checkout of the repository when you want to change the code or build the module yourself.

1. Install Perl 5.20 or later and FFI::Platypus 2.00 or later with your Perl package manager.
2. Build the shared C library from the repository root. You need Cargo and a Rust toolchain:

   ```sh
   cargo build --release -p ricemath-steam-capi
   ```

3. Run a program from the repository root:

   ```sh
   perl -Iperl/lib perl/examples/example.pl
   ```

- Platforms: Linux (`libricemath_steam_capi.so`) and macOS (`libricemath_steam_capi.dylib`).
- The module looks for `target/release/libricemath_steam_capi.so` in the checkout. To use another place, set `RICEMATH_STEAM_LIB` to the absolute path of the shared library before the first call.
- To build the Perl distribution, run `perl Makefile.PL` and `make` in the `perl/` folder. This does not build the C library.
- Import line: `use Math::RiceMath::Steam qw(state_pt);`. The module exports nothing by default.

## Quick start

This program gets results and shows an error. Run it from the repository root with `perl -Iperl/lib perl/examples/example.pl` after you build the shared library. This is the complete `perl/examples/example.pl`:

```perl
package main;

use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Steam qw(state_pt saturation_pressure region3 viscosity surface_tension);

my $water = state_pt( 3, 300 );
printf "Water enthalpy: %.6f kJ/kg\n", $water->{h};
printf "Boiling pressure: %.6f MPa\n", saturation_pressure(373.15);
my $dense = region3( 500, 650 );
printf "Dense water pressure: %.6f MPa\n", $dense->{p};
printf "Viscosity: %.9f Pa s\n",           viscosity( 1000, 300 );
printf "Surface tension: %.6f N/m\n",      surface_tension(300);

my $ok    = eval { state_pt( 0, 300 ); 1; };
my $error = $@;
if ( !$ok ) {
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Steam::Error::InvalidInput');
    printf "Caught %s on %s\n", $error->kind_name, $error->field;
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
Water enthalpy: 115.331273 kJ/kg
Boiling pressure: 0.101418 MPa
Dense water pressure: 25.583702 MPa
Viscosity: 0.000853131 Pa s
Surface tension: 0.071686 N/m
Caught invalid_input on p
```

## Functions

Each function has a single precision twin with the suffix `_f32` (see [Number types](#number-types)). Units for all functions: `p` pressure in MPa, `t` temperature in K, `rho` density in kg/m³, `h` enthalpy in kJ/kg, `s` entropy in kJ/(kg K <<cut 40 chars by kit>>

| Functions | Arguments | Result |
|---|---|---|
| [`b23_pressure`](#b23_pressure), `b23_pressure_f32` | `t` | B23 boundary pressure (MPa) |
| [`b23_temperature`](#b23_temperature), `b23_temperature_f32` | `p` | B23 boundary temperature (K) |
| [`thermal_conductivity_background`](#thermal_conductivity_background), `thermal_conductivity_background_f32` | `rho, t` | Background conductivity (W/(m K)); no critical enhancement |
| [`region1`](#region1), `region1_f32` | `p, t` | Region 1 liquid state |
| [`region2`](#region2), `region2_f32` | `p, t` | Region 2 vapor state |
| [`saturation_pressure`](#saturation_pressure), `saturation_pressure_f32` | `t` | Saturation pressure (MPa) |
| [`saturation_pressure_slope`](#saturation_pressure_slope), `saturation_pressure_slope_f32` | `t` | Saturation pressure slope (MPa/K) |
| [`saturation_temperature_slope`](#saturation_temperature_slope), `saturation_temperature_slope_f32` | `p` | Saturation temperature slope (K/MPa) |
| [`vaporization_enthalpy`](#vaporization_enthalpy), `vaporization_enthalpy_f32` | `t` | Vaporization enthalpy (kJ/kg) |
| [`saturation_temperature`](#saturation_temperature), `saturation_temperature_f32` | `p` | Saturation temperature (K) |
| [`region3`](#region3), `region3_f32` | `rho, t` | Region 3 dense-fluid state |
| [`region3_pt`](#region3_pt), `region3_pt_f32` | `p, t` | Region 3 state from pressure and temperature |
| [`saturated_liquid_region3`](#saturated_liquid_region3), `saturated_liquid_region3_f32` | `t` | Region 3 saturated liquid state |
| [`saturated_vapor_region3`](#saturated_vapor_region3), `saturated_vapor_region3_f32` | `t` | Region 3 saturated vapor state |
| [`region5`](#region5), `region5_f32` | `p, t` | High-temperature region 5 state |
| [`region5_thermal_coefficients`](#region5_thermal_coefficients), `region5_thermal_coefficients_f32` | `p, t` | Region 5 coefficient array |
| [`region5_ph`](#region5_ph), `region5_ph_f32` | `p, h` | Region 5 state from pressure and enthalpy |
| [`region5_ps`](#region5_ps), `region5_ps_f32` | `p, s` | Region 5 state from pressure and entropy |
| [`region_of`](#region_of), `region_of_f32` | `p, t` | Integer region number: 1, 2, 3 or 5 |
| [`state_pt`](#state_pt), `state_pt_f32` | `p, t` | Selected single-phase state |
| [`saturated_liquid`](#saturated_liquid), `saturated_liquid_f32` | `t` | Saturated liquid state |
| [`saturated_vapor`](#saturated_vapor), `saturated_vapor_f32` | `t` | Saturated vapor state |
| [`state_ph`](#state_ph), `state_ph_f32` | `p, h` | Single-phase state from pressure and enthalpy |
| [`state_ps`](#state_ps), `state_ps_f32` | `p, s` | Single-phase state from pressure and entropy |
| [`thermal_coefficients_pt`](#thermal_coefficients_pt), `thermal_coefficients_pt_f32` | `p, t` | Selected single-phase coefficient array |
| [`quality_ph`](#quality_ph), `quality_ph_f32` | `p, h` | Vapor mass fraction |
| [`quality_ps`](#quality_ps), `quality_ps_f32` | `p, s` | Vapor mass fraction |
| [`wet_properties_px`](#wet_properties_px), `wet_properties_px_f32` | `p, x` | Wet-property array |
| [`surface_tension`](#surface_tension), `surface_tension_f32` | `t` | Surface tension (N/m) |
| [`viscosity`](#viscosity), `viscosity_f32` | `rho, t` | Industrial dynamic viscosity (Pa s) |

In the sections below, the error names `InvalidInput`, `OutOfRange` and `NoValue` are short for the classes `Math::RiceMath::Steam::Error::InvalidInput`, `Math::RiceMath::Steam::Error::OutOfRange` and `Math::RiceMath::Steam::Error::NoValue` <<cut 1 chars by kit>>

### `b23_pressure`

- **In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.
- **Call:** `Math::RiceMath::Steam::b23_pressure($t)`. The twin `b23_pressure_f32($t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$t` | number | K | Temperature | 623.15 to 863.15 |

- **Result:** a number, in MPa. It is the pressure on the B23 line.
- **Errors:** `InvalidInput` if `$t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `$t` is outside 623.15 to 863.15: pass a value in range. `NoValue` if the result is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(b23_pressure);
  printf "p = %.6f MPa\n", b23_pressure(700);
  ```

  ```text
  p = 30.477197 MPa
  ```

- **Method:** Evaluates the IF97 B23 equation.

### `b23_temperature`

- **In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.
- **Call:** `Math::RiceMath::Steam::b23_temperature($p)`. The twin `b23_temperature_f32($p)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | 16.5291643 to 100 |

- **Result:** a number, in K.
- **Errors:** `InvalidInput` if `$p` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `$p` is outside its limits: pass a value in range. `NoValue` if the result is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(b23_temperature);
  printf "t = %.6f K\n", b23_temperature(25);
  ```

  ```text
  t = 676.810486 K
  ```

- **Method:** Evaluates the inverse of the IF97 B23 equation.

### `region1`

- **In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.
- **Call:** `Math::RiceMath::Steam::region1($p, $t)`. The twin `region1_f32($p, $t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | more than 0, at most 100 |
  | `$t` | number | K | Temperature | 273.15 to 623.15 |

- **Result:** a state hash reference with the keys `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv` and `w` (see [Number types](#number-types)).
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OutOfRange` if an input is outside its limits: pass values in range. `NoValue` if a result field is not finite. The function does no <<cut 40 chars by kit>>
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(region1);
  my $s = region1( 3, 300 );
  printf "h = %.6f kJ/kg, rho = %.6f kg/m3\n", $s->{h}, $s->{rho};
  ```

  ```text
  h = 115.331273 kJ/kg, rho = 997.852940 kg/m3
  ```

- **Method:** Evaluates the IF97 region 1 equation and its derivatives.

### `region2`

- **In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.
- **Call:** `Math::RiceMath::Steam::region2($p, $t)`. The twin `region2_f32($p, $t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | more than 0, at most 100 |
  | `$t` | number | K | Temperature | 273.15 to 1073.15 |

- **Result:** a state hash reference (ten keys, see [Number types](#number-types)).
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OutOfRange` if an input is outside its limits: pass values in range. `NoValue` if a result field is not finite. The function does no <<cut 39 chars by kit>>
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(region2);
  my $s = region2( 1, 500 );
  printf "h = %.6f kJ/kg, rho = %.6f kg/m3\n", $s->{h}, $s->{rho};
  ```

  ```text
  h = 2891.276565 kJ/kg, rho = 4.532542 kg/m3
  ```

- **Method:** Evaluates the IF97 region 2 equation and its derivatives.

### `region3`

- **In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.
- **Call:** `Math::RiceMath::Steam::region3($rho, $t)`. The twin `region3_f32($rho, $t)` uses single precision.
- **Input
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 34644 bytes)
