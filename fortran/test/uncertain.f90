!> Uncertain calls: the generic names, the reference table, std_dev errors and the notes.
program uncertain
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_steam
  implicit none
  integer :: failures
  failures = 0
  call check_plain_resolves()
  call check_reference()
  call check_exact_and_corr()
  call check_bad_std_dev()
  call check_near_limit()
  call check_outside_range()
  call check_note_text()
  if (failures /= 0) error stop "uncertain tests failed"
  print '(a)', "uncertain ok"

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(a)', "FAILED: " // what
    end if
  end subroutine expect

  logical function close_to(a, b)
    real(c_double), intent(in) :: a, b
    close_to = abs(a - b) <= 1.0e-9_c_double * max(abs(b), 1.0e-300_c_double)
  end function close_to

  ! Given a plain call, when it runs through the generic name, then the plain procedure answers
  ! and the uncertain value has the same bits (tests/features/fortran_uncertain.feature).
  subroutine check_plain_resolves()
    type(rm_steam_error_detail) :: detail
    type(measured_out) :: res
    real(c_double) :: plain
    integer(c_int32_t) :: status
    status = rm_steam_surface_tension(373.15_c_double, plain, detail)
    call expect(status == 0, "plain surface_tension through the generic name")
    status = rm_steam_surface_tension(measured(373.15_c_double, 0.5_c_double), res, detail)
    call expect(status == 0, "uncertain surface_tension")
    call expect(res%value == plain, "same bits as the plain result")
    call expect(res%note == 0, "no note for a normal call")
    status = rm_steam_saturation_pressure(373.15_c_double, plain, detail)
    status = rm_steam_saturation_pressure(measured(373.15_c_double, 0.5_c_double), res, detail)
    call expect(status == 0 .and. res%value == plain, "saturation_pressure same bits")
    status = rm_steam_saturation_temperature(1.0_c_double, plain, detail)
    status = rm_steam_saturation_temperature(measured(1.0_c_double, 0.01_c_double), res, detail)
    call expect(status == 0 .and. res%value == plain, "saturation_temperature same bits")
  end subroutine check_plain_resolves

  ! Given the reference table, when the uncertain calls run, then value, gradient and std_dev agree.
  subroutine check_reference()
    character(len=512) :: line
    character(len=64) :: name
    type(rm_steam_error_detail) :: detail
    type(measured_out) :: res
    real(c_double) :: x, value, grad
    integer :: unit, ios, idx, seen
    integer(c_int32_t) :: status
    seen = 0
    open (newunit=unit, file="tests/data/uncertain_reference.tsv", status="old", action="read", &
         iostat=ios)
    call expect(ios == 0, "reference table opens")
    if (ios /= 0) return
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. len_trim(line) == 0) cycle
      read (line, *, iostat=ios) name
      if (ios /= 0) cycle
      if (name /= "surface_tension" .and. name /= "saturation_pressure" .and. &
          name /= "saturation_temperature") cycle
      read (line, *) name, x, idx, value, grad
      select case (trim(name))
      case ("surface_tension")
        status = rm_steam_surface_tension(measured(x, 0.25_c_double), res, detail)
      case ("saturation_pressure")
        status = rm_steam_saturation_pressure(measured(x, 0.25_c_double), res, detail)
      case default
        status = rm_steam_saturation_temperature(measured(x, 0.001_c_double), res, detail)
      end select
      seen = seen + 1
      call expect(status == 0, trim(name) // " reference row runs")
      call expect(close_to(res%value, value), trim(name) // " value")
      call expect(close_to(res%gradient(1), grad), trim(name) // " gradient")
      if (trim(name) == "saturation_temperature") then
        call expect(close_to(res%std_dev, abs(grad) * 0.001_c_double), trim(name) // " std_dev")
      else
        call expect(close_to(res%std_dev, abs(grad) * 0.25_c_double), trim(name) // " std_dev")
      end if
    end do
    close (unit)
    call expect(seen >= 4, "reference rows were found")
  end subroutine check_reference

  ! Given an exact input and a correlation matrix, when the call runs, then std_dev is 0 and
  ! the matrix [[1]] gives the same answer as no matrix.
  subroutine check_exact_and_corr()
    type(rm_steam_error_detail) :: detail
    type(measured_out) :: res, with_corr
    real(c_double) :: corr(1, 1)
    integer(c_int32_t) :: status
    status = rm_steam_surface_tension(measured(400.0_c_double, 0.0_c_double), res, detail)
    call expect(status == 0 .and. res%std_dev == 0.0_c_double, "exact input gives std_dev 0")
    corr(1, 1) = 1.0_c_double
    status = rm_steam_surface_tension(measured(400.0_c_double, 0.5_c_double), res, detail)
    status = rm_steam_surface_tension(measured(400.0_c_double, 0.5_c_double), with_corr, detail, corr)
    call expect(status == 0 .and. res%std_dev == with_corr%std_dev, "identity matrix as argument")
    call expect(close_to(res%std_dev, abs(res%gradient(1)) * 0.5_c_double), "variance formula")
  end subroutine check_exact_and_corr

  ! Given a negative, infinite or NaN std_dev, when the call runs, then the error names std_dev.
  subroutine check_bad_std_dev()
    type(rm_steam_error_detail) :: detail
    type(measured_out) :: res
    real(c_double) :: bad(3), zero
    integer(c_int32_t) :: status
    integer :: i
    zero = 0.0_c_double
    bad = [-1.0_c_double, 1.0_c_double / zero, zero / zero]
    do i = 1, 3
      status = rm_steam_surface_tension(measured(400.0_c_double, bad(i)), res, detail)
      call expect(status /= 0, "bad std_dev gives an error status")
      call expect(steam_kind(status) == RM_STEAM_INVALID_STD_DEV, "kind is invalid_std_dev")
      call expect(index(steam_kind_name(status), "std_dev") > 0, "the kind name names std_dev")
      call expect(index(steam_reason(detail), "std_dev") > 0, "the reason names std_dev")
      call expect(steam_field_name(detail) == "t", "the field is the input t")
    end do
  end subroutine check_bad_std_dev

  ! Given a nominal point within 2 std_dev of the limit, when the call runs, then the result is
  ! complete, the status is 0 and the note names the input.
  subroutine check_near_limit()
    type(rm_steam_error_detail) :: detail
    type(measured_out) :: res
    integer(c_int32_t) :: status
    status = rm_steam_surface_tension(measured(640.0_c_double, 5.0_c_double), res, detail)
    call expect(status == 0, "near_limit is a success")
    call expect(iand(res%note, 255_c_int32_t) == RM_STEAM_NOTE_NEAR_LIMIT, "near_limit kind")
    call expect(steam_note_text(res) == "near_limit: t", "near_limit text names the input")
    call expect(res%std_dev > 0.0_c_double, "near_limit result is complete")
  end subroutine check_near_limit

  ! Given a nominal value outside the range, when the call runs, then the error is as in the
  ! plain call.
  subroutine check_outside_range()
    type(rm_steam_error_detail) :: detail
    type(measured_out) :: res
    real(c_double) :: plain
    integer(c_int32_t) :: status, plain_status
    plain_status = rm_steam_surface_tension(700.0_c_double, plain, detail)
    status = rm_steam_surface_tension(measured(700.0_c_double, 0.0_c_double), res, detail)
    call expect(status /= 0 .and. status == plain_status, "outside the range, same status as plain")
  end subroutine check_outside_range

  ! Given an unavailable note, when the text function runs, then it says unavailable with a reason.
  subroutine check_note_text()
    type(measured_out) :: res
    res%input = "t"
    call expect(steam_note_text(res) == "", "no note gives empty text")
    res%note = RM_STEAM_NOTE_UNAVAILABLE + 256_c_int32_t
    call expect(index(steam_note_text(res), "unavailable: ") == 1, "unavailable text")
    call expect(index(steam_note_text(res), "seam") > 0, "unavailable text gives a reason")
  end subroutine check_note_text

end program uncertain
