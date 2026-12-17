# Graphs are plain numeric vectors made by the graph_* functions: the order, then 32 adjacency rows.
# Every function calls the C library through .Call. When the library reports an error, the function
# raises an R error of class "graphinv_error"; the R session never stops.

.fail <- function(res, name) {
  e <- res$error
  msg <- sprintf("%s: %s (field '%s'): %s", name, e$kind_name, e$field, e$reason)
  stop(structure(class = c("graphinv_error", "error", "condition"),
                 list(message = msg, call = NULL, status = res$status, kind = e$kind,
                      kind_name = e$kind_name, field = e$field, reason = e$reason)))
}

# Low-level call: returns list(status, value) or list(status, error). The tests use it.
graphinv_try <- function(name, graph = NULL, args = numeric(0)) {
  .Call(gi_call, name, graph, as.numeric(args))
}

.run <- function(name, graph = NULL, args = numeric(0)) {
  res <- graphinv_try(name, graph, args)
  if (res$status != 0L) .fail(res, name)
  res$value
}

graphinv_version <- function() .Call(gi_version)
graphinv_functions <- function() .Call(gi_names)
graph_order <- function(g) as.integer(g[[1L]])

graph_petersen <- function() .run("graph_petersen")
graph_complete_bipartite <- function(a, b) .run("graph_complete_bipartite", NULL, c(a, b))
graph_grid <- function(r, c) .run("graph_grid", NULL, c(r, c))
# edges: a two-column matrix, or a vector u1, v1, u2, v2, ... of vertices counted from 0.
graph_from_edges <- function(n, edges = integer(0)) {
  .run("graph_from_edges", NULL, c(n, as.numeric(t(edges))))
}

.f32 <- function(x) c(x, paste0(x, "_f32"))
.with_graph <- c(
  "chromatic_number", "independence_number", "clique_number", "component_count", "diameter",
  "radius", "girth", "triangle_count", "wiener_index", "perfect_matching_count",
  "spanning_tree_count", "characteristic_polynomial", "laplacian_characteristic_polynomial",
  "chromatic_polynomial", "matching_polynomial", "independence_polynomial", "clique_polynomial",
  "tutte_polynomial", "signless_laplacian_characteristic_polynomial",
  "distance_characteristic_polynomial", "seidel_characteristic_polynomial",
  .f32(c("line_graph", "chromatic_index", "acyclic_orientation_count", "domination_polynomial",
         "domination_number", "independent_domination_number", "vertex_cover_number",
         "matching_number", "hosoya_index", "edge_cover_number", "center", "periphery",
         "is_bipartite", "odd_girth", "hyper_wiener_index", "degree_distance", "gutman_index",
         "flow_polynomial", "reliability_polynomial")))
.with_graph_and_number <- c(.f32("proper_colouring_count"), "walk_count", "closed_walk_count",
                            .f32("eccentricity"))
.with_order <- c(
  "graph_empty", "graph_path", "graph_cycle", "graph_complete", "graph_star", "graph_wheel",
  "graph_hypercube", "labeled_graph_count", "connected_labeled_graph_count",
  "labeled_tree_count", "unlabeled_graph_count", "unlabeled_tree_count",
  .f32(c("labeled_rooted_tree_count", "labeled_forest_count", "unlabeled_rooted_tree_count",
         "unlabeled_connected_graph_count", "unlabeled_forest_count",
         "labeled_even_graph_count", "labeled_bicoloured_graph_count")))
.spectra <- .f32(c("adjacency_spectrum", "laplacian_spectrum", "signless_laplacian_spectrum",
                   "normalized_laplacian_spectrum"))

.make_g <- function(nm) { force(nm); function(g) .run(nm, g) }
.make_gk <- function(nm) { force(nm); function(g, k) .run(nm, g, k) }
.make_n <- function(nm) { force(nm); function(n) .run(nm, NULL, n) }
.make_spectrum <- function(nm) {
  force(nm)
  function(g, capacity = graph_order(g)) .run(nm, g, capacity)
}
.make_matching <- function(nm) {
  force(nm)
  function(g, capacity = graph_order(g)) {
    matrix(.run(nm, g, capacity), ncol = 2L, byrow = TRUE)
  }
}

for (.nm in .with_graph) assign(.nm, .make_g(.nm))
for (.nm in .with_graph_and_number) assign(.nm, .make_gk(.nm))
for (.nm in .with_order) assign(.nm, .make_n(.nm))
for (.nm in .spectra) assign(.nm, .make_spectrum(.nm))
for (.nm in .f32("maximum_matching")) assign(.nm, .make_matching(.nm))
rm(.nm)
