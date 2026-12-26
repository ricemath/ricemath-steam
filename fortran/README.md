# Fortran library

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

## Bulk call for a column

`code = steam_bulk("saturation_pressure", t, [n], p, status)` runs a function on a whole column with one
call into the C library; `status(i)` is 0 for a good row. A bad row has NaN results. See
[docs/guide/bulk-data.md](../docs/guide/bulk-data.md).

## Inputs with an uncertainty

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

Uncertain forms exist today for `rm_steam_surface_tension`, `rm_steam_saturation_pressure` and
`rm_steam_saturation_temperature`. The other in-scope procedures follow in later releases.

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
