program demo
  use, intrinsic :: iso_c_binding
  use ricemath_graphinv
  implicit none
  ! Four towns in a ring, joined by four roads.
  integer(c_size_t), parameter :: roads(8) = [0, 1, 1, 2, 2, 3, 3, 0]
  type(rm_graphinv_graph) :: g
  type(rm_graphinv_u128) :: trees
  type(rm_graphinv_error_detail) :: detail
  integer(c_size_t) :: diameter
  integer(c_int32_t) :: status

  status = rm_graphinv_graph_from_edges(4_c_size_t, roads, 4_c_size_t, g)
  if (status /= RM_GRAPHINV_OK) error stop 'cannot build the graph'
  status = rm_graphinv_spanning_tree_count(g, trees)
  if (status /= RM_GRAPHINV_OK) error stop 'cannot count'
  status = rm_graphinv_diameter(g, diameter)
  if (status /= RM_GRAPHINV_OK) error stop 'cannot measure'
  print '(2a)', 'spanning trees: ', rm_graphinv_u128_string(trees)
  print '(a, i0)', 'diameter: ', diameter

  ! A graph may have at most 32 vertices.
  status = rm_graphinv_graph_path(40_c_size_t, g, detail)
  if (status /= RM_GRAPHINV_OK) then
    print '(4a)', 'error: ', rm_graphinv_error_kind_name(status), ' in ', &
      rm_graphinv_string(detail%field)
  end if
end program
