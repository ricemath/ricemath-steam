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
