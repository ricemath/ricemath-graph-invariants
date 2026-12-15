// Package graphinvariants ports the Rust crate ricemath-graph-invariants in this
// repository. It calculates exact graph polynomials, spanning tree counts, graph
// family counts, distance invariants, and floating-point spectra of simple
// undirected graphs with at most 32 vertices. Vertices and edges are unweighted.
// Distances count edges. Spectra use the adjacency, Laplacian, signless Laplacian,
// or normalized Laplacian matrix.
//
// The package is pure Go. It uses only the Go standard library and needs no cgo.
//
// # Types and results
//
// [Graph] stores a graph as fixed adjacency bitsets. Its zero value has no
// vertices. Invariant functions take a nonnil *Graph. Graph edits return a copy.
// [IntPoly] holds signed 128-bit coefficients with math/big.Int values.
// [TuttePoly] holds unsigned 64-bit coefficients of a polynomial in two variables.
// Integer results keep the Rust crate's checked 128-bit bounds.
// The [Float] type set is ~float32 | ~float64. It includes defined types.
// Spectra write ascending eigenvalues into a caller's slice of either precision.
//
// # Errors
//
// Fallible functions return standard Go errors. Use errors.Is with
// [ErrInvalidInput] or [ErrNoValue] to test the kind. Use errors.As with
// *[InvalidInputError] or *[NoValueError] to read the details. These operations
// also work with wrapped errors. Inputs are checked in argument order.
//
// # Examples
//
// See the executable examples for [CharacteristicPolynomial],
// [ChromaticPolynomial], [IndependencePolynomial], and [ComponentCount].
// The package error example shows errors.Is and errors.As for an overflow.
package graphinvariants
