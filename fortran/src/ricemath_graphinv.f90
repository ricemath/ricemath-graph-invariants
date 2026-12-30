!> Fortran interface to the C library ricemath-graph-invariants.
!> Each rm_graphinv_* function returns a status: 0 is success. It never stops the program.
module ricemath_graphinv
  use, intrinsic :: iso_c_binding
  implicit none
  public

  integer(c_int32_t), parameter :: RM_GRAPHINV_OK = 0
  integer(c_int32_t), parameter :: RM_GRAPHINV_INVALID_INPUT = 1
  integer(c_int32_t), parameter :: RM_GRAPHINV_NO_VALUE = 2
  integer(c_int32_t), parameter :: RM_GRAPHINV_NULL_POINTER = 3
  integer(c_int32_t), parameter :: RM_GRAPHINV_PANIC = 4
  integer(c_int32_t), parameter :: RM_GRAPHINV_UNKNOWN_ERROR = 5
  integer, parameter :: RM_GRAPHINV_MAX_VERTICES = 32
  integer, parameter :: RM_GRAPHINV_POLY_LEN = 33
  integer, parameter :: RM_GRAPHINV_MAX_TUTTE_EDGES = 24
  integer, parameter :: RM_GRAPHINV_TUTTE_LEN = 25

  type, bind(c) :: rm_graphinv_graph
    integer(c_int32_t) :: n = 0
    integer(c_int32_t) :: adjacency(32) = 0
  end type

  type, bind(c) :: rm_graphinv_i128
    integer(c_int64_t) :: lo = 0, hi = 0
  end type

  type, bind(c) :: rm_graphinv_u128
    integer(c_int64_t) :: lo = 0, hi = 0
  end type

  type, bind(c) :: rm_graphinv_poly
    integer(c_int32_t) :: degree = 0
    type(rm_graphinv_i128) :: coefficients(33)
  end type

  type, bind(c) :: rm_graphinv_tutte
    integer(c_int32_t) :: x_degree = 0, y_degree = 0
    integer(c_int64_t) :: coefficients(625) = 0
  end type

  type, bind(c) :: rm_graphinv_error_detail
    integer(c_int32_t) :: code = 0, set = 0
    integer(c_int64_t) :: expected = 0, found = 0, index = 0
    real(c_double) :: expected_value = 0, found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type

  include 'interfaces.inc'

  interface
    function rm_graphinv_error_kind(code) bind(c) result(kind)
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function
    function c_error_kind_name(code) bind(c, name='rm_graphinv_error_kind_name') result(p)
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: p
    end function
    function c_version() bind(c, name='rm_graphinv_version') result(p)
      import
      type(c_ptr) :: p
    end function
    pure function c_strlen(p) bind(c, name='strlen') result(n)
      import
      type(c_ptr), value :: p
      integer(c_size_t) :: n
    end function
  end interface

  private :: c_error_kind_name, c_version, c_strlen, c_text, decimal

contains

  !> The name of the error kind of a status.
  function rm_graphinv_error_kind_name(code) result(name)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: name
    name = c_text(c_error_kind_name(code))
  end function

  !> The version of the C library.
  function rm_graphinv_version() result(version)
    character(len=:), allocatable :: version
    version = c_text(c_version())
  end function

  !> The text of a character array of the error detail (field or reason).
  pure function rm_graphinv_string(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: text
    integer :: i
    text = ''
    do i = 1, size(chars)
      if (chars(i) == c_null_char) exit
      text = text // chars(i)
    end do
  end function

  !> A signed 128-bit number as decimal text.
  pure function rm_graphinv_i128_string(value) result(text)
    type(rm_graphinv_i128), intent(in) :: value
    character(len=:), allocatable :: text
    integer(c_int64_t) :: lo, hi
    lo = value%lo
    hi = value%hi
    if (hi >= 0) then
      text = decimal(lo, hi)
    else
      ! Two's complement: invert all bits and add 1.
      hi = not(hi)
      if (lo == 0) hi = hi + 1
      lo = not(lo)
      if (lo == -1) then
        lo = 0
      else
        lo = lo + 1
      end if
      text = '-' // decimal(lo, hi)
    end if
  end function

  !> An unsigned 128-bit number as decimal text.
  pure function rm_graphinv_u128_string(value) result(text)
    type(rm_graphinv_u128), intent(in) :: value
    character(len=:), allocatable :: text
    text = decimal(value%lo, value%hi)
  end function

  ! Long division by 10 over four 32-bit limbs.
  pure function decimal(lo, hi) result(text)
    integer(c_int64_t), intent(in) :: lo, hi
    character(len=:), allocatable :: text
    integer(c_int64_t) :: limb(4), rest, part
    integer :: i
    limb = [ibits(hi, 32, 32), ibits(hi, 0, 32), ibits(lo, 32, 32), ibits(lo, 0, 32)]
    text = ''
    do
      rest = 0
      do i = 1, 4
        part = rest * 4294967296_c_int64_t + limb(i)
        limb(i) = part / 10
        rest = mod(part, 10_c_int64_t)
      end do
      text = achar(iachar('0') + int(rest)) // text
      if (all(limb == 0)) exit
    end do
  end function

  function c_text(p) result(text)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    call c_f_pointer(p, chars, [c_strlen(p)])
    text = rm_graphinv_string(chars)
  end function
end module
