# Given the repository fixtures, when R calls the C library, then values and error kinds agree.
# The fixture folder comes from RICEMATH_FIXTURES (tools/gate.sh sets it); without it the tests skip.

fixtures <- Sys.getenv("RICEMATH_FIXTURES", "")
skip_if(fixtures == "", "RICEMATH_FIXTURES is not set")

read_fixture <- function(file) {
  lines <- readLines(file.path(fixtures, file), warn = FALSE)
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  parts <- strsplit(lines, "\t", fixed = TRUE)
  header <- parts[[1L]]
  rows <- lapply(parts[-1L], function(p) {
    p <- c(p, rep("-", length(header) - length(p)))
    stats::setNames(as.list(p), header)
  })
  rows
}

# "n:u-v,u-v" to a graph vector, or NULL for "-".
parse_graph <- function(text) {
  if (text == "-") return(NULL)
  n <- as.numeric(sub(":.*", "", text))
  rest <- sub("^[0-9]+:", "", text)
  ends <- if (nzchar(rest)) as.numeric(unlist(strsplit(rest, "[,-]"))) else numeric(0)
  graph_from_edges(n, ends)
}

parse_ints <- function(text) if (text == "-") numeric(0) else as.numeric(strsplit(text, ";", fixed = TRUE)[[1L]])

kinds <- c(InvalidInput = 1L, NoValue = 2L)

as_text <- function(value) {
  if (is.character(value)) value else sprintf("%.0f", as.numeric(value))
}

test_that("exact fixtures agree with the C library", {
  rows <- read_fixture("exact.tsv")
  expect_gt(length(rows), 800L)
  for (r in rows) {
    g <- parse_graph(r$graph)
    res <- graphinv_try(r$`function`, g, parse_ints(r$ints))
    label <- paste(r$`function`, r$case)
    if (r$error == "-") {
      expect_identical(res$status, 0L, label = label)
      expect_identical(as_text(res$value), strsplit(r$o, ";", fixed = TRUE)[[1L]], label = label)
    } else {
      expect_false(res$status == 0L, label = label)
      expect_identical(res$error$kind, kinds[[sub(":.*", "", r$error)]], label = label)
    }
  }
})

check_spectra <- function(file, eps, suffix) {
  rows <- read_fixture(file)
  expect_gt(length(rows), 100L)
  for (r in rows) {
    g <- parse_graph(r$graph)
    res <- graphinv_try(paste0(r$`function`, suffix), g, parse_ints(r$ints))
    label <- paste(r$`function`, r$case)
    if (r$error != "-") {
      expect_false(res$status == 0L, label = label)
      expect_identical(res$error$kind, kinds[[sub(":.*", "", r$error)]], label = label)
    } else {
      expect_identical(res$status, 0L, label = label)
      want <- if (r$o == "" || r$o == "-") numeric(0) else as.numeric(strsplit(r$o, ";", fixed = TRUE)[[1L]])
      expect_length(res$value, length(want))
      bound <- as.numeric(r$k) * eps * as.numeric(r$scale)
      if (length(want) > 0L) expect_lte(max(abs(res$value - want)), bound, label = label)
    }
  }
}

test_that("f64 spectrum fixtures agree within their bounds", {
  check_spectra("values.tsv", 2^-52, "")
})

test_that("f32 spectrum fixtures agree within their bounds", {
  check_spectra("values_f32.tsv", 2^-23, "_f32")
})
