!> Bulk statistics of the Fortran call (row STEAM-BULK-5-STATISTICS-IN-A-CALL-OTHER-LANGUAGES-2).
!> The optional arguments ask for the statistics; the library makes them in the one call.
program bulk_stats
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t, c_int64_t
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
  use ricemath_steam
  implicit none
  integer, parameter :: n = 400
  integer :: failures
  failures = 0
  call check_every_statistic()
  call check_plain_call_unchanged()
  call check_named_fields_and_all_failed()
  call check_merge()
  call check_values_false_and_no_stats()
  if (failures /= 0) error stop "bulk statistics tests failed"
  print '(a)', "bulk statistics ok"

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
    close_to = abs(a - b) <= 1.0e-9_c_double * max(1.0_c_double, abs(a), abs(b))
  end function close_to

  subroutine reference(t)
    real(c_double), intent(out) :: t(n, 1)
    integer :: i
    do i = 1, n
      t(i, 1) = 270.0_c_double + 0.9_c_double * real(i - 1, c_double)
    end do
  end subroutine reference

  ! Given the reference rows, when the statistics are asked for, then each equals a second pass
  ! over the stored results.
  subroutine check_every_statistic()
    real(c_double) :: t(n, 1), p(n, 1), mean, var, lim(3), hist(3)
    integer(c_int32_t) :: status(n), groups(n)
    type(steam_statistics) :: st
    integer :: i, code, good, k, below, g
    integer(c_int64_t) :: gc(0:2)
    real(c_double) :: gs(0:2)
    call reference(t)
    lim = [1.0e5_c_double, 1.0e6_c_double, 1.0e7_c_double]
    hist = [0.0_c_double, 2.0e7_c_double, 8.0_c_double]
    do i = 1, n
      groups(i) = int(mod(i - 1, 3), c_int32_t)
    end do
    i = steam_bulk_calls()
    code = steam_bulk("saturation_pressure", t, [n], p, status, summary=.true., limits=lim, &
        histogram=hist, groups=groups, stats=st)
    call expect(code == 0, "call succeeds")
    call expect(steam_bulk_calls() - i == 1, "one library call")
    good = count(status == 0)
    call expect(st%summary%count == good .and. st%summary%failed == n - good, "count and failed")
    mean = sum(p(:, 1), mask=status == 0) / real(good, c_double)
    var = sum((p(:, 1) - mean)**2, mask=status == 0) / real(good - 1, c_double)
    call expect(close_to(st%summary%mean, mean), "mean")
    call expect(close_to(st%summary%variance, var), "variance")
    call expect(close_to(st%summary%std_dev, sqrt(var)), "std_dev")
    call expect(st%summary%has_min == 1 .and. st%summary%has_max == 1, "has extremes")
    call expect(st%summary%min == minval(p(:, 1), mask=status == 0), "min")
    call expect(st%summary%max == maxval(p(:, 1), mask=status == 0), "max")
    call expect(p(st%summary%min_row + 1, 1) == st%summary%min, "min row")
    do k = 1, 3
      below = count(p(:, 1) < lim(k) .and. status == 0)
      call expect(st%limits(k) == lim(k) .and. st%below(k) == below, "limit below")
      call expect(st%at_or_above(k) == good - below, "limit at or above")
    end do
    call expect(st%bins == 8 .and. size(st%bin_counts) == 8, "histogram bins")
    call expect(sum(st%bin_counts) + st%hist_below + st%hist_above == good, "histogram total")
    gc = 0
    gs = 0
    do i = 1, n
      if (status(i) == 0) then
        g = groups(i)
        gc(g) = gc(g) + 1
        gs(g) = gs(g) + p(i, 1)
      end if
    end do
    call expect(size(st%groups) == 3, "three groups")
    do g = 0, 2
      call expect(st%groups(g + 1)%count == gc(g), "group count")
      call expect(close_to(st%groups(g + 1)%mean, gs(g) / real(gc(g), c_double)), "group mean")
    end do
  end subroutine check_every_statistic

  ! Given no optional argument, when the bulk call runs, then it gives the plain result; with
  ! statistics the values keep the same bits.
  subroutine check_plain_call_unchanged()
    real(c_double) :: t(n, 1), p(n, 1), q(n, 1)
    integer(c_int32_t) :: status(n), status2(n)
    type(steam_statistics) :: st
    integer :: code
    call reference(t)
    code = steam_bulk("saturation_pressure", t, [n], p, status)
    call expect(code == 0, "plain call succeeds")
    code = steam_bulk("saturation_pressure", t, [n], q, status2, summary=.true., stats=st)
    call expect(code == 0 .and. all(status == status2), "statistics call succeeds")
    call expect(all(transfer(p, [0_c_int64_t]) == transfer(q, [0_c_int64_t])), "same bits")
    call expect(.not. allocated(st%groups) .or. size(st%groups) == 0, "no groups unasked")
  end subroutine check_plain_call_unchanged

  ! Given a statistics result, when its fields are read by name, then they are the documented ones;
  ! rows that all failed have no mean and no extreme.
  subroutine check_named_fields_and_all_failed()
    real(c_double) :: t(2, 1), p(2, 1)
    integer(c_int32_t) :: status(2)
    type(steam_statistics) :: st
    integer :: code
    t(:, 1) = [-1.0_c_double, -2.0_c_double]
    code = steam_bulk("saturation_pressure", t, [2], p, status, summary=.true., stats=st)
    call expect(code == 0, "all-failed call succeeds")
    call expect(st%summary%count == 0 .and. st%summary%failed == 2, "all-failed counts")
    call expect(ieee_is_nan(st%summary%mean), "all-failed mean is NaN")
    call expect(st%summary%has_min == 0 .and. st%summary%has_max == 0, "all-failed extremes")
    call expect(st%bins == 0 .and. size(st%limits) == 0 .and. size(st%groups) == 0, "empty parts")
  end subroutine check_named_fields_and_all_failed

  ! Given two statistics of two halves, when they are joined, then the result equals the
  ! statistics of the joined input; a different shape is refused.
  subroutine check_merge()
    real(c_double) :: t(n, 1), p(n, 1), lim(2), hist(3)
    integer(c_int32_t) :: status(n), groups(n)
    type(steam_statistics) :: a, b, whole, other
    integer :: code, i, h
    call reference(t)
    lim = [1.0e5_c_double, 1.0e6_c_double]
    hist = [0.0_c_double, 2.0e7_c_double, 4.0_c_double]
    h = n / 2
    do i = 1, n
      groups(i) = int(mod(i - 1, 2), c_int32_t)
    end do
    code = steam_bulk("saturation_pressure", t(1:h, :), [h], p(1:h, :), status(1:h), &
        summary=.true., limits=lim, histogram=hist, groups=groups, stats=a)
    call expect(code == 0, "first half")
    code = steam_bulk("saturation_pressure", t(h + 1:n, :), [n - h], p(h + 1:n, :), status(h + 1:n), &
        summary=.true., limits=lim, histogram=hist, groups=groups, first_row=int(h, c_int64_t), &
        stats=b)
    call expect(code == 0, "second half")
    code = steam_bulk("saturation_pressure", t, [n], p, status, summary=.true., limits=lim, &
        histogram=hist, groups=groups, stats=whole)
    call expect(code == 0, "whole")
    code = steam_stats_merge(a, b)
    call expect(code == 0, "merge succeeds")
    call expect(a%summary%count == whole%summary%count .and. a%summary%failed == whole%summary%failed, &
        "merge count")
    call expect(close_to(a%summary%mean, whole%summary%mean), "merge mean")
    call expect(close_to(a%summary%variance, whole%summary%variance), "merge variance")
    call expect(a%summary%min == whole%summary%min .and. a%summary%max == whole%summary%max, &
        "merge extremes")
    call expect(all(a%below == whole%below) .and. all(a%at_or_above == whole%at_or_above), &
        "merge limits")
    call expect(all(a%bin_counts == whole%bin_counts), "merge histogram")
    call expect(a%groups(1)%count == whole%groups(1)%count, "merge groups")
    code = steam_bulk("saturation_pressure", t, [n], p, status, summary=.true., stats=other)
    code = steam_stats_merge(a, other)
    call expect(code == -5, "different shapes are refused")
  end subroutine check_merge

  ! Given values=.false., then no result column is stored; statistics without stats give -4.
  subroutine check_values_false_and_no_stats()
    real(c_double) :: t(n, 1), p(n, 1)
    integer(c_int32_t) :: status(n)
    type(steam_statistics) :: st
    integer :: code
    call reference(t)
    p = -7.0_c_double
    code = steam_bulk("saturation_pressure", t, [n], p, status, summary=.true., values=.false., &
        stats=st)
    call expect(code == 0 .and. st%summary%count > 0, "values false gives statistics")
    call expect(all(p == -7.0_c_double), "values false stores no result")
    code = steam_bulk("saturation_pressure", t, [n], p, status, summary=.true.)
    call expect(code == -4, "statistics with no stats argument")
  end subroutine check_values_false_and_no_stats
end program bulk_stats
