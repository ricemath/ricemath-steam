# Fortran library

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

`fortran/src/ricemath_steam.f90` is the Fortran binding of the ricemath steam C library. A call
returns a status: 0 is success, else an error (`steam_kind`, `steam_kind_name`, `steam_field_name`
and `steam_reason` read it).

## Plain calls

```fortran
use ricemath_steam
type(rm_steam_error_detail) :: detail
real(c_double) :: tension
integer(c_int32_t) :: status
status = rm_steam_surface_tension(373.15_c_double, tension, detail)
```

`status` is 0 and `tension` is the surface tension in N/m. Build and run the tests with
`bash tools/fortran_check.sh` from the repository root (gfortran and the C library are needed).

## Example

A complete program. It is the file `fortran/examples/steam_example.f90`, and the two are equal. It calls three
functions, prints the results and shows how an error is read. Save it as `steam_example.f90`, build the C
library with `cargo build --release -p ricemath-steam-capi` from the repository root, then compile and run it:

```fortran
program steam_example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_steam
  implicit none
  type(rm_steam_state) :: st
  type(rm_steam_error_detail) :: detail
  real(c_double) :: psat, tension
  integer(c_int32_t) :: status

  status = rm_steam_saturation_pressure(373.15_c_double, psat, detail)
  print '(a,f10.6)', "saturation pressure MPa: ", psat
  status = rm_steam_surface_tension(373.15_c_double, tension, detail)
  print '(a,es12.5)', "surface tension N/m: ", tension
  status = rm_steam_state_pt(3.0_c_double, 300.0_c_double, st, detail)
  print '(a,f10.4)', "enthalpy kJ/kg: ", st%h
  status = rm_steam_state_pt(-1.0_c_double, 300.0_c_double, st, detail)
  if (status /= 0) then
    print '(a,a,a,a)', "error: ", steam_kind_name(status), ", argument ", steam_field_name(detail)
  end if
end program steam_example
```

The output of the program:

```text
saturation pressure MPa:   0.101418
surface tension N/m:  5.89119E-02
enthalpy kJ/kg:   115.3313
error: invalid_input, argument p
```

The command that compiles and runs it (gfortran is needed):

```bash
gfortran -I . -o steam_example fortran/src/ricemath_steam.f90 steam_example.f90 target/release/libricemath_steam_capi.a -lm -ldl -lpthread && ./steam_example
```

The last line of the error is the status that `steam_kind_name` gives (`invalid_input`) and the name of the
argument that `steam_field_name` gives (`p`), because the pressure is -1 MPa.

## Functions

The page lists each function of the library that this binding has, in the order of the [function pages](https://github.com/ricemath/ricemath-steam/blob/main/docs/pages/functions.md). Each name is `rm_steam_` and the name of the function. Each function also has an `_f32` form (`real(c_float)`) and a form with an uncertainty (see below).

### region1

**In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.

**Call:** `status = rm_steam_region1(p, t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: p
  real(c_double), value :: t
  type(rm_steam_state), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 100
- `t`: temperature in K, from 273.15 to 623.15

**Result:** In `out`, a `type(rm_steam_state)` with the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv` and `w`. A `State` with density, energy, enthalpy, entropy, heat capacities and speed of sound.

**Errors:** `status` is 0 on success. It fails when: an input is NaN, infinite or not more than 0 (`RM_STEAM_INVALID_INPUT`), an input is outside its range (`RM_STEAM_OUT_OF_RANGE`), or the result is not a finite number (`RM_STEAM_NO_VALUE`). The function does not check that the water is really liquid. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### region2

**In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.

**Call:** `status = rm_steam_region2(p, t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: p
  real(c_double), value :: t
  type(rm_steam_state), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 100
- `t`: temperature in K, from 273.15 to 1073.15

**Result:** In `out`, a `type(rm_steam_state)` with the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv` and `w`. A `State` with density, energy, enthalpy, entropy, heat capacities and speed of sound.

**Errors:** `status` is 0 on success. It fails when: an input is NaN, infinite or not more than 0 (`RM_STEAM_INVALID_INPUT`), an input is outside its range (`RM_STEAM_OUT_OF_RANGE`), or the result is not a finite number (`RM_STEAM_NO_VALUE`). The function does not check that the water is really steam. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### region2_metastable

**In plain words:** Tells you the state of single-phase metastable vapor below saturation.

**Call:** `status = rm_steam_region2_metastable(p, t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: p
  real(c_double), value :: t
  type(rm_steam_state), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:** `p` in MPa, 0.000611657 to 10 inclusive; `t` in K, from the 5% equilibrium moisture line to saturation inclusive. Either f32 or f64; computations use f64 and round once.

**Result:** In `out`, a `type(rm_steam_state)` with the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv` and `w`. A `State` with the same fields and units as `region2`.

**Errors:** `status` is 0 on success. It fails when: inputs are nonpositive or nonfinite (`RM_STEAM_INVALID_INPUT`), outside the pressure or temperature domain (`RM_STEAM_OUT_OF_RANGE`), or a result is nonfinite (`RM_STEAM_NO_VALUE`). Checks report `p` before `t`. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### region3

**In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.

**Call:** `status = rm_steam_region3(rho, t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: rho
  real(c_double), value :: t
  type(rm_steam_state), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `rho`: density in kg/m³, more than 0
- `t`: temperature in K, from 623.15 to 863.15

**Result:** In `out`, a `type(rm_steam_state)` with the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv` and `w`. A `State`. Its pressure `p` is the pressure that the equation gives.

**Errors:** `status` is 0 on success. It fails when: an input is NaN, infinite or not more than 0 (`RM_STEAM_INVALID_INPUT`), an input is outside its range (`RM_STEAM_OUT_OF_RANGE`), or the result is not a finite number (`RM_STEAM_NO_VALUE`). The function does not check the zone boundaries. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### region5

**In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.

**Call:** `status = rm_steam_region5(p, t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: p
  real(c_double), value :: t
  type(rm_steam_state), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 50
- `t`: temperature in K, from 1073.15 to 2273.15

**Result:** In `out`, a `type(rm_steam_state)` with the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv` and `w`. A `State` with density, energy, enthalpy, entropy, heat capacities and speed of sound.

**Errors:** `status` is 0 on success. It fails when: an input is NaN, infinite or not more than 0 (`RM_STEAM_INVALID_INPUT`), an input is outside its range (`RM_STEAM_OUT_OF_RANGE`), or the result is not a finite number (`RM_STEAM_NO_VALUE`). Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### region_of

**In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.

**Call:** `status = rm_steam_region_of(p, t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: p
  real(c_double), value :: t
  integer(c_int32_t), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 100 (at most 50 when `t` is above 1073.15)
- `t`: temperature in K, from 273.15 to 2273.15

**Result:** In `out`, an `integer(c_int32_t)` with the code of the zone: `RM_STEAM_REGION_1`, `RM_STEAM_REGION_2`, `RM_STEAM_REGION_3` or `RM_STEAM_REGION_5`.

**Errors:** `status` is 0 on success. It fails when: an input is NaN, infinite or not more than 0, or an input is outside its range. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### state_pt

**In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.

**Call:** `status = rm_steam_state_pt(p, t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: p
  real(c_double), value :: t
  type(rm_steam_state), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `p`: pressure in MPa, more than 0 and at most 100 (at most 50 when `t` is above 1073.15)
- `t`: temperature in K, from 273.15 to 2273.15

**Result:** In `out`, a `type(rm_steam_state)` with the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv` and `w`. A `State`.

**Errors:** `status` is 0 on success. It fails when: an input is NaN, infinite or not more than 0, an input is outside its range, or the point is in region 3. Region 3 needs the density, so use `region3` for it. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### saturated_liquid

**In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.

**Call:** `status = rm_steam_saturated_liquid(t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: t
  type(rm_steam_state), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `t`: temperature in K, from 273.15 to 623.15

**Result:** In `out`, a `type(rm_steam_state)` with the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv` and `w`. A `State` of the liquid on the saturation line.

**Errors:** `status` is 0 on success. It fails when: `t` is NaN, infinite or not more than 0, or `t` is outside its range. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### saturated_vapor

**In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.

**Call:** `status = rm_steam_saturated_vapor(t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: t
  type(rm_steam_state), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `t`: temperature in K, from 273.15 to 623.15

**Result:** In `out`, a `type(rm_steam_state)` with the fields `p`, `t`, `rho`, `v`, `u`, `h`, `s`, `cp`, `cv` and `w`. A `State` of the steam on the saturation line.

**Errors:** `status` is 0 on success. It fails when: `t` is NaN, infinite or not more than 0, or `t` is outside its range. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### saturation_pressure

**In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.

**Call:** `status = rm_steam_saturation_pressure(t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: t
  real(c_double), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `t`: temperature in K, from 273.15 to 647.096

**Result:** In `out`, a `real(c_double)`. The pressure in MPa.

**Errors:** `status` is 0 on success. It fails when: `t` is NaN, infinite or not more than 0, or `t` is outside its range. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### saturation_temperature

**In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.

**Call:** `status = rm_steam_saturation_temperature(p, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: p
  real(c_double), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `p`: pressure in MPa, from 0.000611212 to 22.064

**Result:** In `out`, a `real(c_double)`. The temperature in K.

**Errors:** `status` is 0 on success. It fails when: `p` is NaN, infinite or not more than 0, or `p` is outside its range. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### b23_pressure

**In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.

**Call:** `status = rm_steam_b23_pressure(t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: t
  real(c_double), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `t`: temperature in K, from 623.15 to 863.15

**Result:** In `out`, a `real(c_double)`. The pressure in MPa.

**Errors:** `status` is 0 on success. It fails when: `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### b23_temperature

**In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.

**Call:** `status = rm_steam_b23_temperature(p, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: p
  real(c_double), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `p`: pressure in MPa, from 16.5291643 to 100

**Result:** In `out`, a `real(c_double)`. The temperature in K.

**Errors:** `status` is 0 on success. It fails when: `p` is NaN, infinite or not more than 0, `p` is outside its range, or the result is not finite. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### viscosity

**In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.

**Call:** `status = rm_steam_viscosity(rho, t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: rho
  real(c_double), value :: t
  real(c_double), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `rho`: density in kg/m³, 0 or more
- `t`: temperature in K, from 273.15 to 1173.15

**Result:** In `out`, a `real(c_double)`. The viscosity in Pa s (the industrial form of the IAPWS release).

**Errors:** `status` is 0 on success. It fails when: `rho` is NaN, infinite or negative, `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### thermal_conductivity_background

**In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.

**Call:** `status = rm_steam_thermal_conductivity_background(rho, t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: rho
  real(c_double), value :: t
  real(c_double), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `rho`: density in kg/m³, 0 or more
- `t`: temperature in K, from 273.15 to 1173.15

**Result:** In `out`, a `real(c_double)`. The thermal conductivity in W/(m K).

**Errors:** `status` is 0 on success. It fails when: `rho` is NaN, infinite or negative, `t` is NaN, infinite or not more than 0, `t` is outside its range, or the result is not finite. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### thermal_conductivity

**In plain words:** Tells you how well water or steam carries heat, when you know its pressure and temperature. It includes the extra effect near the critical point, so use it instead of `thermal_conductivity_background` when the state can be near 647 K and 22 MPa.

**Call:** `status = rm_steam_thermal_conductivity(p, t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: p
  real(c_double), value :: t
  real(c_double), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `p`: pressure in MPa, more than 0 (up to 100 MPa below 1073.15 K, 50 MPa above)
- `t`: temperature in K, from 273.15 to 1173.15

**Result:** In `out`, a `real(c_double)`. The thermal conductivity in W/(m K). Example: 20 MPa and 620 K give 0.481485 W/(m K).

**Errors:** `status` is 0 on success. It fails when: `p` or `t` is NaN, infinite or not more than 0, a value is outside its range, or the result is not finite. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### thermal_conductivity_rho_t

**In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).

**Call:** `status = rm_steam_thermal_conductivity_rho_t(rho, t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: rho
  real(c_double), value :: t
  real(c_double), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `rho`: density in kg/m³, more than 0
- `t`: temperature in K, within region 3

**Result:** In `out`, a `real(c_double)`. The thermal conductivity in W/(m K). Example: 222 kg/m³ and 647.35 K give 0.366879 W/(m K).

**Errors:** `status` is 0 on success. It fails when: `rho` is NaN, infinite or not more than 0, the state is outside region 3, or the result is not finite. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### surface_tension

**In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.

**Call:** `status = rm_steam_surface_tension(t, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: t
  real(c_double), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:**
- `t`: temperature in K, from 273.15 to 647.096

**Result:** In `out`, a `real(c_double)`. The surface tension in N/m. It is zero at 647.096 K.

**Errors:** `status` is 0 on success. It fails when: `t` is NaN, infinite or not more than 0, or `t` is outside its range. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### dielectric_constant

**In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.

**Call:** `status = rm_steam_dielectric_constant(t, rho, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: t
  real(c_double), value :: rho
  real(c_double), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:** Temperature `t` in K, from 238 to 873, and mass density `rho` in kg/m³, from 0 to 1300. The density limit is a crate bound; the IAPWS release states a pressure limit of 1000 MPa. Density and temperature alone do not check that pressure limit.

**Result:** In `out`, a `real(c_double)`. The static dielectric constant (relative permittivity), without units. At zero density it is 1.

**Errors:** `status` is 0 on success. It fails when: an input is NaN or infinite, `t` is not positive, or `rho` is negative (`RM_STEAM_INVALID_INPUT`); an input is outside the stated bounds (`RM_STEAM_OUT_OF_RANGE`); or the result is not finite (`RM_STEAM_NO_VALUE`). Input errors name `t` or `rho`, checked in that order. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

### refractive_index

**In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.

**Call:** `status = rm_steam_refractive_index(t, rho, wavelength, out, detail)`. The function result `status` is `integer(c_int32_t)`. The arguments are:

```fortran
  real(c_double), value :: t
  real(c_double), value :: rho
  real(c_double), value :: wavelength
  real(c_double), intent(out) :: out
  type(rm_steam_error_detail), intent(inout) :: detail
```

**Inputs:** Temperature `t` in K, from 261.15 to 773.15; mass density `rho` in kg/m³, from 0 to 1060; and vacuum wavelength `wavelength` in micrometres, from 0.2 to 1.1.

**Result:** In `out`, a `real(c_double)`. The refractive index relative to vacuum, without units. At zero density it is 1.

**Errors:** `status` is 0 on success. It fails when: an input is NaN or infinite, `t` or `wavelength` is not positive, or `rho` is negative (`RM_STEAM_INVALID_INPUT`); an input is outside the stated bounds (`RM_STEAM_OUT_OF_RANGE`); or the result is not finite (`RM_STEAM_NO_VALUE`). Input errors name `t`, `rho` or `wavelength`, checked in that order. Read the status with `steam_kind_name(status)`, `steam_field_name(detail)` and `steam_reason(detail)`.

Not in this language: `b23_pressure_batch`, `b23_temperature_batch`, `saturation_pressure_batch`, `saturation_temperature_batch`, `batch_kernel`.

### State pairs, ionization, property calls and merge

Each function returns a status like the functions above (0 is success) and is replayed by `fortran/test/pairs.f90` from `tests/data/state_pairs.tsv` and `tests/data/ionization_reference.tsv`.

- `rm_steam_state_px(p, x, out, detail)`, `rm_steam_state_tx(t, x, out, detail)`, `rm_steam_state_tv(t, v, out, detail)`, `rm_steam_state_trho(t, rho, out, detail)`, `rm_steam_state_pv(p, v, out, detail)`, `rm_steam_state_hs(h, s, out, detail)`, `rm_steam_state_ts(t, s, out, detail)`: the whole state (`rm_steam_state`) from the pair.
- `rm_steam_pressures_ts(t, s, out, detail)`: `out(2)` holds the pressures at (t, s); `out(2)` is NaN when there is one root.
- `rm_steam_ionization_pkw(t, rho, out, detail)`, `rm_steam_ionization_pkw_pt(p, t, out, detail)`, `rm_steam_ionization_pkw_saturated_liquid(t, out, detail)`, `rm_steam_neutral_ph(p, t, out, detail)`: pKw and the neutral pH, a `real(c_double)`.
- `rm_steam_property(output, input1, value1, input2, value2, out, detail)` takes the property codes of the C header; `rm_steam_property_text` takes the names as Fortran strings.
- `rm_steam_function_count()` gives the number of bulk functions; `rm_steam_summary_merge(target, other)` adds the second `steam_summary` to the first (0, or -5 for different shapes).

## Examples

The examples use `use, intrinsic :: iso_c_binding, only: c_double, c_int32_t` and `use ricemath_steam`.
The program `fortran/test/pages.f90` runs all of them. The output is the output of that program.

**States.** Find the zone, then the state of the water, then the two sides of the boiling line.

```fortran
type(rm_steam_state) :: st, liquid, vapor
type(rm_steam_error_detail) :: detail
integer(c_int32_t) :: status, zone
status = rm_steam_region_of(3.0_c_double, 300.0_c_double, zone, detail)
status = rm_steam_region1(3.0_c_double, 300.0_c_double, st, detail)
status = rm_steam_saturated_liquid(373.15_c_double, liquid, detail)
status = rm_steam_saturated_vapor(373.15_c_double, vapor, detail)
print '(a,i0)', "zone: ", zone
print '(a,f10.4)', "enthalpy kJ/kg: ", st%h
print '(a,f10.4,a,f10.4)', "liquid and vapor density kg/m^3: ", liquid%rho, " ", vapor%rho
```

```text
zone: 1
enthalpy kJ/kg:   115.3313
liquid and vapor density kg/m^3:   958.3543     0.5981
```

**Boundaries.** Read the saturation pressure and the B23 temperature.

```fortran
real(c_double) :: x, y
status = rm_steam_saturation_pressure(373.15_c_double, x, detail)
status = rm_steam_b23_temperature(50.0_c_double, y, detail)
print '(a,f10.6)', "saturation pressure MPa: ", x
print '(a,f10.4)', "B23 temperature K: ", y
```

```text
saturation pressure MPa:   0.101418
B23 temperature K:   760.6884
```

**Transport values.** Use the density of a state for the viscosity.

```fortran
real(c_double) :: x, k
status = rm_steam_state_pt(3.0_c_double, 300.0_c_double, st, detail)
status = rm_steam_viscosity(st%rho, 300.0_c_double, x, detail)
status = rm_steam_thermal_conductivity(20.0_c_double, 620.0_c_double, k, detail)
print '(a,es12.5)', "viscosity Pa s: ", x
print '(a,es12.5)', "conductivity W/(m K): ", k
```

```text
viscosity Pa s:  8.53493E-04
conductivity W/(m K):  4.81485E-01
```

**Surface and optical values.** The refractive index takes the wavelength in micrometres.

```fortran
real(c_double) :: x, y, z
status = rm_steam_surface_tension(373.15_c_double, x, detail)
status = rm_steam_dielectric_constant(300.0_c_double, st%rho, y, detail)
status = rm_steam_refractive_index(300.0_c_double, st%rho, 0.589_c_double, z, detail)
print '(a,es12.5)', "surface tension N/m: ", x
print '(a,f10.5)', "dielectric constant: ", y
print '(a,f10.5)', "refractive index: ", z
```

```text
surface tension N/m:  5.89119E-02
dielectric constant:   77.85479
refractive index:    1.33309
```

## Bulk call for a column

`code = steam_bulk("saturation_pressure", t, [n], p, status)` runs a function on a whole column with one
call into the C library; `status(i)` is 0 for a good row. A bad row has NaN results. See
[docs/guide/bulk-data.md](../docs/guide/bulk-data.md).

Statistics are optional arguments of `steam_bulk`: `summary=.true.`, `limits=lim`,
`histogram=[low, high, bins]`, `groups=ids`, `values=.false.`, `column`, `first_row` and the result
`stats=st` (type `steam_statistics`, with the named fields `summary`, `limits`, `below`,
`at_or_above`, `bin_counts`, `hist_below`, `hist_above` and `groups`). The library makes them in the one
call. `code = steam_stats_merge(a, b)` joins `b` into `a` (the shapes must be equal, else -5). A call
with none of these arguments does not change.

## Inputs with an uncertainty
The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md) says when to use this, what `std_dev` means and how a warning looks.

Give each input as one `measured` (`value`, `std_dev`), in the order of the plain procedure. The
same name now also takes `measured` and gives a `measured_out`. The plain call and the uncertain
call side by side:

```fortran
type(measured_out) :: u
status = rm_steam_surface_tension(373.15_c_double, tension, detail)
status = rm_steam_surface_tension(measured(373.15_c_double, 0.5_c_double), u, detail)
```

`u%value` has the same bits as `tension`. `u%std_dev` is the standard deviation of the result,
`u%gradient(1)` the gradient by input, `u%note` the note. A `std_dev` of 0 is an exact input. A
`std_dev` that is negative, infinite or not a number gives status kind `invalid_std_dev`, and
`steam_reason(detail)` names `std_dev`. An optional last argument is the correlation matrix
(identity when absent).

How to read the note: `steam_note_text(u)` is empty when all is normal. It is `near_limit: t`
when the nominal value plus or minus two standard deviations of input `t` leaves the range; the
result is complete and the status is 0. It is `unavailable: <reason>` when the output has no safe
`std_dev`; its value and `std_dev` are then not a number.

Plain calls do not change.

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md) says when to use this, what `std_dev` means and how a warning looks.

Each function in the list below has a form with an uncertainty. The batch functions are not in
this binding, so they have no such form.

### Functions with a form for inputs with an uncertainty

Each function of the C uncertainty header has a `measured` form through the generic name of the
plain procedure: `b23_pressure`, `b23_temperature`, `dielectric_constant`, `quality_ph`,
`quality_ps`, `refractive_index`, `region1`, `region2`, `region2_metastable`, `region3`,
`region3_pt`, `region5`, `region5_ph`, `region5_ps`, `region5_thermal_coefficients`,
`saturated_liquid`, `saturated_liquid_region3`, `saturated_vapor`, `saturated_vapor_region3`,
`saturation_pressure`, `saturation_pressure_slope`, `saturation_temperature`,
`saturation_temperature_slope`, `state_ph`, `state_ps`, `state_pt`, `surface_tension`,
`thermal_coefficients_pt`, `thermal_conductivity`, `thermal_conductivity_background`,
`thermal_conductivity_rho_t`, `vaporization_enthalpy`, `viscosity` and `wet_properties_px`.

A function with more than one output (for example `region5` with 10 outputs) gives an array of
`measured_out`: declare `type(measured_out) :: u(10)`. The array must have at least as many
elements as the function has outputs; if it is shorter, the status is `invalid_input`. A
correlation matrix must have one row and one column for each input; else the status is
`invalid_input`. The `_f32` forms with an uncertainty are not in this binding; use the f64 forms.

## Release notes

- The Fortran page now has a section for each function of the binding.

The [full change log](https://github.com/ricemath/ricemath-steam/blob/main/CHANGELOG.md) has the rest.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
