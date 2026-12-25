!> Uncertain forms of the generated list: the reference table, bad std_dev, a short output array and a
!> bad correlation matrix. The names follow SPEC of tools/fortran/gen_uncertain.py.
program uncertain_more
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_steam
  implicit none
  integer, parameter :: n_names = 31
  character(len=32), parameter :: all_names(n_names) = [character(len=32) :: "b23_pressure", "b23_temperature", "dielectric_constant", "refractive_index", "quality_ph", "quality_ps", "region1", "region2", "region3", "region2_metastable", "region3_pt", "region5", "region5_ph", "region5_ps", "region5_thermal_coefficients", "saturated_liquid", "saturated_liquid_region3", "saturated_vapor", "saturated_vapor_region3", "saturation_pressure_slope", "saturation_temperature_slope", "state_ph", "state_ps", "state_pt", "thermal_coefficients_pt", "thermal_conductivity", "thermal_conductivity_background", "thermal_conductivity_rho_t", "vaporization_enthalpy", "viscosity", "wet_properties_px"]
  integer :: failures
  failures = 0
  call check_reference()
  call check_bad_std_dev()
  call check_short_output()
  call check_bad_corr()
  if (failures /= 0) error stop "uncertain_more tests failed"
  print '(a)', "uncertain_more ok"

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(a)', "FAILED: " // what
    end if
  end subroutine expect

  !> The number of inputs of a function: the width of its input list in the table.
  function call_by_name(name, x, res, detail) result(status)
    character(len=*), intent(in) :: name
    type(measured), intent(in) :: x(:)
    type(measured_out), intent(out) :: res(:)
    type(rm_steam_error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = -1
    select case (name)
    case ("b23_pressure")
      status = rm_steam_b23_pressure(x(1), res(1), detail)
    case ("b23_temperature")
      status = rm_steam_b23_temperature(x(1), res(1), detail)
    case ("dielectric_constant")
      status = rm_steam_dielectric_constant(x(1), x(2), res(1), detail)
    case ("refractive_index")
      status = rm_steam_refractive_index(x(1), x(2), x(3), res(1), detail)
    case ("quality_ph")
      status = rm_steam_quality_ph(x(1), x(2), res(1), detail)
    case ("quality_ps")
      status = rm_steam_quality_ps(x(1), x(2), res(1), detail)
    case ("region1")
      status = rm_steam_region1(x(1), x(2), res(1:10), detail)
    case ("region2")
      status = rm_steam_region2(x(1), x(2), res(1:10), detail)
    case ("region3")
      status = rm_steam_region3(x(1), x(2), res(1:10), detail)
    case ("region2_metastable")
      status = rm_steam_region2_metastable(x(1), x(2), res(1:10), detail)
    case ("region3_pt")
      status = rm_steam_region3_pt(x(1), x(2), res(1:10), detail)
    case ("region5")
      status = rm_steam_region5(x(1), x(2), res(1:10), detail)
    case ("region5_ph")
      status = rm_steam_region5_ph(x(1), x(2), res(1:10), detail)
    case ("region5_ps")
      status = rm_steam_region5_ps(x(1), x(2), res(1:10), detail)
    case ("region5_thermal_coefficients")
      status = rm_steam_region5_thermal_coefficients(x(1), x(2), res(1:3), detail)
    case ("saturated_liquid")
      status = rm_steam_saturated_liquid(x(1), res(1:10), detail)
    case ("saturated_liquid_region3")
      status = rm_steam_saturated_liquid_region3(x(1), res(1:10), detail)
    case ("saturated_vapor")
      status = rm_steam_saturated_vapor(x(1), res(1:10), detail)
    case ("saturated_vapor_region3")
      status = rm_steam_saturated_vapor_region3(x(1), res(1:10), detail)
    case ("saturation_pressure_slope")
      status = rm_steam_saturation_pressure_slope(x(1), res(1), detail)
    case ("saturation_temperature_slope")
      status = rm_steam_saturation_temperature_slope(x(1), res(1), detail)
    case ("state_ph")
      status = rm_steam_state_ph(x(1), x(2), res(1:10), detail)
    case ("state_ps")
      status = rm_steam_state_ps(x(1), x(2), res(1:10), detail)
    case ("state_pt")
      status = rm_steam_state_pt(x(1), x(2), res(1:10), detail)
    case ("thermal_coefficients_pt")
      status = rm_steam_thermal_coefficients_pt(x(1), x(2), res(1:3), detail)
    case ("thermal_conductivity")
      status = rm_steam_thermal_conductivity(x(1), x(2), res(1), detail)
    case ("thermal_conductivity_background")
      status = rm_steam_thermal_conductivity_background(x(1), x(2), res(1), detail)
    case ("thermal_conductivity_rho_t")
      status = rm_steam_thermal_conductivity_rho_t(x(1), x(2), res(1), detail)
    case ("vaporization_enthalpy")
      status = rm_steam_vaporization_enthalpy(x(1), res(1), detail)
    case ("viscosity")
      status = rm_steam_viscosity(x(1), x(2), res(1), detail)
    case ("wet_properties_px")
      status = rm_steam_wet_properties_px(x(1), x(2), res(1:4), detail)
    end select
  end function call_by_name

  function input_count(name) result(n)
    character(len=*), intent(in) :: name
    integer :: n
    select case (name)
    case ("refractive_index")
      n = 3
    case ("b23_pressure", "b23_temperature", "saturated_liquid", "saturated_liquid_region3", &
          "saturated_vapor", "saturated_vapor_region3", "saturation_pressure_slope", &
          "saturation_temperature_slope", "vaporization_enthalpy")
      n = 1
    case default
      n = 2
    end select
  end function input_count

  ! Given the reference table, when a generated form runs, then value, gradient and std_dev agree.
  subroutine check_reference()
    character(len=512) :: line
    character(len=64) :: name
    type(rm_steam_error_detail) :: detail
    type(measured_out) :: res(10)
    type(measured) :: x(3)
    real(c_double) :: xv(3), grad(3), value, sd(3), expect_sd, scale
    integer :: unit, ios, idx, seen, n, j, k
    integer(c_int32_t) :: status
    seen = 0
    open (newunit=unit, file="tests/data/uncertain_reference.tsv", status="old", action="read", iostat=ios)
    call expect(ios == 0, "reference table opens")
    if (ios /= 0) return
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. len_trim(line) == 0) cycle
      read (line, *, iostat=ios) name
      if (ios /= 0) cycle
      if (trim(name) == "conductivity_background") name = "thermal_conductivity_background"
      if (.not. any(trim(name) == all_names)) cycle
      if (any(trim(name) == [character(len=32) :: "state_pt", "state_ph", "state_ps", "region1", "region2", &
          "region3", "surface_tension", "saturation_pressure", "saturation_temperature", "viscosity"])) cycle
      n = input_count(trim(name))
      xv = 0
      grad = 0
      do k = 1, len_trim(line)
        if (line(k:k) == ",") line(k:k) = " "
      end do
      read (line, *) name, xv(1:n), idx, value, grad(1:n)
      if (trim(name) == "conductivity_background") name = "thermal_conductivity_background"
      do j = 1, n
        sd(j) = 0.001_c_double * max(abs(xv(j)), 1.0_c_double)
        x(j) = measured(xv(j), sd(j))
      end do
      status = call_by_name(trim(name), x(1:n), res, detail)
      seen = seen + 1
      call expect(status == 0, trim(name) // " reference row runs")
      if (status /= 0) cycle
      scale = max(maxval(abs(grad(1:n))), 1.0e-300_c_double)
      call expect(abs(res(idx + 1)%value - value) <= 1.0e-9_c_double * abs(value) + 1.0e-300_c_double, &
           trim(name) // " value")
      expect_sd = 0
      do j = 1, n
        call expect(abs(res(idx + 1)%gradient(j) - grad(j)) <= 1.0e-8_c_double * scale, &
             trim(name) // " gradient")
        expect_sd = expect_sd + (grad(j) * sd(j))**2
      end do
      expect_sd = sqrt(expect_sd)
      call expect(abs(res(idx + 1)%std_dev - expect_sd) <= 1.0e-7_c_double * expect_sd + 1.0e-300_c_double, &
           trim(name) // " std_dev")
    end do
    close (unit)
    call expect(seen >= 100, "reference rows were found")
  end subroutine check_reference

  ! Given a negative std_dev, when each generated form runs, then the kind is invalid_std_dev.
  subroutine check_bad_std_dev()
    type(rm_steam_error_detail) :: detail
    type(measured_out) :: res(10)
    type(measured) :: x(3)
    integer(c_int32_t) :: status
    integer :: i
    do i = 1, n_names
      x = measured(1.0_c_double, -1.0_c_double)
      status = call_by_name(trim(all_names(i)), x(1:input_count(trim(all_names(i)))), res, detail)
      call expect(status /= 0 .and. steam_kind(status) == RM_STEAM_INVALID_STD_DEV, &
           trim(all_names(i)) // " bad std_dev kind")
    end do
  end subroutine check_bad_std_dev

  ! Given an output array that is too short, when a form with many outputs runs, then it is invalid input.
  subroutine check_short_output()
    type(rm_steam_error_detail) :: detail
    type(measured_out) :: res(2)
    integer(c_int32_t) :: status
    status = rm_steam_saturated_liquid(measured(400.0_c_double, 0.1_c_double), res, detail)
    call expect(status /= 0 .and. steam_kind(status) == RM_STEAM_INVALID_INPUT, "short output array")
  end subroutine check_short_output

  ! Given a correlation matrix of a wrong shape, when a form runs, then it is invalid input.
  subroutine check_bad_corr()
    type(rm_steam_error_detail) :: detail
    type(measured_out) :: res(10)
    real(c_double) :: corr(1, 1)
    integer(c_int32_t) :: status
    corr = 1.0_c_double
    status = rm_steam_region5(measured(1.0_c_double, 0.1_c_double), measured(1200.0_c_double, 1.0_c_double), &
         res, detail, corr)
    call expect(status /= 0 .and. steam_kind(status) == RM_STEAM_INVALID_INPUT, "bad correlation shape")
  end subroutine check_bad_corr

end program uncertain_more
