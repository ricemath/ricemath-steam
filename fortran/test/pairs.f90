!> Replays tests/data/state_pairs.tsv and tests/data/ionization_reference.tsv through the Fortran
!> binding of the pair states, the ionization constant and the property calls. The data folder
!> comes from RICEMATH_STEAM_DATA (default tests/data); without the folder the test prints one line and ends.
program pairs
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_steam
  implicit none
  character(len=:), allocatable :: dir
  character(len=512) :: line
  integer :: unit_no, ios, len_dir, failures, checked, n_pv, n_tv, n_hs
  logical :: there
  failures = 0
  checked = 0
  call get_environment_variable("RICEMATH_STEAM_DATA", length=len_dir)
  if (len_dir > 0) then
    allocate (character(len=len_dir) :: dir)
    call get_environment_variable("RICEMATH_STEAM_DATA", dir)
  else
    dir = "tests/data"
  end if
  inquire (file=dir//"/state_pairs.tsv", exist=there)
  if (.not. there) then
    print '(a)', "pairs: no data folder, test skipped"
    stop
  end if
  n_pv = 0; n_tv = 0; n_hs = 0

  open (newunit=unit_no, file=dir//"/state_pairs.tsv", status="old", action="read", iostat=ios)
  if (ios /= 0) error stop "cannot open state_pairs.tsv"
  do
    read (unit_no, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == "#" .or. line(1:4) == "kind") cycle
    call state_row(trim(line))
  end do
  close (unit_no)
  call expect(n_tv >= 100 .and. n_pv >= 50 .and. n_hs >= 50, "enough rows for the pair states")

  open (newunit=unit_no, file=dir//"/ionization_reference.tsv", status="old", action="read", iostat=ios)
  if (ios /= 0) error stop "cannot open ionization_reference.tsv"
  do
    read (unit_no, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:5) == "check") call ionization_row(trim(line))
  end do
  close (unit_no)
  call other_calls()
  print '(a,i0,a,i0,a)', "pairs: ", checked, " checks, ", failures, " failures"
  if (failures /= 0) error stop "differences found"
  print '(a)', "pairs ok"

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    checked = checked + 1
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', "FAIL: ", what
    end if
  end subroutine expect

  function near(got, want, tol) result(ok)
    real(c_double), intent(in) :: got, want, tol
    logical :: ok
    ok = abs(got - want) <= tol * max(abs(want), 1.0e-3_c_double)
  end function near

  subroutine state_row(text)
    character(len=*), intent(in) :: text
    character(len=16) :: kind, region
    real(c_double) :: p, t, v, u, h, s, x
    type(rm_steam_state) :: st
    type(rm_steam_error_detail) :: detail
    real(c_double) :: two(2)
    integer(c_int32_t) :: status
    read (text, *) kind, region, p, t, v, u, h, s
    if (trim(kind) == "wet") then
      read (region, *) x
      status = rm_steam_state_tx(t, x, st, detail)
      call expect(status == 0 .and. near(st%h, h, 1.0e-7_c_double), "state_tx")
      status = rm_steam_state_px(p, x, st, detail)
      call expect(status == 0 .and. near(st%v, v, 1.0e-7_c_double), "state_px")
      return
    end if
    status = rm_steam_state_tv(t, v, st, detail)
    if (status == 0) then
      n_tv = n_tv + 1
      call expect(near(st%t, t, 1.0e-8_c_double) .and. near(st%v, v, 1.0e-8_c_double), "state_tv")
    end if
    status = rm_steam_state_trho(t, 1.0_c_double / v, st, detail)
    if (status == 0) call expect(near(st%t, t, 1.0e-8_c_double), "state_trho")
    if (t >= 285.0_c_double) then
      status = rm_steam_state_pv(p, v, st, detail)
      if (status == 0) then
        n_pv = n_pv + 1
        call expect(near(st%p, p, 1.0e-8_c_double) .and. near(st%t, t, 1.0e-7_c_double), "state_pv")
      end if
      status = rm_steam_state_ts(t, s, st, detail)
      if (status == 0) call expect(near(st%t, t, 1.0e-8_c_double), "state_ts")
      status = rm_steam_pressures_ts(t, s, two, detail)
      if (status == 0) call expect(near(two(1), p, 1.0e-6_c_double) .or. near(two(2), p, 1.0e-6_c_double), &
           "pressures_ts")
    end if
    status = rm_steam_state_hs(h, s, st, detail)
    if (status == 0) then
      n_hs = n_hs + 1
      call expect(near(st%p, p, 1.0e-8_c_double) .and. near(st%t, t, 1.0e-8_c_double), "state_hs")
    end if
  end subroutine state_row

  !> A check row: temperature K, density g/cm^3, pKw printed with six digits.
  subroutine ionization_row(text)
    character(len=*), intent(in) :: text
    character(len=16) :: kind
    real(c_double) :: t, rho, want, got
    type(rm_steam_error_detail) :: detail
    integer(c_int32_t) :: status
    read (text, *) kind, t, rho, want
    status = rm_steam_ionization_pkw(t, rho * 1000.0_c_double, got, detail)
    call expect(status == 0 .and. abs(got - want) < 2.0e-6_c_double * max(1.0_c_double, want), "ionization_pkw")
  end subroutine ionization_row

  subroutine other_calls()
    type(rm_steam_state) :: st
    type(rm_steam_error_detail) :: detail
    type(steam_summary) :: a, b
    real(c_double) :: out, ph
    integer(c_int32_t) :: status
    status = rm_steam_state_pt(3.0_c_double, 300.0_c_double, st, detail)
    call expect(status == 0, "state_pt for the property call")
    status = rm_steam_property(0_c_int32_t, 1_c_int32_t, 3.0_c_double, 2_c_int32_t, st%h, out, detail)
    call expect(status == 0 .and. near(out, 300.0_c_double, 1.0e-8_c_double), "property by code")
    status = rm_steam_property_text("temperature", "pressure", 3.0_c_double, "enthalpy", st%h, out, detail)
    call expect(status == 0 .and. near(out, 300.0_c_double, 1.0e-8_c_double), "property_text")
    status = rm_steam_ionization_pkw_pt(10.0_c_double, 700.0_c_double, out, detail)
    call expect(status == 0 .and. out > 10.0_c_double .and. out < 30.0_c_double, "ionization_pkw_pt")
    status = rm_steam_ionization_pkw_saturated_liquid(500.0_c_double, out, detail)
    call expect(status == 0 .and. out > 10.0_c_double .and. out < 30.0_c_double, "ionization_pkw_saturated_liquid")
    status = rm_steam_ionization_pkw_pt(10.0_c_double, 400.0_c_double, out, detail)
    call expect(status == 0, "ionization_pkw_pt at 400 K")
    status = rm_steam_neutral_ph(10.0_c_double, 400.0_c_double, ph, detail)
    call expect(status == 0 .and. near(ph, out / 2.0_c_double, 1.0e-12_c_double), "neutral_ph is half of pKw")
    call expect(rm_steam_function_count() > 30, "function_count")
    a%size = int(storage_size(a) / 8, kind(a%size))
    b = a
    status = rm_steam_summary_merge(a, b)
    call expect(status == 0 .and. a%count == 0, "summary_merge of two empty summaries")
  end subroutine other_calls

end program pairs
