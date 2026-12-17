! Replays the fixture rows of tests/fixtures/ through the Fortran binding.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_graphinv
  implicit none
  integer, parameter :: LINE = 40000
  integer :: failures = 0, rows = 0

  call replay_exact('../tests/fixtures/exact.tsv')
  call replay_spectra('../tests/fixtures/values.tsv', .false.)
  call replay_spectra('../tests/fixtures/values_f32.tsv', .true.)
  print *, 'replay: rows', rows, 'failed', failures
  if (failures > 0 .or. rows == 0) error stop 'replay failed'

contains

  ! The tab-separated field number k (from 1) of a row.
  function field(row, k) result(text)
    character(len=*), intent(in) :: row
    integer, intent(in) :: k
    character(len=:), allocatable :: text
    integer :: i, first, last
    first = 1
    do i = 2, k
      first = first + index(row(first:), achar(9))
    end do
    last = index(row(first:), achar(9))
    if (last == 0) then
      text = trim(row(first:))
    else
      text = row(first:first + last - 2)
    end if
  end function

  function number(value) result(text)
    integer(c_int64_t), intent(in) :: value
    character(len=:), allocatable :: text
    character(len=24) :: buffer
    write (buffer, '(i0)') value
    text = trim(buffer)
  end function

  ! Builds the graph of a field n:u-v,u-v,... ('-' is the graph with no vertex).
  subroutine build(spec, g)
    character(len=*), intent(in) :: spec
    type(rm_graphinv_graph), intent(inout) :: g
    integer(c_size_t) :: edges(1024), n, m
    integer :: colon, first, last, dash
    n = 0
    m = 0
    if (spec /= '-') then
      colon = index(spec, ':')
      read (spec(:colon - 1), *) n
      first = colon + 1
      do while (first <= len(spec))
        last = index(spec(first:), ',') + first - 1
        if (last < first) last = len(spec) + 1
        dash = index(spec(first:), '-') + first - 1
        read (spec(first:dash - 1), *) edges(2 * m + 1)
        read (spec(dash + 1:last - 1), *) edges(2 * m + 2)
        m = m + 1
        first = last + 1
      end do
    end if
    if (rm_graphinv_graph_from_edges(n, edges, m, g) /= 0) error stop 'bad graph'
  end subroutine

  subroutine replay_exact(path)
    character(len=*), intent(in) :: path
    character(len=LINE) :: row
    character(len=:), allocatable :: name, got, want, wanted_error
    type(rm_graphinv_graph) :: g
    type(rm_graphinv_error_detail) :: detail
    integer(c_int32_t) :: status
    integer :: unit, ios
    logical :: header, ok
    header = .true.
    open (newunit=unit, file=path, status='old', action='read')
    do
      read (unit, '(a)', iostat=ios) row
      if (ios /= 0) exit
      if (row(1:1) == '#') cycle
      if (header) then
        header = .false.
        cycle
      end if
      name = field(row, 1)
      call build(field(row, 3), g)
      wanted_error = field(row, 5)
      want = field(row, 6)
      call call_exact(name, g, field(row, 4), detail, status, got)
      if (wanted_error == '-') then
        ok = status == RM_GRAPHINV_OK .and. got == want
      else if (wanted_error == 'NoValue') then
        ok = rm_graphinv_error_kind(status) == RM_GRAPHINV_NO_VALUE
      else
        ok = rm_graphinv_error_kind(status) == RM_GRAPHINV_INVALID_INPUT .and. &
             'InvalidInput:' // rm_graphinv_string(detail%field) == wanted_error
      end if
      call record(ok, name // ' ' // field(row, 2))
    end do
    close (unit)
  end subroutine

  subroutine record(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    rows = rows + 1
    if (ok) return
    failures = failures + 1
    print *, 'failed row: ', label
  end subroutine

  subroutine call_exact(name, g, ints, d, status, got)
    character(len=*), intent(in) :: name, ints
    type(rm_graphinv_graph), intent(in) :: g
    type(rm_graphinv_error_detail), intent(inout) :: d
    integer(c_int32_t), intent(out) :: status
    character(len=:), allocatable, intent(out) :: got
    integer(c_size_t) :: n, s
    integer(c_int64_t) :: q
    type(rm_graphinv_u128) :: u
    type(rm_graphinv_poly) :: p
    type(rm_graphinv_tutte) :: t
    integer :: i, j
    n = 0
    if (ints /= '-') read (ints, *) n
    s = 0
    q = 0
    select case (name)
    case ('spanning_tree_count')
      status = rm_graphinv_spanning_tree_count(g, u, d)
      got = rm_graphinv_u128_string(u)
    case ('perfect_matching_count')
      status = rm_graphinv_perfect_matching_count(g, u, d)
      got = rm_graphinv_u128_string(u)
    case ('labeled_graph_count')
      status = rm_graphinv_labeled_graph_count(n, u, d)
      got = rm_graphinv_u128_string(u)
    case ('connected_labeled_graph_count')
      status = rm_graphinv_connected_labeled_graph_count(n, u, d)
      got = rm_graphinv_u128_string(u)
    case ('labeled_tree_count')
      status = rm_graphinv_labeled_tree_count(n, u, d)
      got = rm_graphinv_u128_string(u)
    case ('unlabeled_graph_count')
      status = rm_graphinv_unlabeled_graph_count(n, u, d)
      got = rm_graphinv_u128_string(u)
    case ('unlabeled_tree_count')
      status = rm_graphinv_unlabeled_tree_count(n, u, d)
      got = rm_graphinv_u128_string(u)
    case ('chromatic_number')
      status = rm_graphinv_chromatic_number(g, s, d)
      got = number(int(s, c_int64_t))
    case ('clique_number')
      status = rm_graphinv_clique_number(g, s, d)
      got = number(int(s, c_int64_t))
    case ('independence_number')
      status = rm_graphinv_independence_number(g, s, d)
      got = number(int(s, c_int64_t))
    case ('component_count')
      status = rm_graphinv_component_count(g, s, d)
      got = number(int(s, c_int64_t))
    case ('diameter')
      status = rm_graphinv_diameter(g, s, d)
      got = number(int(s, c_int64_t))
    case ('radius')
      status = rm_graphinv_radius(g, s, d)
      got = number(int(s, c_int64_t))
    case ('girth')
      status = rm_graphinv_girth(g, s, d)
      got = number(int(s, c_int64_t))
    case ('triangle_count')
      status = rm_graphinv_triangle_count(g, q, d)
      got = number(q)
    case ('wiener_index')
      status = rm_graphinv_wiener_index(g, q, d)
      got = number(q)
    case ('tutte_polynomial')
      status = rm_graphinv_tutte_polynomial(g, t, d)
      got = number(int(t%x_degree, c_int64_t)) // ';' // number(int(t%y_degree, c_int64_t))
      do i = 0, t%x_degree
        do j = 0, t%y_degree
          got = got // ';' // number(t%coefficients(i * RM_GRAPHINV_TUTTE_LEN + j + 1))
        end do
      end do
    case default
      select case (name)
      case ('characteristic_polynomial')
        status = rm_graphinv_characteristic_polynomial(g, p, d)
      case ('laplacian_characteristic_polynomial')
        status = rm_graphinv_laplacian_characteristic_polynomial(g, p, d)
      case ('chromatic_polynomial')
        status = rm_graphinv_chromatic_polynomial(g, p, d)
      case ('matching_polynomial')
        status = rm_graphinv_matching_polynomial(g, p, d)
      case ('independence_polynomial')
        status = rm_graphinv_independence_polynomial(g, p, d)
      case ('clique_polynomial')
        status = rm_graphinv_clique_polynomial(g, p, d)
      case default
        error stop 'unknown function in the fixtures'
      end select
      got = rm_graphinv_i128_string(p%coefficients(1))
      do i = 1, p%degree
        got = got // ';' // rm_graphinv_i128_string(p%coefficients(i + 1))
      end do
    end select
  end subroutine

  subroutine replay_spectra(path, single)
    character(len=*), intent(in) :: path
    logical, intent(in) :: single
    character(len=LINE) :: row
    character(len=:), allocatable :: name, wanted_error, list, item
    type(rm_graphinv_graph) :: g
    type(rm_graphinv_error_detail) :: detail
    real(c_double) :: y(64), want, scale, k, bound
    real(c_float) :: z(64)
    integer(c_size_t) :: n, count, i
    integer(c_int32_t) :: status
    integer :: unit, ios, last
    logical :: header, ok
    header = .true.
    open (newunit=unit, file=path, status='old', action='read')
    do
      read (unit, '(a)', iostat=ios) row
      if (ios /= 0) exit
      if (row(1:1) == '#') cycle
      if (header) then
        header = .false.
        cycle
      end if
      name = field(row, 1)
      call build(field(row, 3), g)
      item = field(row, 4)
      read (item, *) n
      wanted_error = field(row, 5)
      count = 0
      if (single) then
        select case (name)
        case ('adjacency_spectrum')
          status = rm_graphinv_adjacency_spectrum_f32(g, z, n, count, detail)
        case ('laplacian_spectrum')
          status = rm_graphinv_laplacian_spectrum_f32(g, z, n, count, detail)
        case ('signless_laplacian_spectrum')
          status = rm_graphinv_signless_laplacian_spectrum_f32(g, z, n, count, detail)
        case default
          status = rm_graphinv_normalized_laplacian_spectrum_f32(g, z, n, count, detail)
        end select
        y(:count) = real(z(:count), c_double)
      else
        select case (name)
        case ('adjacency_spectrum')
          status = rm_graphinv_adjacency_spectrum(g, y, n, count, detail)
        case ('laplacian_spectrum')
          status = rm_graphinv_laplacian_spectrum(g, y, n, count, detail)
        case ('signless_laplacian_spectrum')
          status = rm_graphinv_signless_laplacian_spectrum(g, y, n, count, detail)
        case default
          status = rm_graphinv_normalized_laplacian_spectrum(g, y, n, count, detail)
        end select
      end if
      if (wanted_error == '-') then
        item = field(row, 7)
        read (item, *) scale
        item = field(row, 8)
        read (item, *) k
        bound = k * scale * merge(real(epsilon(1.0_c_float), c_double), &
                                  epsilon(1.0_c_double), single)
        list = field(row, 6)
        if (list == '-') list = ''
        ok = status == RM_GRAPHINV_OK
        do i = 1, count
          if (.not. ok .or. len(list) == 0) exit
          last = index(list, ';')
          if (last == 0) last = len(list) + 1
          item = list(:last - 1)
          read (item, *) want
          ok = abs(y(i) - want) <= bound
          list = list(min(last + 1, len(list) + 1):)
        end do
        ok = ok .and. len(list) == 0 .and. i == count + 1
      else
        ok = status /= RM_GRAPHINV_OK
      end if
      call record(ok, name // ' ' // field(row, 2))
    end do
    close (unit)
  end subroutine
end program
