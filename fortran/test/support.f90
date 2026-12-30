! Helpers of the generated test c_compare.
module c_compare_support
  use, intrinsic :: iso_c_binding
  use ricemath_graphinv, only: rm_graphinv_graph
  implicit none
  integer :: failures = 0
  interface
    function c_ref(id, g, out, count) bind(c) result(status)
      import
      integer(c_int32_t), value :: id
      type(rm_graphinv_graph), intent(in) :: g
      type(c_ptr), value :: out
      integer(c_size_t), intent(inout) :: count
      integer(c_int32_t) :: status
    end function
  end interface
contains
  subroutine clear(p, bytes)
    type(c_ptr), intent(in) :: p
    integer(c_size_t), intent(in) :: bytes
    integer(c_int8_t), pointer :: view(:)
    call c_f_pointer(p, view, [bytes])
    view = 0
  end subroutine

  logical function same(a, b, bytes)
    type(c_ptr), intent(in) :: a, b
    integer(c_size_t), intent(in) :: bytes
    integer(c_int8_t), pointer :: x(:), y(:)
    call c_f_pointer(a, x, [bytes])
    call c_f_pointer(b, y, [bytes])
    same = all(x == y)
  end function
end module
