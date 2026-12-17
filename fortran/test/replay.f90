!> Replays the recorded results of the C library through the Fortran binding.
!> Reads the file named by RICEMATH_STEAM_RESULTS: each R line holds a function number, the
!> argument bits, the result bits, the status and the error field. Status, field and every
!> result bit must agree. Without the variable the test stops with an error.
program replay
  use, intrinsic :: iso_c_binding, only: c_double, c_float, c_int32_t
  use, intrinsic :: iso_fortran_env, only: int64, error_unit
  use ricemath_steam
  implicit none
  character(len=:), allocatable :: path
  character(len=4096) :: line
  integer :: unit_no, ios, rows, bad, end_count, len_path
  logical :: have_end

  call get_environment_variable("RICEMATH_STEAM_RESULTS", length=len_path)
  if (len_path == 0) then
    write (error_unit, '(a)') "RICEMATH_STEAM_RESULTS must name the results file"
    error stop 2
  end if
  allocate (character(len=len_path) :: path)
  call get_environment_variable("RICEMATH_STEAM_RESULTS", path)
  open (newunit=unit_no, file=path, status="old", action="read", iostat=ios)
  if (ios /= 0) error stop "cannot open the results file"
  rows = 0
  bad = 0
  end_count = -1
  have_end = .false.
  do
    read (unit_no, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0) cycle
    if (line(1:4) == "END ") then
      read (line(5:), *) end_count
      have_end = .true.
    else if (line(1:2) == "R" // achar(9)) then
      rows = rows + 1
      call check_row(trim(line), bad)
    else
      error stop "bad line in the results file"
    end if
  end do
  close (unit_no)
  if (.not. have_end) error stop "the results file has no END line"
  print '(a,i0,a,i0,a)', "Fortran replay: ", rows, " rows, ", bad, " differences"
  if (rows /= end_count) error stop "row count differs from END"
  if (rows < 1000) error stop "too few rows"
  if (bad /= 0) error stop "differences found"
  print '(a)', "replay ok"

contains

  function hex_value(tok) result(x)
    character(len=*), intent(in) :: tok
    real(c_double) :: x
    integer(int64) :: bits
    read (tok, '(z16)') bits
    x = transfer(bits, x)
  end function hex_value

  function hex_text(x) result(t)
    real(c_double), intent(in) :: x
    character(len=16) :: t
    integer :: i
    write (t, '(z16.16)') transfer(x, 0_int64)
    do i = 1, 16
      if (t(i:i) >= "A" .and. t(i:i) <= "F") t(i:i) = achar(iachar(t(i:i)) + 32)
    end do
  end function hex_text

  !> Find the eight tab separated fields of a line.
  subroutine split_tabs(text, starts, ends, count)
    character(len=*), intent(in) :: text
    integer, intent(out) :: starts(9), ends(9), count
    integer :: i, first
    count = 0
    first = 1
    do i = 1, len(text)
      if (text(i:i) == achar(9)) then
        count = count + 1
        if (count > 8) return
        starts(count) = first
        ends(count) = i - 1
        first = i + 1
      end if
    end do
    count = count + 1
    if (count > 8) return
    starts(count) = first
    ends(count) = len(text)
  end subroutine split_tabs

  subroutine check_row(text, bad)
    character(len=*), intent(in) :: text
    integer, intent(inout) :: bad
    integer :: starts(9), ends(9), count, id, want_status, n, k, pos, comma
    logical :: is32
    real(c_double) :: a(2), vals(10)
    integer(c_int32_t) :: status
    type(rm_steam_error_detail) :: detail
    character(len=:), allocatable :: args, want_bits, got_bits, want_field, got_field
    call split_tabs(text, starts, ends, count)
    if (count /= 8) error stop "a result line needs eight columns"
    is32 = text(starts(2):ends(2)) == "f32"
    read (text(starts(3):ends(3)), *) id
    args = text(starts(5):ends(5))
    want_bits = text(starts(6):ends(6))
    read (text(starts(7):ends(7)), *) want_status
    want_field = text(starts(8):ends(8))
    a = 0.0_c_double
    k = 0
    pos = 1
    do while (args /= "-" .and. pos <= len(args))
      comma = index(args(pos:), ",")
      k = k + 1
      if (comma == 0) then
        a(k) = hex_value(args(pos:))
        exit
      end if
      a(k) = hex_value(args(pos:pos + comma - 2))
      pos = pos + comma
    end do
    call call_native(id, is32, a, status, vals, n, detail)
    if (status /= want_status) then
      call report("status")
      return
    end if
    if (status /= 0) then
      got_field = steam_field_name(detail)
      if (got_field /= want_field) call report("field")
      return
    end if
    got_bits = ""
    do k = 1, n
      if (k > 1) got_bits = got_bits // ","
      got_bits = got_bits // hex_text(vals(k))
    end do
    if (got_bits /= want_bits) call report("bits")
  contains
    subroutine report(what)
      character(len=*), intent(in) :: what
      bad = bad + 1
      if (bad <= 10) write (error_unit, '(a)') what // " differs: " // text(starts(4):ends(4))
    end subroutine report
  end subroutine check_row

  !> Call function number id with the arguments in a; return status and values.
  subroutine call_native(id, is32, a, status, vals, n, detail)
    integer, intent(in) :: id
    logical, intent(in) :: is32
    real(c_double), intent(in) :: a(2)
    integer(c_int32_t), intent(out) :: status
    real(c_double), intent(out) :: vals(10)
    integer, intent(out) :: n
    type(rm_steam_error_detail), intent(inout) :: detail
    type(rm_steam_state) :: st
    type(rm_steam_state_f32) :: st32
    real(c_double) :: d1, d3(3), d4(4)
    real(c_float) :: f1, f3(3), f4(4)
    integer(c_int32_t) :: i1
    vals = 0.0_c_double
    n = 0
    status = -1
    select case (id)
    case (0)
      if (.not. is32) then
        status = rm_steam_b23_pressure(a(1), d1, detail)
        n = 1; vals(1) = real(d1, c_double)
      end if
      if (is32) then
        status = rm_steam_b23_pressure_f32(real(a(1), c_float), f1, detail)
        n = 1; vals(1) = real(f1, c_double)
      end if
    case (1)
      if (.not. is32) then
        status = rm_steam_b23_temperature(a(1), d1, detail)
        n = 1; vals(1) = real(d1, c_double)
      end if
      if (is32) then
        status = rm_steam_b23_temperature_f32(real(a(1), c_float), f1, detail)
        n = 1; vals(1) = real(f1, c_double)
      end if
    case (2)
      if (.not. is32) then
        status = rm_steam_thermal_conductivity_background(a(1), a(2), d1, detail)
        n = 1; vals(1) = real(d1, c_double)
      end if
      if (is32) then
        status = rm_steam_thermal_conductivity_background_f32(real(a(1), c_float), real(a(2), c_float), f1, detail)
        n = 1; vals(1) = real(f1, c_double)
      end if
    case (3)
      if (.not. is32) then
        status = rm_steam_region1(a(1), a(2), st, detail)
        n = 10
        vals = real([st%p, st%t, st%rho, st%v, st%u, st%h, st%s, st%cp, st%cv, st%w], c_double)
      end if
      if (is32) then
        status = rm_steam_region1_f32(real(a(1), c_float), real(a(2), c_float), st32, detail)
        n = 10
        vals = real([st32%p, st32%t, st32%rho, st32%v, st32%u, st32%h, st32%s, st32%cp, st32%cv, st32%w], c_double)
      end if
    case (4)
      if (.not. is32) then
        status = rm_steam_region2(a(1), a(2), st, detail)
        n = 10
        vals = real([st%p, st%t, st%rho, st%v, st%u, st%h, st%s, st%cp, st%cv, st%w], c_double)
      end if
      if (is32) then
        status = rm_steam_region2_f32(real(a(1), c_float), real(a(2), c_float), st32, detail)
        n = 10
        vals = real([st32%p, st32%t, st32%rho, st32%v, st32%u, st32%h, st32%s, st32%cp, st32%cv, st32%w], c_double)
      end if
    case (5)
      if (.not. is32) then
        status = rm_steam_saturation_pressure(a(1), d1, detail)
        n = 1; vals(1) = real(d1, c_double)
      end if
      if (is32) then
        status = rm_steam_saturation_pressure_f32(real(a(1), c_float), f1, detail)
        n = 1; vals(1) = real(f1, c_double)
      end if
    case (6)
      if (.not. is32) then
        status = rm_steam_saturation_pressure_slope(a(1), d1, detail)
        n = 1; vals(1) = real(d1, c_double)
      end if
      if (is32) then
        status = rm_steam_saturation_pressure_slope_f32(real(a(1), c_float), f1, detail)
        n = 1; vals(1) = real(f1, c_double)
      end if
    case (7)
      if (.not. is32) then
        status = rm_steam_saturation_temperature_slope(a(1), d1, detail)
        n = 1; vals(1) = real(d1, c_double)
      end if
      if (is32) then
        status = rm_steam_saturation_temperature_slope_f32(real(a(1), c_float), f1, detail)
        n = 1; vals(1) = real(f1, c_double)
      end if
    case (8)
      if (.not. is32) then
        status = rm_steam_vaporization_enthalpy(a(1), d1, detail)
        n = 1; vals(1) = real(d1, c_double)
      end if
      if (is32) then
        status = rm_steam_vaporization_enthalpy_f32(real(a(1), c_float), f1, detail)
        n = 1; vals(1) = real(f1, c_double)
      end if
    case (9)
      if (.not. is32) then
        status = rm_steam_saturation_temperature(a(1), d1, detail)
        n = 1; vals(1) = real(d1, c_double)
      end if
      if (is32) then
        status = rm_steam_saturation_temperature_f32(real(a(1), c_float), f1, detail)
        n = 1; vals(1) = real(f1, c_double)
      end if
    case (10)
      if (.not. is32) then
        status = rm_steam_region3(a(1), a(2), st, detail)
        n = 10
        vals = real([st%p, st%t, st%rho, st%v, st%u, st%h, st%s, st%cp, st%cv, st%w], c_double)
      end if
      if (is32) then
        status = rm_steam_region3_f32(real(a(1), c_float), real(a(2), c_float), st32, detail)
        n = 10
        vals = real([st32%p, st32%t, st32%rho, st32%v, st32%u, st32%h, st32%s, st32%cp, st32%cv, st32%w], c_double)
      end if
    case (11)
      if (.not. is32) then
        status = rm_steam_region3_pt(a(1), a(2), st, detail)
        n = 10
        vals = real([st%p, st%t, st%rho, st%v, st%u, st%h, st%s, st%cp, st%cv, st%w], c_double)
      end if
      if (is32) then
        status = rm_steam_region3_pt_f32(real(a(1), c_float), real(a(2), c_float), st32, detail)
        n = 10
        vals = real([st32%p, st32%t, st32%rho, st32%v, st32%u, st32%h, st32%s, st32%cp, st32%cv, st32%w], c_double)
      end if
    case (12)
      if (.not. is32) then
        status = rm_steam_saturated_liquid_region3(a(1), st, detail)
        n = 10
        vals = real([st%p, st%t, st%rho, st%v, st%u, st%h, st%s, st%cp, st%cv, st%w], c_double)
      end if
      if (is32) then
        status = rm_steam_saturated_liquid_region3_f32(real(a(1), c_float), st32, detail)
        n = 10
        vals = real([st32%p, st32%t, st32%rho, st32%v, st32%u, st32%h, st32%s, st32%cp, st32%cv, st32%w], c_double)
      end if
    case (13)
      if (.not. is32) then
        status = rm_steam_saturated_vapor_region3(a(1), st, detail)
        n = 10
        vals = real([st%p, st%t, st%rho, st%v, st%u, st%h, st%s, st%cp, st%cv, st%w], c_double)
      end if
      if (is32) then
        status = rm_steam_saturated_vapor_region3_f32(real(a(1), c_float), st32, detail)
        n = 10
        vals = real([st32%p, st32%t, st32%rho, st32%v, st32%u, st32%h, st32%s, st32%cp, st32%cv, st32%w], c_double)
      end if
    case (14)
      if (.not. is32) then
        status = rm_steam_region5(a(1), a(2), st, detail)
        n = 10
        vals = real([st%p, st%t, st%rho, st%v, st%u, st%h, st%s, st%cp, st%cv, st%w], c_double)
      end if
      if (is32) then
        status = rm_steam_region5_f32(real(a(1), c_float), real(a(2), c_float), st32, detail)
        n = 10
        vals = real([st32%p, st32%t, st32%rho, st32%v, st32%u, st32%h, st32%s, st32%cp, st32%cv, st32%w], c_double)
      end if
    case (15)
      if (.not. is32) then
        status = rm_steam_region5_thermal_coefficients(a(1), a(2), d3, detail)
        n = 3; vals(1:3) = real(d3, c_double)
      end if
      if (is32) then
        status = rm_steam_region5_thermal_coefficients_f32(real(a(1), c_float), real(a(2), c_float), f3, detail)
        n = 3; vals(1:3) = real(f3, c_double)
      end if
    case (16)
      if (.not. is32) then
        status = rm_steam_region5_ph(a(1), a(2), st, detail)
        n = 10
        vals = real([st%p, st%t, st%rho, st%v, st%u, st%h, st%s, st%cp, st%cv, st%w], c_double)
      end if
      if (is32) then
        status = rm_steam_region5_ph_f32(real(a(1), c_float), real(a(2), c_float), st32, detail)
        n = 10
        vals = real([st32%p, st32%t, st32%rho, st32%v, st32%u, st32%h, st32%s, st32%cp, st32%cv, st32%w], c_double)
      end if
    case (17)
      if (.not. is32) then
        status = rm_steam_region5_ps(a(1), a(2), st, detail)
        n = 10
        vals = real([st%p, st%t, st%rho, st%v, st%u, st%h, st%s, st%cp, st%cv, st%w], c_double)
      end if
      if (is32) then
        status = rm_steam_region5_ps_f32(real(a(1), c_float), real(a(2), c_float), st32, detail)
        n = 10
        vals = real([st32%p, st32%t, st32%rho, st32%v, st32%u, st32%h, st32%s, st32%cp, st32%cv, st32%w], c_double)
      end if
    case (18)
      if (.not. is32) then
        status = rm_steam_region_of(a(1), a(2), i1, detail)
        n = 1; vals(1) = real(i1, c_double)
      end if
      if (is32) then
        status = rm_steam_region_of_f32(real(a(1), c_float), real(a(2), c_float), i1, detail)
        n = 1; vals(1) = real(i1, c_double)
      end if
    case (19)
      if (.not. is32) then
        status = rm_steam_state_pt(a(1), a(2), st, detail)
        n = 10
        vals = real([st%p, st%t, st%rho, st%v, st%u, st%h, st%s, st%cp, st%cv, st%w], c_double)
      end if
      if (is32) then
        status = rm_steam_state_pt_f32(real(a(1), c_float), real(a(2), c_float), st32, detail)
        n = 10
        vals = real([st32%p, st32%t, st32%rho, st32%v, st32%u, st32%h, st32%s, st32%cp, st32%cv, st32%w], c_double)
      end if
    case (20)
      if (.not. is32) then
        status = rm_steam_saturated_liquid(a(1), st, detail)
        n = 10
        vals = real([st%p, st%t, st%rho, st%v, st%u, st%h, st%s, st%cp, st%cv, st%w], c_double)
      end if
      if (is32) then
        status = rm_steam_saturated_liquid_f32(real(a(1), c_float), st32, detail)
        n = 10
        vals = real([st32%p, st32%t, st32%rho, st32%v, st32%u, st32%h, st32%s, st32%cp, st32%cv, st32%w], c_double)
      end if
    case (21)
      if (.not. is32) then
        status = rm_steam_saturated_vapor(a(1), st, detail)
        n = 10
        vals = real([st%p, st%t, st%rho, st%v, st%u, st%h, st%s, st%cp, st%cv, st%w], c_double)
      end if
      if (is32) then
        status = rm_steam_saturated_vapor_f32(real(a(1), c_float), st32, detail)
        n = 10
        vals = real([st32%p, st32%t, st32%rho, st32%v, st32%u, st32%h, st32%s, st32%cp, st32%cv, st32%w], c_double)
      end if
    case (22)
      if (.not. is32) then
        status = rm_steam_state_ph(a(1), a(2), st, detail)
        n = 10
        vals = real([st%p, st%t, st%rho, st%v, st%u, st%h, st%s, st%cp, st%cv, st%w], c_double)
      end if
      if (is32) then
        status = rm_steam_state_ph_f32(real(a(1), c_float), real(a(2), c_float), st32, detail)
        n = 10
        vals = real([st32%p, st32%t, st32%rho, st32%v, st32%u, st32%h, st32%s, st32%cp, st32%cv, st32%w], c_double)
      end if
    case (23)
      if (.not. is32) then
        status = rm_steam_state_ps(a(1), a(2), st, detail)
        n = 10
        vals = real([st%p, st%t, st%rho, st%v, st%u, st%h, st%s, st%cp, st%cv, st%w], c_double)
      end if
      if (is32) then
        status = rm_steam_state_ps_f32(real(a(1), c_float), real(a(2), c_float), st32, detail)
        n = 10
        vals = real([st32%p, st32%t, st32%rho, st32%v, st32%u, st32%h, st32%s, st32%cp, st32%cv, st32%w], c_double)
      end if
    case (24)
      if (.not. is32) then
        status = rm_steam_thermal_coefficients_pt(a(1), a(2), d3, detail)
        n = 3; vals(1:3) = real(d3, c_double)
      end if
      if (is32) then
        status = rm_steam_thermal_coefficients_pt_f32(real(a(1), c_float), real(a(2), c_float), f3, detail)
        n = 3; vals(1:3) = real(f3, c_double)
      end if
    case (25)
      if (.not. is32) then
        status = rm_steam_quality_ph(a(1), a(2), d1, detail)
        n = 1; vals(1) = real(d1, c_double)
      end if
      if (is32) then
        status = rm_steam_quality_ph_f32(real(a(1), c_float), real(a(2), c_float), f1, detail)
        n = 1; vals(1) = real(f1, c_double)
      end if
    case (26)
      if (.not. is32) then
        status = rm_steam_quality_ps(a(1), a(2), d1, detail)
        n = 1; vals(1) = real(d1, c_double)
      end if
      if (is32) then
        status = rm_steam_quality_ps_f32(real(a(1), c_float), real(a(2), c_float), f1, detail)
        n = 1; vals(1) = real(f1, c_double)
      end if
    case (27)
      if (.not. is32) then
        status = rm_steam_wet_properties_px(a(1), a(2), d4, detail)
        n = 4; vals(1:4) = real(d4, c_double)
      end if
      if (is32) then
        status = rm_steam_wet_properties_px_f32(real(a(1), c_float), real(a(2), c_float), f4, detail)
        n = 4; vals(1:4) = real(f4, c_double)
      end if
    case (28)
      if (.not. is32) then
        status = rm_steam_surface_tension(a(1), d1, detail)
        n = 1; vals(1) = real(d1, c_double)
      end if
      if (is32) then
        status = rm_steam_surface_tension_f32(real(a(1), c_float), f1, detail)
        n = 1; vals(1) = real(f1, c_double)
      end if
    case (29)
      if (.not. is32) then
        status = rm_steam_viscosity(a(1), a(2), d1, detail)
        n = 1; vals(1) = real(d1, c_double)
      end if
      if (is32) then
        status = rm_steam_viscosity_f32(real(a(1), c_float), real(a(2), c_float), f1, detail)
        n = 1; vals(1) = real(f1, c_double)
      end if
    case default
      status = -2
    end select
  end subroutine call_native

end program replay
