!> Error cases: the C library rejects the input, the caller gets a status and the process runs on.
program errors
  use, intrinsic :: iso_c_binding, only: c_double, c_float, c_int32_t
  use ricemath_steam
  implicit none
  integer :: failures
  failures = 0
  call check_bad_input()
  call check_out_of_range()
  call check_good_call()
  call check_f32()
  call check_names()
  if (failures /= 0) error stop "error tests failed"
  print '(a)', "errors ok"

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(a)', "FAILED: " // what
    end if
  end subroutine expect

  ! Given a NaN pressure, when region1 runs, then kind 1 points at argument 1 and "p" is named.
  subroutine check_bad_input()
    type(rm_steam_state) :: st
    type(rm_steam_error_detail) :: detail
    real(c_double) :: nan, zero
    integer(c_int32_t) :: status
    zero = 0.0_c_double
    nan = zero / zero
    status = rm_steam_region1(nan, 400.0_c_double, st, detail)
    call expect(status /= 0, "NaN pressure gives a status")
    call expect(steam_kind(status) == RM_STEAM_INVALID_INPUT, "kind is invalid_input")
    call expect(steam_kind_name(status) == "invalid_input", "kind name")
    call expect(steam_field_name(detail) == "p", "field name is p")
  end subroutine check_bad_input

  ! Given a pressure below zero, when state_pt runs, then the caller gets an error status.
  subroutine check_out_of_range()
    type(rm_steam_state) :: st
    type(rm_steam_error_detail) :: detail
    real(c_double) :: t
    integer(c_int32_t) :: status
    status = rm_steam_state_pt(-1.0_c_double, 400.0_c_double, st, detail)
    call expect(status /= 0, "negative pressure gives a status")
    status = rm_steam_saturation_pressure(1.0e6_c_double, t, detail)
    call expect(status /= 0, "temperature far above the critical point gives a status")
    call expect(steam_kind(status) /= 0, "that status has a kind")
  end subroutine check_out_of_range

  ! Given good input, when region1 runs, then the status is zero and the state is filled.
  subroutine check_good_call()
    type(rm_steam_state) :: st
    type(rm_steam_error_detail) :: detail
    integer(c_int32_t) :: status, region
    status = rm_steam_region1(3.0_c_double, 300.0_c_double, st, detail)
    call expect(status == RM_STEAM_OK, "region1 succeeds")
    call expect(abs(st%rho - 1.0_c_double / st%v) < 1.0e-9_c_double * st%rho, "rho is 1/v")
    call expect(st%t == 300.0_c_double, "t is kept")
    status = rm_steam_region_of(3.0_c_double, 300.0_c_double, region, detail)
    call expect(status == RM_STEAM_OK .and. region == RM_STEAM_REGION_1, "region of liquid is 1")
    status = rm_steam_region_of(0.1_c_double, 500.0_c_double, region, detail)
    call expect(status == RM_STEAM_OK .and. region == RM_STEAM_REGION_2, "region of steam is 2")
  end subroutine check_good_call

  ! Given single precision input, when saturation_pressure_f32 runs, then the result is near the f64 result.
  subroutine check_f32()
    type(rm_steam_error_detail) :: detail
    real(c_double) :: p64
    real(c_float) :: p32
    integer(c_int32_t) :: s64, s32
    s64 = rm_steam_saturation_pressure(373.15_c_double, p64, detail)
    s32 = rm_steam_saturation_pressure_f32(373.15_c_float, p32, detail)
    call expect(s64 == 0 .and. s32 == 0, "both succeed")
    call expect(abs(real(p32, c_double) - p64) < 1.0e-4_c_double * p64, "f32 near f64")
  end subroutine check_f32

  ! Given the library, when the version and a success status are read, then the text is not empty.
  subroutine check_names()
    call expect(len(steam_version()) > 0, "version text")
    call expect(steam_kind(0_c_int32_t) == 0, "kind of success is 0")
  end subroutine check_names

end program errors
