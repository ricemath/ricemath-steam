program steam_example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_steam
  implicit none
  type(rm_steam_state) :: st
  type(rm_steam_error_detail) :: detail
  integer(c_int32_t) :: status

  status = rm_steam_state_pt(3.0_c_double, 300.0_c_double, st, detail)
  if (status == 0) then
    print '(a,f10.4)', "density kg/m^3: ", st%rho
    print '(a,f10.4)', "enthalpy kJ/kg: ", st%h
  end if

  status = rm_steam_state_pt(-1.0_c_double, 300.0_c_double, st, detail)
  if (status /= 0) then
    print '(a,a,a,a)', "error: ", steam_kind_name(status), ", argument ", steam_field_name(detail)
  end if
end program steam_example
