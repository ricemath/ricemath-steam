# Math::RiceMath::Steam, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

This library tells you the properties of water and steam. A property is a measured fact, such as how dense, how hot or how sticky the water is. You give it a pressure and a temperature. It gives back the other facts about the water at that point. Engineers use it for boilers, turbines, pipes and heating plants. Scientists use it for models and checks. For example, you ask what water is like at 3 MPa and 300 K. The library says the water is liquid and gives its density and its energy. The library uses the standard equations of IAPWS (the International Association for the Properties of Water and Steam).

`Math::RiceMath::Steam` is the Perl version. It calls the shared C library of this repository (through FFI::Platypus, a Perl module that calls C code). The C library runs the Rust code. There is no separate Perl copy of the equations.

## Install

Install the Perl module from CPAN with `cpanm`:

```sh
cpanm Math::RiceMath::Steam
```

The CPAN page is at [https://metacpan.org/pod/Math::RiceMath::Steam](https://metacpan.org/pod/Math::RiceMath::Steam).

The module loads the shared C library at run time. Use one of these ways to provide it:

- Download a prebuilt C library from [https://github.com/ricemath/ricemath-steam/releases](https://github.com/ricemath/ricemath-steam/releases). Set `RICEMATH_STEAM_LIB` to the absolute path of `libricemath_steam_capi.so` (or `.dylib`) before the first call.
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

The original functions have a single precision twin with the suffix `_f32`; the additional C API functions below use double precision (see [Number types](#number-types)). Units for all functions: `p` pressure in MPa, `t` temperature in K, `rho` density in kg/m³, `h` enthalpy in kJ/kg, `s` entropy in kJ/(kg K), `x` vapor mass fraction with no unit.

| Functions | Arguments | Result |
|---|---|---|
| `function_count` | `no arguments` | number of native batch functions |
| `function_id` | `name` | integer id; -4 for an unknown name |
| `function_shape` | `id` | array reference [input count, output count] |
| `call_batch` | `function, rows, input columns` | hash reference with outputs and row_status |
| `call_batch_stats` | `function, rows, input columns, options` | batch hash with an additional stats record |
| `summary_merge` | `target, other` | the target summary, updated in place |
| `stats_merge` | `target, other` | the target statistics record, updated in place |
| `ionization_pkw` | `t, rho` | pKw |
| `ionization_pkw_pt` | `p, t` | pKw |
| `ionization_pkw_saturated_liquid` | `t` | pKw |
| `neutral_ph` | `p, t` | neutral pH |
| `pressures_ts` | `t, s` | array reference of two pressures in MPa |
| `property_text` | `output, input1, value1, input2, value2` | the selected numeric property |
| `state_hs` | `h, s` | state hash reference |
| `state_pv` | `p, v` | state hash reference |
| `state_px` | `p, x` | state hash reference |
| `state_trho` | `t, rho` | state hash reference |
| `state_ts` | `t, s` | state hash reference |
| `state_tv` | `t, v` | state hash reference |
| `state_tx` | `t, x` | state hash reference |
| `steam_state` | `p, t` | whole-state hash reference |
| `thermal_conductivity` | `p, t` | conductivity in W/(m K), or an uncertain record |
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
| [`thermal_conductivity_rho_t`](#thermal_conductivity_rho_t), `thermal_conductivity_rho_t_f32` | `rho, t` | Thermal conductivity near the critical point (W/(m K)) |
| [`region2_metastable`](#region2_metastable), `region2_metastable_f32` | `p, t` | Metastable vapor state |
| [`dielectric_constant`](#dielectric_constant), `dielectric_constant_f32` | `t, rho` | Static dielectric constant of water |
| [`refractive_index`](#refractive_index), `refractive_index_f32` | `t, rho, wavelength` | Refractive index of water |

In the sections below, the error names `InvalidInput`, `OutOfRange` and `NoValue` are short for the classes `Math::RiceMath::Steam::Error::InvalidInput`, `Math::RiceMath::Steam::Error::OutOfRange` and `Math::RiceMath::Steam::Error::NoValue`.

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
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OutOfRange` if an input is outside its limits: pass values in range. `NoValue` if a result field is not finite. The function does not check that the water is really liquid.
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
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OutOfRange` if an input is outside its limits: pass values in range. `NoValue` if a result field is not finite. The function does not check that the water is really steam.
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$rho` | number | kg/m³ | Density | more than 0 |
  | `$t` | number | K | Temperature | 623.15 to 863.15 |

- **Result:** a state hash reference. Its key `p` is the pressure that the equation gives.
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OutOfRange` if an input is outside its limits: pass values in range. `NoValue` if a result field is not finite. The function does not check the zone boundaries.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(region3);
  my $s = region3( 500, 650 );
  printf "p = %.6f MPa, h = %.6f kJ/kg\n", $s->{p}, $s->{h};
  ```

  ```text
  p = 25.583702 MPa, h = 1863.430190 kJ/kg
  ```

- **Method:** Evaluates the IF97 region 3 equation and its derivatives.

### `region3_pt`

- **In plain words:** Tells you the full state of dense water near the critical point, when you know its pressure and temperature. The function finds the density for you.
- **Call:** `Math::RiceMath::Steam::region3_pt($p, $t)`. The twin `region3_pt_f32($p, $t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | more than 0, at most 100, and not below the B23 line at `$t` |
  | `$t` | number | K | Temperature | 647.096 to 863.15 |

- **Result:** a state hash reference.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `$p` or `$t` is outside its limits, or if `$p` is on the steam side of the B23 line: pass a point in region 3. `NoValue` if the density search fails or a field is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(region3_pt);
  my $s = region3_pt( 25, 650 );
  printf "rho = %.6f kg/m3, h = %.6f kJ/kg\n", $s->{rho}, $s->{h};
  ```

  ```text
  rho = 488.875052 kg/m3, h = 1876.359123 kJ/kg
  ```

- **Method:** Searches the density with bisection (halving an interval), then evaluates the region 3 equation.

### `region5`

- **In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.
- **Call:** `Math::RiceMath::Steam::region5($p, $t)`. The twin `region5_f32($p, $t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | more than 0, at most 50 |
  | `$t` | number | K | Temperature | 1073.15 to 2273.15 |

- **Result:** a state hash reference (ten keys, see [Number types](#number-types)).
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0: pass finite numbers above 0. `OutOfRange` if an input is outside its limits: pass values in range. `NoValue` if a result field is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(region5);
  my $s = region5( 1, 1500 );
  printf "h = %.6f kJ/kg, rho = %.6f kg/m3\n", $s->{h}, $s->{rho};
  ```

  ```text
  h = 5218.862893 kJ/kg, rho = 1.444539 kg/m3
  ```

- **Method:** Evaluates the IF97 region 5 equation and its derivatives.

### `region5_ph`

- **In plain words:** Tells you the state of very hot steam, when you know its pressure and enthalpy. The function finds the temperature for you.
- **Call:** `Math::RiceMath::Steam::region5_ph($p, $h)`. The twin `region5_ph_f32($p, $h)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | more than 0, at most 50 |
  | `$h` | number | kJ/kg | Enthalpy | finite, and the temperature found must be 1073.15 to 2273.15 K |

- **Result:** a state hash reference.
- **Errors:** `InvalidInput` if `$p` is not finite and above 0, or `$h` is not finite. `OutOfRange` if `$p` is above 50 or the enthalpy gives a temperature outside region 5: pass an enthalpy that fits. `NoValue` if a field is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(region5_ph);
  my $s = region5_ph( 1, 5000 );
  printf "t = %.6f K\n", $s->{t};
  ```

  ```text
  t = 1415.636198 K
  ```

- **Method:** Solves the region 5 enthalpy equation for the temperature by bisection.

### `region5_ps`

- **In plain words:** Tells you the state of very hot steam, when you know its pressure and entropy. The function finds the temperature for you.
- **Call:** `Math::RiceMath::Steam::region5_ps($p, $s)`. The twin `region5_ps_f32($p, $s)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | more than 0, at most 50 |
  | `$s` | number | kJ/(kg K) | Entropy | finite, and the temperature found must be 1073.15 to 2273.15 K |

- **Result:** a state hash reference.
- **Errors:** `InvalidInput` if `$p` is not finite and above 0, or `$s` is not finite. `OutOfRange` if `$p` is above 50 or the entropy gives a temperature outside region 5: pass an entropy that fits. `NoValue` if a field is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(region5_ps);
  my $s = region5_ps( 1, 9.5 );
  printf "t = %.6f K\n", $s->{t};
  ```

  ```text
  t = 1597.450039 K
  ```

- **Method:** Solves the region 5 entropy equation for the temperature by bisection.

### `region5_thermal_coefficients`

- **In plain words:** Tells you how very hot steam reacts to heat and pressure changes, when you know its pressure and temperature. It gives the expansion, the compressibility and the Joule-Thomson coefficient.
- **Call:** `Math::RiceMath::Steam::region5_thermal_coefficients($p, $t)`. The twin `region5_thermal_coefficients_f32($p, $t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | more than 0, at most 50 |
  | `$t` | number | K | Temperature | 1073.15 to 2273.15 |

- **Result:** an array reference `[alpha, kappa, mu]`: thermal expansion (1/K), isothermal compressibility (1/MPa) and Joule-Thomson coefficient (K/MPa).
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if an input is outside its limits. `NoValue` if a value is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(region5_thermal_coefficients);
  my $c = region5_thermal_coefficients( 1, 1500 );
  printf "alpha = %.6g 1/K, kappa = %.6g 1/MPa, mu = %.6g K/MPa\n", $c->[0], $c->[1], $c->[2];
  ```

  ```text
  alpha = 0.000668411 1/K, kappa = 1.00004 1/MPa, mu = 0.691736 K/MPa
  ```

- **Method:** Takes the derivatives of the IF97 region 5 equation.

### `saturated_liquid_region3`

- **In plain words:** Tells you the state of liquid water at its boiling point near the critical point, when you know the temperature.
- **Call:** `Math::RiceMath::Steam::saturated_liquid_region3($t)`. The twin `saturated_liquid_region3_f32($t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$t` | number | K | Temperature | 623.15 to 647.0 |

- **Result:** a state hash reference of the liquid on the saturation line.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `$t` is outside 623.15 to 647.0: pass a value in range. `NoValue` if the search fails or a field is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(saturated_liquid_region3);
  my $s = saturated_liquid_region3(630);
  printf "p = %.6f MPa, rho = %.6f kg/m3\n", $s->{p}, $s->{rho};
  ```

  ```text
  p = 17.969098 MPa, rho = 544.328377 kg/m3
  ```

- **Method:** Searches the density at which the saturation pressure and the region 3 pressure agree.

### `saturated_vapor_region3`

- **In plain words:** Tells you the state of steam at its boiling point near the critical point, when you know the temperature.
- **Call:** `Math::RiceMath::Steam::saturated_vapor_region3($t)`. The twin `saturated_vapor_region3_f32($t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$t` | number | K | Temperature | 623.15 to 647.0 |

- **Result:** a state hash reference of the steam on the saturation line.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `$t` is outside 623.15 to 647.0: pass a value in range. `NoValue` if the search fails or a field is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(saturated_vapor_region3);
  my $s = saturated_vapor_region3(630);
  printf "p = %.6f MPa, rho = %.6f kg/m3\n", $s->{p}, $s->{rho};
  ```

  ```text
  p = 17.969098 MPa, rho = 132.894478 kg/m3
  ```

- **Method:** Searches the density at which the saturation pressure and the region 3 pressure agree, on the steam side.

### `saturation_pressure`

- **In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.
- **Call:** `Math::RiceMath::Steam::saturation_pressure($t)`. The twin `saturation_pressure_f32($t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$t` | number | K | Temperature | 273.15 to 647.096 |

- **Result:** a number, the pressure in MPa.
- **Errors:** `InvalidInput` if `$t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `$t` is outside 273.15 to 647.096: pass a value in range. `NoValue` if the result is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(saturation_pressure);
  printf "p = %.6f MPa\n", saturation_pressure(373.15);
  ```

  ```text
  p = 0.101418 MPa
  ```

- **Method:** Evaluates the IF97 saturation equation.

### `saturation_temperature`

- **In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.
- **Call:** `Math::RiceMath::Steam::saturation_temperature($p)`. The twin `saturation_temperature_f32($p)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | 0.000611212 to 22.064 |

- **Result:** a number, the temperature in K.
- **Errors:** `InvalidInput` if `$p` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `$p` is outside its limits: pass a value in range. `NoValue` if the result is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(saturation_temperature);
  printf "t = %.6f K\n", saturation_temperature(1);
  ```

  ```text
  t = 453.035632 K
  ```

- **Method:** Solves the IF97 saturation equation for the temperature.

### `saturation_pressure_slope`

- **In plain words:** Tells you how fast the boiling pressure rises with temperature, when you know the temperature.
- **Call:** `Math::RiceMath::Steam::saturation_pressure_slope($t)`. The twin `saturation_pressure_slope_f32($t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$t` | number | K | Temperature | 273.15 to 647.096 |

- **Result:** a number, the slope dp/dt in MPa/K.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `$t` is outside its limits. `NoValue` if the result is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(saturation_pressure_slope);
  printf "dp/dt = %.6f MPa/K\n", saturation_pressure_slope(373.15);
  ```

  ```text
  dp/dt = 0.003619 MPa/K
  ```

- **Method:** Takes the derivative of the IF97 saturation equation.

### `saturation_temperature_slope`

- **In plain words:** Tells you how fast the boiling temperature rises with pressure, when you know the pressure.
- **Call:** `Math::RiceMath::Steam::saturation_temperature_slope($p)`. The twin `saturation_temperature_slope_f32($p)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | 0.000611212 to 22.064 |

- **Result:** a number, the slope dt/dp in K/MPa.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `$p` is outside its limits. `NoValue` if the result is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(saturation_temperature_slope);
  printf "dt/dp = %.6f K/MPa\n", saturation_temperature_slope(1);
  ```

  ```text
  dt/dp = 43.455390 K/MPa
  ```

- **Method:** Inverts the slope of the saturation line at the saturation temperature.

### `vaporization_enthalpy`

- **In plain words:** Tells you how much heat turns one kilogram of boiling water into steam, when you know the temperature.
- **Call:** `Math::RiceMath::Steam::vaporization_enthalpy($t)`. The twin `vaporization_enthalpy_f32($t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$t` | number | K | Temperature | 273.15 to 647.096 |

- **Result:** a number, the enthalpy difference between steam and liquid, in kJ/kg.
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if `$t` is outside its limits. `NoValue` if the result is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(vaporization_enthalpy);
  printf "h_fg = %.6f kJ/kg\n", vaporization_enthalpy(373.15);
  ```

  ```text
  h_fg = 2256.472874 kJ/kg
  ```

- **Method:** Uses the Clapeyron relation: temperature times the slope of the saturation line times the volume change.

### `region_of`

- **In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.
- **Call:** `Math::RiceMath::Steam::region_of($p, $t)`. The twin `region_of_f32($p, $t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | more than 0, at most 100 (at most 50 when `$t` is above 1073.15) |
  | `$t` | number | K | Temperature | 273.15 to 2273.15 |

- **Result:** an integer: 1, 2, 3 or 5.
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0. `OutOfRange` if an input is outside its limits.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(region_of);
  printf "region = %d\n", region_of( 3, 300 );
  ```

  ```text
  region = 1
  ```

- **Method:** Compares the point with the saturation line, the B23 boundary and the temperature limits.

### `state_pt`

- **In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.
- **Call:** `Math::RiceMath::Steam::state_pt($p, $t)`. The twin `state_pt_f32($p, $t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | more than 0, at most 100 (at most 50 when `$t` is above 1073.15) |
  | `$t` | number | K | Temperature | 273.15 to 2273.15 |

- **Result:** a state hash reference.
- **Errors:** `InvalidInput` if an input is NaN, infinite or not more than 0. `OutOfRange` if an input is outside its limits, or if the point is in region 3 (`p` is named): region 3 needs the density, so use `region3` for it.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(state_pt);
  my $s = state_pt( 3, 300 );
  printf "h = %.6f kJ/kg\n", $s->{h};
  ```

  ```text
  h = 115.331273 kJ/kg
  ```

- **Method:** Finds the zone with `region_of`, then calls the function of that zone.

### `state_ph`

- **In plain words:** Tells you the state of single-phase water, when you know its pressure and enthalpy. The function finds the temperature for you.
- **Call:** `Math::RiceMath::Steam::state_ph($p, $h)`. The twin `state_ph_f32($p, $h)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | more than 0, at most 100 |
  | `$h` | number | kJ/kg | Enthalpy | finite; the point must be single-phase, outside region 3, with a temperature from 273.15 to 1073.15 K |

- **Result:** a state hash reference.
- **Errors:** `InvalidInput` if `$p` is not finite and above 0, or `$h` is not finite. `OutOfRange` if `$p` is above 100, or the enthalpy is in the two-phase zone, in region 3 or outside the temperature limits: pass a single-phase enthalpy. `NoValue` if a field is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(state_ph);
  my $s = state_ph( 3, 500 );
  printf "t = %.6f K\n", $s->{t};
  ```

  ```text
  t = 391.791991 K
  ```

- **Method:** Inverts the enthalpy equation of the zone by bisection.

### `state_ps`

- **In plain words:** Tells you the state of single-phase water, when you know its pressure and entropy. The function finds the temperature for you.
- **Call:** `Math::RiceMath::Steam::state_ps($p, $s)`. The twin `state_ps_f32($p, $s)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | more than 0, at most 100 |
  | `$s` | number | kJ/(kg K) | Entropy | finite; the point must be single-phase, outside region 3, with a temperature from 273.15 to 1073.15 K |

- **Result:** a state hash reference.
- **Errors:** `InvalidInput` if `$p` is not finite and above 0, or `$s` is not finite. `OutOfRange` if `$p` is above 100, or the entropy is in the two-phase zone, in region 3 or outside the temperature limits: pass a single-phase entropy. `NoValue` if a field is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(state_ps);
  my $s = state_ps( 3, 1.5 );
  printf "t = %.6f K\n", $s->{t};
  ```

  ```text
  t = 390.811580 K
  ```

- **Method:** Inverts the entropy equation of the zone by bisection.

### `saturated_liquid`

- **In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.
- **Call:** `Math::RiceMath::Steam::saturated_liquid($t)`. The twin `saturated_liquid_f32($t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$t` | number | K | Temperature | 273.15 to 623.15 |

- **Result:** a state hash reference of the liquid on the saturation line.
- **Errors:** `InvalidInput` if `$t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `$t` is outside 273.15 to 623.15: pass a value in range. `NoValue` if a field is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(saturated_liquid);
  my $s = saturated_liquid(373.15);
  printf "p = %.6f MPa, h = %.6f kJ/kg\n", $s->{p}, $s->{h};
  ```

  ```text
  p = 0.101418 MPa, h = 419.099155 kJ/kg
  ```

- **Method:** Finds the saturation pressure, then evaluates the liquid equation at that point.

### `saturated_vapor`

- **In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.
- **Call:** `Math::RiceMath::Steam::saturated_vapor($t)`. The twin `saturated_vapor_f32($t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$t` | number | K | Temperature | 273.15 to 623.15 |

- **Result:** a state hash reference of the steam on the saturation line.
- **Errors:** `InvalidInput` if `$t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `$t` is outside 273.15 to 623.15: pass a value in range. `NoValue` if a field is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(saturated_vapor);
  my $s = saturated_vapor(373.15);
  printf "p = %.6f MPa, h = %.6f kJ/kg\n", $s->{p}, $s->{h};
  ```

  ```text
  p = 0.101418 MPa, h = 2675.572029 kJ/kg
  ```

- **Method:** Finds the saturation pressure, then evaluates the steam equation at that point.

### `thermal_coefficients_pt`

- **In plain words:** Tells you how liquid water or steam reacts to heat and pressure changes, when you know its pressure and temperature. It gives the expansion, the compressibility and the Joule-Thomson coefficient.
- **Call:** `Math::RiceMath::Steam::thermal_coefficients_pt($p, $t)`. The twin `thermal_coefficients_pt_f32($p, $t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | as for `region_of` |
  | `$t` | number | K | Temperature | as for `region_of`; the point must be in region 1, 2 or 5 |

- **Result:** an array reference `[alpha, kappa, mu]`: thermal expansion (1/K), isothermal compressibility (1/MPa) and Joule-Thomson coefficient (K/MPa).
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0. `OutOfRange` if an input is outside its limits, or if the point is in region 3 (`p` is named): the function does not work there. `NoValue` if a value is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(thermal_coefficients_pt);
  my $c = thermal_coefficients_pt( 3, 300 );
  printf "alpha = %.6g 1/K, kappa = %.6g 1/MPa, mu = %.6g K/MPa\n", $c->[0], $c->[1], $c->[2];
  ```

  ```text
  alpha = 0.000277355 1/K, kappa = 0.000446382 1/MPa, mu = -0.220169 K/MPa
  ```

- **Method:** Takes the derivatives of the Gibbs equation of the zone.

### `quality_ph`

- **In plain words:** Tells you how much of wet steam is vapor, when you know its pressure and enthalpy. The answer is a mass fraction from 0 to 1.
- **Call:** `Math::RiceMath::Steam::quality_ph($p, $h)`. The twin `quality_ph_f32($p, $h)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
  | `$h` | number | kJ/kg | Enthalpy | finite; between the saturated liquid and the saturated vapor at `$p` |

- **Result:** a number, the vapor mass fraction, with no unit.
- **Errors:** `InvalidInput` if `$p` is not finite and above 0, or `$h` is not finite. `OutOfRange` if `$p` is outside its limits, or `$h` is not between the liquid and the vapor value: the water is not wet steam.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(quality_ph);
  printf "x = %.6f\n", quality_ph( 1, 1500 );
  ```

  ```text
  x = 0.366017
  ```

- **Method:** Computes (h − h_liquid) / (h_vapor − h_liquid) from the saturated states at `$p`.

### `quality_ps`

- **In plain words:** Tells you how much of wet steam is vapor, when you know its pressure and entropy. The answer is a mass fraction from 0 to 1.
- **Call:** `Math::RiceMath::Steam::quality_ps($p, $s)`. The twin `quality_ps_f32($p, $s)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
  | `$s` | number | kJ/(kg K) | Entropy | finite; between the saturated liquid and the saturated vapor at `$p` |

- **Result:** a number, the vapor mass fraction, with no unit.
- **Errors:** `InvalidInput` if `$p` is not finite and above 0, or `$s` is not finite. `OutOfRange` if `$p` is outside its limits, or `$s` is not between the liquid and the vapor value: the water is not wet steam.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(quality_ps);
  printf "x = %.6f\n", quality_ps( 1, 4 );
  ```

  ```text
  x = 0.418655
  ```

- **Method:** Computes (s − s_liquid) / (s_vapor − s_liquid) from the saturated states at `$p`.

### `wet_properties_px`

- **In plain words:** Tells you the volume, energy, enthalpy and entropy of wet steam, when you know its pressure and vapor fraction.
- **Call:** `Math::RiceMath::Steam::wet_properties_px($p, $x)`. The twin `wet_properties_px_f32($p, $x)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | from the saturation pressure at 273.15 K to the saturation pressure at 623.15 K |
  | `$x` | number | none | Vapor mass fraction | 0 to 1 |

- **Result:** an array reference `[v, u, h, s]`: volume (m³/kg), energy (kJ/kg), enthalpy (kJ/kg) and entropy (kJ/(kg K)).
- **Errors:** `InvalidInput` for NaN, infinite or not more than 0 in `$p`, or a non-finite `$x`. `OutOfRange` if `$p` is outside its limits or `$x` is outside 0 to 1.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(wet_properties_px);
  my $w = wet_properties_px( 1, 0.5 );
  printf "v = %.6g m3/kg, h = %.6f kJ/kg\n", $w->[0], $w->[2];
  ```

  ```text
  v = 0.0977381 m3/kg, h = 1769.901191 kJ/kg
  ```

- **Method:** Mixes the saturated liquid and vapor values: liquid + x × (vapor − liquid).

### `surface_tension`

- **In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.
- **Call:** `Math::RiceMath::Steam::surface_tension($t)`. The twin `surface_tension_f32($t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$t` | number | K | Temperature | 273.15 to 647.096 |

- **Result:** a number, the surface tension in N/m. It is zero at 647.096 K.
- **Errors:** `InvalidInput` if `$t` is NaN, infinite or not more than 0: pass a finite number above 0. `OutOfRange` if `$t` is outside its limits: pass a value in range.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(surface_tension);
  printf "sigma = %.6f N/m\n", surface_tension(300);
  ```

  ```text
  sigma = 0.071686 N/m
  ```

- **Method:** Evaluates the IAPWS surface tension equation.

### `viscosity`

- **In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.
- **Call:** `Math::RiceMath::Steam::viscosity($rho, $t)`. The twin `viscosity_f32($rho, $t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$rho` | number | kg/m³ | Density | 0 or more |
  | `$t` | number | K | Temperature | 273.15 to 1173.15 |

- **Result:** a number, the viscosity in Pa s (the industrial form of the IAPWS release).
- **Errors:** `InvalidInput` if `$rho` is NaN, infinite or negative, or `$t` is NaN, infinite or not more than 0. `OutOfRange` if `$t` is outside its limits. `NoValue` if the result is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(viscosity);
  printf "mu = %.9f Pa s\n", viscosity( 1000, 300 );
  ```

  ```text
  mu = 0.000853131 Pa s
  ```

- **Method:** Evaluates the IAPWS 2008 viscosity equation.

### `thermal_conductivity_background`

- **In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.
- **Call:** `Math::RiceMath::Steam::thermal_conductivity_background($rho, $t)`. The twin `thermal_conductivity_background_f32($rho, $t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$rho` | number | kg/m³ | Density | 0 or more |
  | `$t` | number | K | Temperature | 273.15 to 1173.15 |

- **Result:** a number, the thermal conductivity in W/(m K).
- **Errors:** `InvalidInput` if `$rho` is NaN, infinite or negative, or `$t` is NaN, infinite or not more than 0. `OutOfRange` if `$t` is outside its limits. `NoValue` if the result is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(thermal_conductivity_background);
  printf "k = %.6f W/(m K)\n", thermal_conductivity_background( 1000, 300 );
  ```

  ```text
  k = 0.613785 W/(m K)
  ```

- **Method:** Evaluates the IAPWS conductivity equation without the critical enhancement.

## Numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md) says when to use this, what `std_dev` means and how a warning looks.

Each function above also accepts a hash record `{ value => ..., std_dev => ... }` for any argument, mixed with plain numbers. The plain call does not change: same signature, same error messages, same return type and same result bits.

| | Plain call | Call with an uncertain number |
|---|---|---|
| Call | `state_pt( 10, 500 )` | `state_pt( { value => 10, std_dev => 0.1 }, { value => 500, std_dev => 1 } )` |
| `rho` | `838.033574` | `{ value => 838.033574, std_dev => 1.312901, gradient => [ 0.884270, -1.309919 ] }` |

The inputs count as independent. The module takes the correlation as the identity matrix: the variance is the sum over `i` of `(gradient[i] * std_dev[i])**2`. When your inputs are not independent, use the `gradient` of the result and add the cross terms yourself: variance = sum over `i`, `j` of `gradient[i] * gradient[j] * std_dev[i] * std_dev[j] * r[i][j]`, where `r` is your correlation matrix.

A function with one output returns the record `{ value, std_dev, gradient }`. A function with several outputs returns a hash reference of such records by output name (`p t rho v u h s cp cv w`, `alpha kappa mu` or `v u h s`). A `std_dev` of 0 is exact; when all inputs are exact the `std_dev` is 0.

- A `std_dev` that is negative, infinite or NaN dies with an error that names `std_dev`.
- An `Uncertain` object of the RiceMath uncertain library dies with an error: its correlations would be lost. Pass records and use the `gradient`.
- A nominal value outside the input range dies as in the plain call.
- `near_limit`: the nominal value plus or minus 2 standard deviations leaves the input range. The call gives the full result, adds the key `near_limit` (the input name) and calls `carp` with a message that names the input.
- `unavailable`: when the formula jumps within 2 standard deviations, the output is `undef` and the key `unavailable` maps the output name to the reason. Other outputs are normal. A function with no output left dies.

Plain calls do not change.

## Errors

A failed call throws an object. It is derived from `Math::RiceMath::Steam::Error`. The classes are `InvalidInput`, `OutOfRange`, `NoValue`, `NullPointer`, `Panic` and `UnknownError`.

- Catch the error with `eval`. Save `$@` at once, then test it with `->isa`. The Quick start shows this.
- A wrong number of arguments throws a Perl exception.
- A missing shared library throws `Math::RiceMath::Steam::Error::LibraryNotFound`. Its message names the configured and the default path. The library loads on the first calculation.
- Methods of the error object: `message`, `status`, `kind`, `kind_name`, `field`, `reason`, `position`, `expected`, `found`, `index`, `expected_value` and `found_value`.
- `field` is the name of the argument that failed. `reason` is the rule that failed. `position` counts from zero, or is `undef` when no argument is named.
- A number field is `undef` when the C library does not set it. Stringification of the object gives `message`.
- `status` is the C code: `kind + 256 * (position + 1)` for a named argument. `LibraryNotFound` has a message and no C detail fields.
- Invalid input means NaN, infinity or a pressure or temperature that is not more than 0. The transport functions accept a density of 0.

## Number types

- All numbers are ordinary Perl numbers. The unsuffixed functions use double precision.
- A function with the suffix `_f32` rounds its inputs and its results to single precision. The calculation inside uses double precision for both types.
- A state is a hash reference with ten keys: `p` (MPa), `t` (K), `rho` (kg/m³), `v` (m³/kg), `u` and `h` (kJ/kg), `s`, `cp` and `cv` (kJ/(kg K)), and `w` (m/s).
- A coefficient array is `[alpha, kappa, mu]`: thermal expansion (1/K), isothermal compressibility (1/MPa) and Joule-Thomson coefficient (K/MPa).
- A wet-property array is `[v, u, h, s]`, in the units of a state.

### `thermal_conductivity_rho_t`

- **In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).
- **Call:** `Math::RiceMath::Steam::thermal_conductivity_rho_t($rho, $t)`. The twin `thermal_conductivity_rho_t_f32($rho, $t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$rho` | number | kg/m³ | Density | more than 0 |
  | `$t` | number | K | Temperature | 623.15 to 863.15 |

- **Result:** a number, the thermal conductivity in W/(m K).
- **Errors:** `InvalidInput` if an input is NaN or infinite. `OutOfRange` if an input is outside its limits. `NoValue` if the result is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(thermal_conductivity_rho_t);
  printf "lambda = %.9f W/(m K)\n", thermal_conductivity_rho_t( 322, 650 );
  ```

  ```text
  lambda = 0.549338409 W/(m K)
  ```

- **Method:** Evaluates the IAPWS R15-11 equation with the critical enhancement.

### `region2_metastable`

- **In plain words:** Tells you the state of single-phase metastable vapor below saturation.
- **Call:** `Math::RiceMath::Steam::region2_metastable($p, $t)`. The twin `region2_metastable_f32($p, $t)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$p` | number | MPa | Pressure | 0.000611657 to 10 |
  | `$t` | number | K | Temperature | from the 5% equilibrium moisture line to saturation |

- **Result:** a hash reference with the keys `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv` and `w`, as for `region2`.
- **Errors:** `InvalidInput` if an input is NaN or infinite. `OutOfRange` if an input is outside its limits. `NoValue` if the result is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(region2_metastable);
  my $state = region2_metastable( 1, 450 );
  printf "h = %.5f kJ/kg\n", $state->{h};
  ```

  ```text
  h = 2768.81115 kJ/kg
  ```

- **Method:** Evaluates the IAPWS metastable vapor equation.

### `dielectric_constant`

- **In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.
- **Call:** `Math::RiceMath::Steam::dielectric_constant($t, $rho)`. The twin `dielectric_constant_f32($t, $rho)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$t` | number | K | Temperature | 238 to 873 |
  | `$rho` | number | kg/m³ | Density | 0 to 1300 |

- **Result:** a number, the dielectric constant (no unit).
- **Errors:** `InvalidInput` if an input is NaN or infinite. `OutOfRange` if an input is outside its limits. `NoValue` if the result is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(dielectric_constant);
  printf "eps = %.5f\n", dielectric_constant( 300, 55.31735 * 18.015268 );
  ```

  ```text
  eps = 77.74735
  ```

- **Method:** Evaluates the IAPWS R8-97 equation.

### `refractive_index`

- **In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.
- **Call:** `Math::RiceMath::Steam::refractive_index($t, $rho, $wavelength)`. The twin `refractive_index_f32($t, $rho, $wavelength)` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$t` | number | K | Temperature | 261.15 to 773.15 |
  | `$rho` | number | kg/m³ | Density | 0 to 1060 |
  | `$wavelength` | number | µm | Vacuum wavelength | 0.2 to 1.1 |

- **Result:** a number, the refractive index (no unit).
- **Errors:** `InvalidInput` if an input is NaN or infinite. `OutOfRange` if an input is outside its limits. `NoValue` if the result is not finite.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(refractive_index);
  printf "n = %.6f\n", refractive_index( 273.15, 999.84, 0.589 );
  ```

  ```text
  n = 1.334343
  ```

- **Method:** Evaluates the IAPWS R9-97 equation.

## Accuracy

The Perl result is the result of the C library, which is the result of the Rust code. The `_f32` functions keep the rounding of the C library. The tests compare the Perl results, bit for bit, with the Rust results for many test points, and they compare the error details too. The test points do not cover every possible input. The measured error of each function is in the [validation report](https://github.com/ricemath/ricemath-steam/blob/main/docs/validation-report.json).

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: b23_pressure_batch, b23_temperature_batch, saturation_pressure_batch, saturation_temperature_batch, batch_kernel, thermal_conductivity, call_batch, call_batch_f32, call_batch_stats, merge_statistics
Not in this language yet: `thermal_conductivity`.

## Release notes

Newest first.

- **Unreleased:** Plain-language pages with a description of every function.
- **0.1.1 (2026-12-13):** `Math::RiceMath::Steam` 0.1.1 is in this repository. Version 0.1.2 is on CPAN, so `cpanm Math::RiceMath::Steam` installs it. Build 0.1.1 from a checkout.
- **0.1.0 (2026-12-08):** First release of the Rust crate. The Perl module follows its functions.

The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-steam/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-steam/issues).

## Technical notes

- FFI::Platypus calls the shared [C library](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md). The C error contract (kind codes and detail fields) is in that document.
- The distribution is under `perl/`. Its licence is MIT OR Apache-2.0. Runtime needs: Perl 5.20 and FFI::Platypus 2.00. Development needs Test2::V0, Perl::Critic and Perl::Tidy.
- Run the whole check from the repository root with `nice -n 10 tools/gate.sh`. It checks Perl syntax (`perl -Iperl/lib -c`), POD (`podchecker`), Perl::Critic severity 3 (`perl/.perlcriticrc`) and formatting (`perltidy --profile=perl/.perltidyrc -st`). A lint exception must use `## no critic (Policy::Name) -- reason`. The last line of a good run is `GATE GREEN`.
- The prove step builds the release C library, makes the Rust results with `cargo run --offline --locked -j 2 --quiet -p ricemath-steam-wasm --example fixture_results`, and runs `prove -I perl/lib -r perl/t` with `RICEMATH_STEAM_LIB` and `RICEMATH_STEAM_RESULTS` set.
- `perl/t/20-docs.t` checks every exported name against the function table, runs the Quick start script and each example of this page, and compares the printed text with the page. `perl/t/21-dist.t` copies `perl/` to a temporary folder, checks MANIFEST, and runs `perl Makefile.PL`, `make distcheck` and `make dist`.
- Licence files: [LICENSE-MIT](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Additional double precision functions

These functions expose the requested C entry points in f64. Existing f32 calls are unchanged.

### `function_count`

- **In plain words:** The C function table determines the count.
- **Call:** `function_count(no arguments)`.
- **Inputs:** `no arguments`.
- **Result:** number of native batch functions.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(function_count);
  printf "%.9g\n", function_count();
  ```

  ```text
  45
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `function_id`

- **In plain words:** Looks up the native function table.
- **Call:** `function_id(name)`.
- **Inputs:** `name`.
- **Result:** integer id; -4 for an unknown name.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(function_id);
  printf "%.9g\n", function_id("saturation_pressure");
  ```

  ```text
  2
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `function_shape`

- **In plain words:** Reads the native table; an unknown id throws.
- **Call:** `function_shape(id)`.
- **Inputs:** `id`.
- **Result:** array reference [input count, output count].
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(function_shape);
  printf "%.9g\n", function_shape(0)->[0];
  ```

  ```text
  1
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `call_batch`

- **In plain words:** Each input column has rows values or one broadcast value. Outputs are columns in C order. Bad rows have NaN outputs and a nonzero status. Invalid shape throws.
- **Call:** `call_batch(function, rows, input columns)`.
- **Inputs:** `function, rows, input columns`.
- **Result:** hash reference with outputs and row_status.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(call_batch);
  printf "%.9g\n", call_batch("saturation_pressure", 2, [[300,400]])->{row_status}[0];
  ```

  ```text
  0
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `call_batch_stats`

- **In plain words:** Options: column (default 0), first_row (default 0), limits (up to 16), histogram [bins, low, high], groups (ids indexed by absolute row), n_groups (up to 64). The stats record has summary, below, at_or_above, bin_counts, hist_below, hist_above and groups. Summary has count, failed, mean, variance, std_dev, min, max, has_min, has_max, min_row and max_row. Keep native and buffers private for merging.
- **Call:** `call_batch_stats(function, rows, input columns, options)`.
- **Inputs:** `function, rows, input columns, options`.
- **Result:** batch hash with an additional stats record.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(call_batch_stats);
  printf "%.9g\n", call_batch_stats("saturation_pressure", 2, [[300,400]], {})->{stats}{summary}{count};
  ```

  ```text
  2
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `summary_merge`

- **In plain words:** Accepts summary records returned by call_batch_stats; combines the native running state. Invalid records throw.
- **Call:** `summary_merge(target, other)`.
- **Inputs:** `target, other`.
- **Result:** the target summary, updated in place.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(call_batch_stats summary_merge);
  printf "%.9g\n", summary_merge(call_batch_stats("saturation_pressure",1,[[300]],{})->{stats}{summary},call_batch_stats("saturation_pressure",1,[[400]],{first_row=>1})->{stats}{summary})->{count};
  ```

  ```text
  2
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `stats_merge`

- **In plain words:** Accepts records returned by call_batch_stats with equal limits, histogram and group shapes. Shape mismatch throws. Use first_row to preserve absolute row numbers for chunks.
- **Call:** `stats_merge(target, other)`.
- **Inputs:** `target, other`.
- **Result:** the target statistics record, updated in place.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(call_batch_stats stats_merge);
  printf "%.9g\n", stats_merge(call_batch_stats("saturation_pressure",1,[[300]],{})->{stats},call_batch_stats("saturation_pressure",1,[[400]],{first_row=>1})->{stats})->{summary}{count};
  ```

  ```text
  2
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `ionization_pkw`

- **In plain words:** Temperature in K; density in kg/m³. Calls the C ionization equation. Invalid inputs throw.
- **Call:** `ionization_pkw(t, rho)`.
- **Inputs:** `t, rho`.
- **Result:** pKw.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(ionization_pkw);
  printf "%.9g\n", ionization_pkw(300,1000);
  ```

  ```text
  13.9066723
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `ionization_pkw_pt`

- **In plain words:** Pressure in MPa and temperature in K. Density comes from the native state solver. Invalid inputs throw.
- **Call:** `ionization_pkw_pt(p, t)`.
- **Inputs:** `p, t`.
- **Result:** pKw.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(ionization_pkw_pt);
  printf "%.9g\n", ionization_pkw_pt(0.1,300);
  ```

  ```text
  13.9336545
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `ionization_pkw_saturated_liquid`

- **In plain words:** Temperature in K; evaluates the native saturated-liquid density. Invalid inputs throw.
- **Call:** `ionization_pkw_saturated_liquid(t)`.
- **Inputs:** `t`.
- **Result:** pKw.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(ionization_pkw_saturated_liquid);
  printf "%.9g\n", ionization_pkw_saturated_liquid(300);
  ```

  ```text
  13.9339928
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `neutral_ph`

- **In plain words:** Pressure in MPa and temperature in K. Returns half the native pKw. Invalid inputs throw.
- **Call:** `neutral_ph(p, t)`.
- **Inputs:** `p, t`.
- **Result:** neutral pH.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(neutral_ph);
  printf "%.9g\n", neutral_ph(0.1,300);
  ```

  ```text
  6.96682725
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `pressures_ts`

- **In plain words:** Temperature in K, entropy in kJ/(kg K). The second value is NaN when there is one root. Invalid inputs throw.
- **Call:** `pressures_ts(t, s)`.
- **Inputs:** `t, s`.
- **Result:** array reference of two pressures in MPa.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(pressures_ts state_pt);
  printf "%.9g\n", pressures_ts(400,state_pt(3,400)->{s})->[0];
  ```

  ```text
  3
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `property_text`

- **In plain words:** Uses native textual property names, such as H, P and T, and the usual IF97 units. Invalid names or values throw.
- **Call:** `property_text(output, input1, value1, input2, value2)`.
- **Inputs:** `output, input1, value1, input2, value2`.
- **Result:** the selected numeric property.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(property_text);
  printf "%.9g\n", property_text("H","P",3,"T",400);
  ```

  ```text
  534.835436
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `state_hs`

- **In plain words:** Enthalpy in kJ/kg and entropy in kJ/(kg K). Uses the native inverse solver. Ambiguous or invalid inputs throw.
- **Call:** `state_hs(h, s)`.
- **Inputs:** `h, s`.
- **Result:** state hash reference.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(state_hs state_pt);
  printf "%.9g\n", state_hs(state_pt(3,400)->{h},state_pt(3,400)->{s})->{t};
  ```

  ```text
  400
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `state_pv`

- **In plain words:** Pressure in MPa and specific volume in m³/kg. Uses the native inverse solver. Ambiguous or invalid inputs throw.
- **Call:** `state_pv(p, v)`.
- **Inputs:** `p, v`.
- **Result:** state hash reference.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(state_pt state_pv);
  printf "%.9g\n", state_pv(3,state_pt(3,400)->{v})->{t};
  ```

  ```text
  400
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `state_px`

- **In plain words:** Pressure in MPa and vapor mass fraction from 0 to 1. Uses the native saturation mixture. Invalid inputs throw.
- **Call:** `state_px(p, x)`.
- **Inputs:** `p, x`.
- **Result:** state hash reference.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(state_px);
  printf "%.9g\n", state_px(1,0.5)->{t};
  ```

  ```text
  453.035632
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `state_trho`

- **In plain words:** Temperature in K and density in kg/m³. Uses the native inverse solver. Ambiguous or invalid inputs throw.
- **Call:** `state_trho(t, rho)`.
- **Inputs:** `t, rho`.
- **Result:** state hash reference.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(state_pt state_trho);
  printf "%.9g\n", state_trho(400,state_pt(3,400)->{rho})->{p};
  ```

  ```text
  3
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `state_ts`

- **In plain words:** Temperature in K and entropy in kJ/(kg K). Ambiguity throws with both pressure roots in the error detail.
- **Call:** `state_ts(t, s)`.
- **Inputs:** `t, s`.
- **Result:** state hash reference.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(state_pt state_ts);
  printf "%.9g\n", state_ts(400,state_pt(3,400)->{s})->{p};
  ```

  ```text
  3
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `state_tv`

- **In plain words:** Temperature in K and specific volume in m³/kg. Uses the native inverse solver. Ambiguous or invalid inputs throw.
- **Call:** `state_tv(t, v)`.
- **Inputs:** `t, v`.
- **Result:** state hash reference.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(state_pt state_tv);
  printf "%.9g\n", state_tv(400,state_pt(3,400)->{v})->{p};
  ```

  ```text
  3
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `state_tx`

- **In plain words:** Temperature in K and vapor mass fraction from 0 to 1. Uses the native saturation mixture. Invalid inputs throw.
- **Call:** `state_tx(t, x)`.
- **Inputs:** `t, x`.
- **Result:** state hash reference.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(state_tx);
  printf "%.9g\n", state_tx(400,0.5)->{p};
  ```

  ```text
  0.245753186
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `steam_state`

- **In plain words:** Pressure in MPa and temperature in K. Includes phase, region, state, viscosity, thermal_conductivity, saturation_temperature, saturation_pressure and difference_to_saturation. Absent optional fields are undef. The nested state has p, t, rho, v, u, h, s, cp, cv and w. Invalid inputs throw.
- **Call:** `steam_state(p, t)`.
- **Inputs:** `p, t`.
- **Result:** whole-state hash reference.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(steam_state);
  printf "%.9g\n", steam_state(3,400)->{region};
  ```

  ```text
  1
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units.

### `thermal_conductivity`

- **In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.
- **Call:** `thermal_conductivity(p, t)`.
- **Inputs:** `p, t`.
- **Result:** conductivity in W/(m K), or an uncertain record.
- **Errors:** Native input and range errors use the existing Perl exceptions; bulk shape errors throw a message with the native code.
- **Example:**

  ```perl
  use Math::RiceMath::Steam qw(thermal_conductivity);
  printf "%.9g\n", thermal_conductivity(3,400);
  ```

  ```text
  0.684559683
  ```

- **Method:** Calls the corresponding C entry point and keeps its numerical method and units. Includes the native critical enhancement. A number mixed with a {value, std_dev} record uses independent-input propagation and returns value, std_dev and gradient; all-exact records have zero standard deviation. Invalid inputs throw.
