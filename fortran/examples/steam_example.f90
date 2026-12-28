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
