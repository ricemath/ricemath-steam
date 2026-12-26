!> The examples of fortran/README.md, one for each group of functions. Each call must give status 0.
program pages
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_steam
  implicit none
  type(rm_steam_state) :: st, liquid, vapor
  type(rm_steam_error_detail) :: detail
  real(c_double) :: x, y, z, k
  integer(c_int32_t) :: status, zone
  integer :: failures
  failures = 0

  ! States: zone, state of a point, state on the boiling line.
  status = rm_steam_region_of(3.0_c_double, 300.0_c_double, zone, detail)
  call expect(status == 0 .and. zone == RM_STEAM_REGION_1, "region_of")
  print '(a,i0)', "zone: ", zone
  status = rm_steam_region1(3.0_c_double, 300.0_c_double, st, detail)
  call expect(status == 0, "region1")
  print '(a,f10.4)', "enthalpy kJ/kg: ", st%h
  status = rm_steam_region2(0.0035_c_double, 300.0_c_double, st, detail)
  call expect(status == 0, "region2")
  status = rm_steam_region2_metastable(0.1_c_double, 372.0_c_double, st, detail)
  call expect(status == 0, "region2_metastable")
  status = rm_steam_region3(500.0_c_double, 650.0_c_double, st, detail)
  call expect(status == 0, "region3")
  status = rm_steam_region5(0.5_c_double, 1500.0_c_double, st, detail)
  call expect(status == 0, "region5")
  status = rm_steam_state_pt(3.0_c_double, 300.0_c_double, st, detail)
  call expect(status == 0, "state_pt")
  status = rm_steam_saturated_liquid(373.15_c_double, liquid, detail)
  call expect(status == 0, "saturated_liquid")
  status = rm_steam_saturated_vapor(373.15_c_double, vapor, detail)
  call expect(status == 0, "saturated_vapor")
  call expect(liquid%rho > vapor%rho, "liquid is denser than vapor")
  print '(a,f10.4,a,f10.4)', "liquid and vapor density kg/m^3: ", liquid%rho, " ", vapor%rho

  ! Boundaries: saturation line and B23 line.
  status = rm_steam_saturation_pressure(373.15_c_double, x, detail)
  call expect(status == 0, "saturation_pressure")
  status = rm_steam_saturation_temperature(x, y, detail)
  call expect(status == 0 .and. abs(y - 373.15_c_double) < 1.0e-6_c_double, "round trip")
  print '(a,f10.6)', "saturation pressure MPa: ", x
  status = rm_steam_b23_temperature(50.0_c_double, y, detail)
  call expect(status == 0, "b23_temperature")
  status = rm_steam_b23_pressure(y, z, detail)
  call expect(status == 0 .and. abs(z - 50.0_c_double) < 1.0e-6_c_double, "b23_pressure")
  print '(a,f10.4)', "B23 temperature K: ", y

  ! Transport: density from the state, then three transport values.
  status = rm_steam_viscosity(st%rho, 300.0_c_double, x, detail)
  call expect(status == 0, "viscosity")
  status = rm_steam_thermal_conductivity(20.0_c_double, 620.0_c_double, k, detail)
  call expect(status == 0, "thermal_conductivity")
  status = rm_steam_thermal_conductivity_background(st%rho, 300.0_c_double, y, detail)
  call expect(status == 0, "thermal_conductivity_background")
  status = rm_steam_thermal_conductivity_rho_t(222.0_c_double, 647.35_c_double, z, detail)
  call expect(status == 0 .and. z > 0.0_c_double, "thermal_conductivity_rho_t")
  print '(a,es12.5)', "viscosity Pa s: ", x
  print '(a,es12.5)', "conductivity W/(m K): ", k

  ! Surface and optical values.
  status = rm_steam_surface_tension(373.15_c_double, x, detail)
  call expect(status == 0, "surface_tension")
  status = rm_steam_dielectric_constant(300.0_c_double, st%rho, y, detail)
  call expect(status == 0, "dielectric_constant")
  status = rm_steam_refractive_index(300.0_c_double, st%rho, 0.589_c_double, z, detail)
  call expect(status == 0, "refractive_index")
  print '(a,es12.5)', "surface tension N/m: ", x
  print '(a,f10.5)', "dielectric constant: ", y
  print '(a,f10.5)', "refractive index: ", z

  if (failures /= 0) error stop "page examples failed"
  print '(a)', "pages ok"

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(a)', "FAILED: " // what
    end if
  end subroutine expect
end program pages
