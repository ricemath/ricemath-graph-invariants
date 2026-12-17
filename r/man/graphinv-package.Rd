\name{graphinv-package}
\alias{graphinv-package}
\alias{graphinv}
\alias{graph_from_edges}
\alias{graph_path}
\alias{graph_cycle}
\alias{graph_complete}
\alias{graph_petersen}
\alias{graphinv_try}
\alias{graphinv_version}
\alias{graphinv_functions}
\alias{chromatic_number}
\alias{spanning_tree_count}
\alias{adjacency_spectrum}
\alias{tutte_polynomial}
\title{Small Graph Invariants}
\description{
  Invariants of small simple graphs (up to 32 vertices): polynomials, spectra, counts and
  distances. Every function calls the C library of the ricemath graph invariants project.
}
\usage{
graph_from_edges(n, edges = integer(0))
graph_path(n)
graph_cycle(n)
graph_complete(n)
graph_petersen()
chromatic_number(g)
spanning_tree_count(g)
adjacency_spectrum(g, capacity = graph_order(g))
tutte_polynomial(g)
graphinv_try(name, graph = NULL, args = numeric(0))
graphinv_version()
graphinv_functions()
}
\arguments{
  \item{n}{number of vertices.}
  \item{edges}{two-column matrix of vertex pairs, vertices counted from 0.}
  \item{g, graph}{a graph made by a \code{graph_*} function.}
  \item{capacity}{length of the output slice given to the C library.}
  \item{name}{name of a C library function, without the prefix \code{rm_graphinv_}.}
  \item{args}{numeric arguments of the function.}
}
\value{
  Counts and polynomial coefficients that can exceed an R number come back as text in decimal
  digits. When the C library rejects the input, the function raises an error of class
  \code{graphinv_error}; \code{graphinv_try} returns the status instead.
}
\examples{
g <- graph_cycle(5)
chromatic_number(g)
}
