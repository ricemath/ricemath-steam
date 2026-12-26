!> Bulk call: one call for a whole column, the rules of the C bulk call.
program bulk
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_steam
  implicit none
  integer :: failures
  failures = 0
  call check_good_and_bad_rows()
  call check_one_call_for_1000_rows()
  call check_constant_input()
  call check_edge_lengths()
  if (failures /= 0) error stop "bulk tests failed"
  print '(a)', "bulk ok"

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(a)', "FAILED: " // what
    end if
  end subroutine expect

  ! Given a bad row in the first and the last place, when the bulk call runs, then the good rows
  ! equal the plain call and the bad rows have the status codes of the C bulk call.
  subroutine check_good_and_bad_rows()
    real(c_double) :: t(4, 1), p(4, 1), plain
    integer(c_int32_t) :: status(4), plain_status
    type(rm_steam_error_detail) :: detail
    integer :: code, i
    t(:, 1) = [-1.0_c_double, 300.0_c_double, 450.0_c_double, 700.0_c_double]
    code = steam_bulk("saturation_pressure", t, [4], p, status)
    call expect(code == 0, "call succeeds")
    call expect(all(status == [1, 0, 0, 2]), "status codes of the bad rows")
    call expect(p(1, 1) /= p(1, 1) .and. p(4, 1) /= p(4, 1), "bad rows are NaN")
    do i = 2, 3
      plain_status = rm_steam_saturation_pressure(t(i, 1), plain, detail)
      call expect(plain == p(i, 1), "good row equals the plain call")
    end do
  end subroutine check_good_and_bad_rows

  ! Given a column of 1000 rows, when the bulk call runs, then the library is called once.
  subroutine check_one_call_for_1000_rows()
    real(c_double) :: t(1000, 1), p(1000, 1)
    integer(c_int32_t) :: status(1000)
    integer :: before, i, code
    do i = 1, 1000
      t(i, 1) = 280.0_c_double + 0.3_c_double * real(i, c_double)
    end do
    before = steam_bulk_calls()
    code = steam_bulk("saturation_pressure", t, [1000], p, status)
    call expect(code == 0 .and. all(status == 0), "1000 rows are good")
    call expect(steam_bulk_calls() - before == 1, "one library call for 1000 rows")
  end subroutine check_one_call_for_1000_rows

  ! Given one constant input and one column, when the bulk call runs, then each row equals the
  ! plain call that uses the constant.
  subroutine check_constant_input()
    real(c_double) :: in(3, 2), mu(3, 1), plain
    integer(c_int32_t) :: status(3), plain_status
    type(rm_steam_error_detail) :: detail
    integer :: code, i
    in = 0.0_c_double
    in(:, 1) = [900.0_c_double, 950.0_c_double, 1000.0_c_double]
    in(1, 2) = 400.0_c_double
    code = steam_bulk("viscosity", in, [3, 1], mu, status)
    call expect(code == 0 .and. all(status == 0), "constant input call is good")
    do i = 1, 3
      plain_status = rm_steam_viscosity(in(i, 1), 400.0_c_double, plain, detail)
      call expect(plain == mu(i, 1), "row equals the plain call with the constant")
    end do
  end subroutine check_constant_input

  ! Given an empty column, one row and columns of different lengths, then the outcomes follow the C rule.
  subroutine check_edge_lengths()
    real(c_double) :: empty(0, 1), none(0, 1), one(1, 1), one_out(1, 1), in(3, 2), mu(3, 1)
    integer(c_int32_t) :: no_status(0), one_status(1), status(3)
    integer :: code
    code = steam_bulk("saturation_pressure", empty, [0], none, no_status)
    call expect(code == 0, "an empty column is good")
    one(1, 1) = 300.0_c_double
    code = steam_bulk("saturation_pressure", one, [1], one_out, one_status)
    call expect(code == 0 .and. one_status(1) == 0, "one row is good")
    in = 500.0_c_double
    code = steam_bulk("viscosity", in, [3, 2], mu, status)
    call expect(code == -3, "lengths 3 and 2 give code -3")
  end subroutine check_edge_lengths
end program bulk
