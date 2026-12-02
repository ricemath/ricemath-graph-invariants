// Package graphinvariants ports the Rust crate ricemath-graph-invariants in this
// repository: exact graph polynomials, spanning tree counts, graph family counts,
// distance invariants, and floating-point spectra of simple undirected graphs with at most 32 vertices.
// Vertices and edges are unweighted; distances count edges, and spectra use the
// adjacency, Laplacian, signless Laplacian, or normalized Laplacian matrix.
package graphinvariants

// Version is the version of the Rust crate ported by this module.
const Version = "0.1.0"

// Float is the supported floating-point precision, including user-defined types.
type Float interface{ ~float32 | ~float64 }
