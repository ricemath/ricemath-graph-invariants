# Given each function of the C header, when R calls it, then the result is the known value or an R error.

test_that("every function of the C table has an R function", {
  for (nm in graphinv_functions()) expect_true(exists(nm, mode = "function"), info = nm)
})

test_that("every function runs on a small graph and agrees with a known value", {
  p5 <- graph_path(5)
  expect_identical(chromatic_number(p5), 2)
  expect_identical(spanning_tree_count(graph_cycle(5)), "5")
  expect_identical(triangle_count(graph_complete(4)), "4")
  expect_identical(diameter(p5), 4)
  expect_identical(is_bipartite(p5), TRUE)
  expect_identical(wiener_index(p5), "20")
  expect_identical(proper_colouring_count(graph_complete(3), 3), "6")
  expect_identical(walk_count(graph_path(2), 3), "2")
  expect_identical(eccentricity(p5, 0), 4)
  expect_identical(labeled_tree_count(5), "125")
  expect_identical(unlabeled_tree_count(6), "6")
  expect_identical(laplacian_characteristic_polynomial(graph_complete(2)), c("0", "-2", "1"))
  expect_identical(tutte_polynomial(graph_complete(2))[1:2], c("1", "0"))
  expect_equal(adjacency_spectrum(graph_complete(2)), c(-1, 1))
  expect_equal(nrow(maximum_matching(p5)), 2L)
  expect_equal(girth(graph_petersen()), 5)
  expect_equal(graph_order(line_graph(graph_cycle(6))), 6L)
})

test_that("every function of the table runs without stopping the session", {
  g <- graph_petersen()
  for (nm in graphinv_functions()) {
    res <- tryCatch(
      if (startsWith(nm, "graph_")) NULL
      else if (grepl("count", nm) && !grepl("walk|colouring|orientation|matching|hosoya", nm)) graphinv_try(nm, NULL, 6)
      else graphinv_try(nm, g, if (grepl("spectrum|matching", nm)) 10 else 2),
      error = function(e) e)
    expect_false(inherits(res, "error"), info = nm)
  }
})

test_that("input the C library rejects gives an R error and the session goes on", {
  expect_error(graph_path(33), class = "graphinv_error")
  expect_error(graph_from_edges(3, c(0, 5)), class = "graphinv_error")
  expect_error(graph_from_edges(3, c(0, 0)), class = "graphinv_error")
  expect_error(graph_from_edges(3, c(-1, 2)), class = "graphinv_error")
  expect_error(adjacency_spectrum(graph_path(5), 2), class = "graphinv_error")
  expect_error(spanning_tree_count(graph_empty(2)), class = "graphinv_error")
  expect_error(eccentricity(graph_path(3), 7), class = "graphinv_error")
  expect_error(labeled_graph_count(1000), class = "graphinv_error")
  expect_error(walk_count(graph_path(3), 1000), class = "graphinv_error")
  e <- tryCatch(graph_path(33), graphinv_error = function(e) e)
  expect_identical(e$kind, 1L)
  expect_identical(e$kind_name, "invalid_input")
  res <- graphinv_try("graph_path", NULL, 33)
  expect_false(res$status == 0L)
  # A fake graph vector is rejected as invalid input by the C library, not by a crash.
  bad <- c(40, rep(0, 32))
  expect_false(graphinv_try("girth", bad)$status == 0L)
  expect_error(graphinv_try("girth", 1:3), "graph")
  expect_error(graphinv_try("no_such_function"), "unknown function")
  expect_identical(graph_order(graph_path(4)), 4L)
})

test_that("the library version is a string", {
  expect_type(graphinv_version(), "character")
})
