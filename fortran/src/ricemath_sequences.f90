! Bindings of the C library of ricemath-qinfo (capi/include/ricemath_qinfo.h).
! Every function of the header is declared with bind(c). Complex arrays are Fortran
! complex(c_double) or complex(c_float) arrays; they have the layout of the C structs.
! Pass c_null_ptr as the last argument (detail) when you do not need error detail.
module ricemath_qinfo
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer(c_int32_t), parameter, public :: RM_QINFO_OK = 0
  integer(c_int32_t), parameter, public :: RM_QINFO_INVALID_INPUT = 1
  integer(c_int32_t), parameter, public :: RM_QINFO_NO_VALUE = 2
  integer(c_int32_t), parameter, public :: RM_QINFO_NULL_POINTER = 3
  integer(c_int32_t), parameter, public :: RM_QINFO_PANIC = 4
  integer(c_int32_t), parameter, public :: RM_QINFO_UNKNOWN_ERROR = 5
  integer(c_int32_t), parameter, public :: RM_QINFO_SUBSYSTEM_A = 0
  integer(c_int32_t), parameter, public :: RM_QINFO_SUBSYSTEM_B = 1
  integer(c_int32_t), parameter, public :: RM_QINFO_PAULI_I = 0
  integer(c_int32_t), parameter, public :: RM_QINFO_PAULI_X = 1
  integer(c_int32_t), parameter, public :: RM_QINFO_PAULI_Y = 2
  integer(c_int32_t), parameter, public :: RM_QINFO_PAULI_Z = 3
  integer(c_int32_t), parameter, public :: RM_QINFO_CHANNEL_BIT_FLIP = 0
  integer(c_int32_t), parameter, public :: RM_QINFO_CHANNEL_PHASE_FLIP = 1
  integer(c_int32_t), parameter, public :: RM_QINFO_CHANNEL_BIT_PHASE_FLIP = 2
  integer(c_int32_t), parameter, public :: RM_QINFO_CHANNEL_DEPOLARIZING = 3
  integer(c_int32_t), parameter, public :: RM_QINFO_CHANNEL_AMPLITUDE_DAMPING = 4
  integer(c_int32_t), parameter, public :: RM_QINFO_CHANNEL_PHASE_DAMPING = 5
  integer(c_size_t), parameter, public :: RM_QINFO_MAX_DIM = 64

  public :: qinfo_error_kind, qinfo_error_kind_name, qinfo_version
  public :: rm_totient, rm_divisor_count, rm_mobius, rm_divisor_sigma, rm_omega, rm_big_omega, rm_binomial, rm_catalan, rm_bell, rm_factorial, rm_double_factorial, rm_subfactorial, rm_fibonacci, rm_lucas, rm_nth_prime, rm_stirling2, rm_stirling1, rm_polygonal, rm_pyramidal, rm_polygonal_index, rm_berlekamp_massey, rm_euler_transform, rm_inverse_euler_transform, rm_fibonacci_into, rm_partitions_into, rm_distinct_partitions_into, rm_primes_into, rm_fibonacci_index, rm_guess_linear_recurrence, rm_linear_recurrence_nth, rm_linear_recurrence_nth_mod, rm_is_prime, rm_next_prime, rm_prev_prime, rm_binomial_transform, rm_inverse_binomial_transform, rm_mobius_transform, rm_inverse_mobius_transform

  interface
    integer(c_int32_t) function c_error_kind(code) bind(C, name="rm_sequences_error_kind")
      import :: c_int32_t
      integer(c_int32_t), value :: code
    end function
    type(c_ptr) function c_error_kind_name(code) bind(C, name="rm_sequences_error_kind_name")
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
    end function
    type(c_ptr) function c_version() bind(C, name="rm_sequences_version")
      import :: c_ptr
    end function
    integer(c_int32_t) function c_totient(n, out, detail) bind(C, name="rm_sequences_totient")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_divisor_count(n, out, detail) bind(C, name="rm_sequences_divisor_count")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_mobius(n, out, detail) bind(C, name="rm_sequences_mobius")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int8_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_divisor_sigma(k, n, out, detail) bind(C, name="rm_sequences_divisor_sigma")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: k
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_omega(n, out, detail) bind(C, name="rm_sequences_omega")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int32_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_big_omega(n, out, detail) bind(C, name="rm_sequences_big_omega")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int32_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_binomial(n, k, out, detail) bind(C, name="rm_sequences_binomial")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: k
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_catalan(n, out, detail) bind(C, name="rm_sequences_catalan")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_bell(n, out, detail) bind(C, name="rm_sequences_bell")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_factorial(n, out, detail) bind(C, name="rm_sequences_factorial")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_double_factorial(n, out, detail) bind(C, name="rm_sequences_double_factorial")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_subfactorial(n, out, detail) bind(C, name="rm_sequences_subfactorial")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_fibonacci(n, out, detail) bind(C, name="rm_sequences_fibonacci")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_lucas(n, out, detail) bind(C, name="rm_sequences_lucas")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_nth_prime(n, out, detail) bind(C, name="rm_sequences_nth_prime")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_stirling2(n, k, out, detail) bind(C, name="rm_sequences_stirling2")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int32_t), value :: k
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_stirling1(n, k, out, detail) bind(C, name="rm_sequences_stirling1")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int32_t), value :: k
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_polygonal(s, n, out, detail) bind(C, name="rm_sequences_polygonal")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: s
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_pyramidal(s, n, out, detail) bind(C, name="rm_sequences_pyramidal")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: s
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_polygonal_index(s, x, out, found, detail) bind(C, name="rm_sequences_polygonal_index")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: s
      integer(c_int64_t), value :: x
      integer(c_int64_t), intent(out) :: out
      integer(c_int32_t), intent(out) :: found
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_berlekamp_massey(seq, seq_len, p, out, out_len, work, work_len, written, detail) bind(C, name="rm_sequences_berlekamp_massey")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), intent(in) :: seq(*)
      integer(c_size_t), value :: seq_len
      integer(c_int64_t), value :: p
      integer(c_int64_t) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_int64_t) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(out) :: written
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_euler_transform(a, a_len, out, out_len, work, work_len, detail) bind(C, name="rm_sequences_euler_transform")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      integer(rm_i128) :: out(*)
      integer(c_size_t), value :: out_len
      integer(rm_i128) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_inverse_euler_transform(b, b_len, out, out_len, work, work_len, detail) bind(C, name="rm_sequences_inverse_euler_transform")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: b(*)
      integer(c_size_t), value :: b_len
      integer(rm_i128) :: out(*)
      integer(c_size_t), value :: out_len
      integer(rm_i128) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_fibonacci_into(out, out_len, detail) bind(C, name="rm_sequences_fibonacci_into")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_partitions_into(out, out_len, detail) bind(C, name="rm_sequences_partitions_into")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_distinct_partitions_into(out, out_len, detail) bind(C, name="rm_sequences_distinct_partitions_into")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_primes_into(out, out_len, detail) bind(C, name="rm_sequences_primes_into")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_fibonacci_index(x, out, found, detail) bind(C, name="rm_sequences_fibonacci_index")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), value :: x
      integer(c_int32_t), intent(out) :: out
      integer(c_int32_t), intent(out) :: found
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_guess_linear_recurrence(seq, seq_len, out, out_len, work, work_len, written, found, detail) bind(C, name="rm_sequences_guess_linear_recurrence")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: seq(*)
      integer(c_size_t), value :: seq_len
      integer(rm_i128) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_int64_t) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(out) :: written
      integer(c_int32_t), intent(out) :: found
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_linear_recurrence_nth(coeffs, coeffs_len, init, init_len, n, work, work_len, out, detail) bind(C, name="rm_sequences_linear_recurrence_nth")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: coeffs(*)
      integer(c_size_t), value :: coeffs_len
      integer(rm_i128), intent(in) :: init(*)
      integer(c_size_t), value :: init_len
      integer(c_int64_t), value :: n
      integer(rm_i128) :: work(*)
      integer(c_size_t), value :: work_len
      integer(rm_i128), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_linear_recurrence_nth_mod(coeffs, coeffs_len, init, init_len, n, p, work, work_len, out, detail) bind(C, name="rm_sequences_linear_recurrence_nth_mod")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), intent(in) :: coeffs(*)
      integer(c_size_t), value :: coeffs_len
      integer(c_int64_t), intent(in) :: init(*)
      integer(c_size_t), value :: init_len
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: p
      integer(c_int64_t) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_is_prime(n, out, detail) bind(C, name="rm_sequences_is_prime")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int32_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_next_prime(n, out, detail) bind(C, name="rm_sequences_next_prime")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_prev_prime(n, out, detail) bind(C, name="rm_sequences_prev_prime")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_binomial_transform(a, a_len, out, out_len, detail) bind(C, name="rm_sequences_binomial_transform")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      integer(rm_i128) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_inverse_binomial_transform(a, a_len, out, out_len, detail) bind(C, name="rm_sequences_inverse_binomial_transform")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      integer(rm_i128) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_mobius_transform(a, a_len, out, out_len, detail) bind(C, name="rm_sequences_mobius_transform")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      integer(rm_i128) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_inverse_mobius_transform(a, a_len, out, out_len, detail) bind(C, name="rm_sequences_inverse_mobius_transform")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      integer(rm_i128) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
  end interface

contains
  function error_kind(code) result(kind)
    integer(c_int32_t), intent(in) :: code
    integer(c_int32_t) :: kind
    kind = c_error_kind(code)
  end function

  function c_text(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: a(:)
    integer :: n, i
    n = 0
    call c_f_pointer(p, a, [4096])
    do while (n < 4096)
      if (a(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = a(i)
    end do
  end function

  function error_kind_name(code) result(s)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: s
    s = c_text(c_error_kind_name(code))
  end function

  function version() result(s)
    character(len=:), allocatable :: s
    s = c_text(c_version())
  end function


  !> Calls rm_sequences_totient. Inputs, buffers and results are as in the C header.
  subroutine rm_totient(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_totient(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_divisor_count. Inputs, buffers and results are as in the C header.
  subroutine rm_divisor_count(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_divisor_count(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_mobius. Inputs, buffers and results are as in the C header.
  subroutine rm_mobius(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int8_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_mobius(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_divisor_sigma. Inputs, buffers and results are as in the C header.
  subroutine rm_divisor_sigma(k, n, out, status, detail)
    integer(c_int32_t), intent(in) :: k
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_divisor_sigma(k, n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_omega. Inputs, buffers and results are as in the C header.
  subroutine rm_omega(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_omega(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_big_omega. Inputs, buffers and results are as in the C header.
  subroutine rm_big_omega(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_big_omega(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_binomial. Inputs, buffers and results are as in the C header.
  subroutine rm_binomial(n, k, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: k
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_binomial(n, k, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_catalan. Inputs, buffers and results are as in the C header.
  subroutine rm_catalan(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_catalan(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_bell. Inputs, buffers and results are as in the C header.
  subroutine rm_bell(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_bell(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_factorial. Inputs, buffers and results are as in the C header.
  subroutine rm_factorial(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_factorial(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_double_factorial. Inputs, buffers and results are as in the C header.
  subroutine rm_double_factorial(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_double_factorial(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_subfactorial. Inputs, buffers and results are as in the C header.
  subroutine rm_subfactorial(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_subfactorial(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_fibonacci. Inputs, buffers and results are as in the C header.
  subroutine rm_fibonacci(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_fibonacci(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_lucas. Inputs, buffers and results are as in the C header.
  subroutine rm_lucas(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_lucas(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_nth_prime. Inputs, buffers and results are as in the C header.
  subroutine rm_nth_prime(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_nth_prime(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_stirling2. Inputs, buffers and results are as in the C header.
  subroutine rm_stirling2(n, k, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: k
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_stirling2(n, k, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_stirling1. Inputs, buffers and results are as in the C header.
  subroutine rm_stirling1(n, k, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: k
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_stirling1(n, k, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_polygonal. Inputs, buffers and results are as in the C header.
  subroutine rm_polygonal(s, n, out, status, detail)
    integer(c_int32_t), intent(in) :: s
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_polygonal(s, n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_pyramidal. Inputs, buffers and results are as in the C header.
  subroutine rm_pyramidal(s, n, out, status, detail)
    integer(c_int32_t), intent(in) :: s
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_pyramidal(s, n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_polygonal_index. Inputs, buffers and results are as in the C header.
  subroutine rm_polygonal_index(s, x, out, found, status, detail)
    integer(c_int32_t), intent(in) :: s
    integer(c_int64_t), intent(in) :: x
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: found
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    found = 0
    status = c_polygonal_index(s, x, out, found, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_berlekamp_massey. Inputs, buffers and results are as in the C header.
  subroutine rm_berlekamp_massey(seq, p, out, work, written, status, detail)
    integer(c_int64_t), intent(in) :: seq(:)
    integer(c_int64_t), intent(in) :: p
    integer(c_int64_t), intent(inout) :: out(:)
    integer(c_int64_t), intent(inout) :: work(:)
    integer(c_size_t), intent(out) :: written
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    written = 0
    status = c_berlekamp_massey(seq, int(size(seq), c_size_t), p, out, int(size(out), c_size_t), work, int(size(work), c_size_t), written, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_euler_transform. Inputs, buffers and results are as in the C header.
  subroutine rm_euler_transform(a, out, work, status, detail)
    integer(rm_i128), intent(in) :: a(:)
    integer(rm_i128), intent(inout) :: out(:)
    integer(rm_i128), intent(inout) :: work(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_euler_transform(a, int(size(a), c_size_t), out, int(size(out), c_size_t), work, int(size(work), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_inverse_euler_transform. Inputs, buffers and results are as in the C header.
  subroutine rm_inverse_euler_transform(b, out, work, status, detail)
    integer(rm_i128), intent(in) :: b(:)
    integer(rm_i128), intent(inout) :: out(:)
    integer(rm_i128), intent(inout) :: work(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_inverse_euler_transform(b, int(size(b), c_size_t), out, int(size(out), c_size_t), work, int(size(work), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_fibonacci_into. Inputs, buffers and results are as in the C header.
  subroutine rm_fibonacci_into(out, status, detail)
    integer(c_int64_t), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_fibonacci_into(out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_partitions_into. Inputs, buffers and results are as in the C header.
  subroutine rm_partitions_into(out, status, detail)
    integer(c_int64_t), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_partitions_into(out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_distinct_partitions_into. Inputs, buffers and results are as in the C header.
  subroutine rm_distinct_partitions_into(out, status, detail)
    integer(c_int64_t), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_distinct_partitions_into(out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_primes_into. Inputs, buffers and results are as in the C header.
  subroutine rm_primes_into(out, status, detail)
    integer(c_int64_t), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_primes_into(out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_fibonacci_index. Inputs, buffers and results are as in the C header.
  subroutine rm_fibonacci_index(x, out, found, status, detail)
    integer(rm_i128), intent(in) :: x
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: found
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    found = 0
    status = c_fibonacci_index(x, out, found, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_guess_linear_recurrence. Inputs, buffers and results are as in the C header.
  subroutine rm_guess_linear_recurrence(seq, out, work, written, found, status, detail)
    integer(rm_i128), intent(in) :: seq(:)
    integer(rm_i128), intent(inout) :: out(:)
    integer(c_int64_t), intent(inout) :: work(:)
    integer(c_size_t), intent(out) :: written
    integer(c_int32_t), intent(out) :: found
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    written = 0
    found = 0
    status = c_guess_linear_recurrence(seq, int(size(seq), c_size_t), out, int(size(out), c_size_t), work, int(size(work), c_size_t), written, found, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_linear_recurrence_nth. Inputs, buffers and results are as in the C header.
  subroutine rm_linear_recurrence_nth(coeffs, init, n, work, out, status, detail)
    integer(rm_i128), intent(in) :: coeffs(:)
    integer(rm_i128), intent(in) :: init(:)
    integer(c_int64_t), intent(in) :: n
    integer(rm_i128), intent(inout) :: work(:)
    integer(rm_i128), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_linear_recurrence_nth(coeffs, int(size(coeffs), c_size_t), init, int(size(init), c_size_t), n, work, int(size(work), c_size_t), out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_linear_recurrence_nth_mod. Inputs, buffers and results are as in the C header.
  subroutine rm_linear_recurrence_nth_mod(coeffs, init, n, p, work, out, status, detail)
    integer(c_int64_t), intent(in) :: coeffs(:)
    integer(c_int64_t), intent(in) :: init(:)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: p
    integer(c_int64_t), intent(inout) :: work(:)
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_linear_recurrence_nth_mod(coeffs, int(size(coeffs), c_size_t), init, int(size(init), c_size_t), n, p, work, int(size(work), c_size_t), out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_is_prime. Inputs, buffers and results are as in the C header.
  subroutine rm_is_prime(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_is_prime(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_next_prime. Inputs, buffers and results are as in the C header.
  subroutine rm_next_prime(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_next_prime(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_prev_prime. Inputs, buffers and results are as in the C header.
  subroutine rm_prev_prime(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_prev_prime(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_binomial_transform. Inputs, buffers and results are as in the C header.
  subroutine rm_binomial_transform(a, out, status, detail)
    integer(rm_i128), intent(in) :: a(:)
    integer(rm_i128), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_binomial_transform(a, int(size(a), c_size_t), out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_inverse_binomial_transform. Inputs, buffers and results are as in the C header.
  subroutine rm_inverse_binomial_transform(a, out, status, detail)
    integer(rm_i128), intent(in) :: a(:)
    integer(rm_i128), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_inverse_binomial_transform(a, int(size(a), c_size_t), out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_mobius_transform. Inputs, buffers and results are as in the C header.
  subroutine rm_mobius_transform(a, out, status, detail)
    integer(rm_i128), intent(in) :: a(:)
    integer(rm_i128), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_mobius_transform(a, int(size(a), c_size_t), out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_inverse_mobius_transform. Inputs, buffers and results are as in the C header.
  subroutine rm_inverse_mobius_transform(a, out, status, detail)
    integer(rm_i128), intent(in) :: a(:)
    integer(rm_i128), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_inverse_mobius_transform(a, int(size(a), c_size_t), out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

end module ricemath_sequences
