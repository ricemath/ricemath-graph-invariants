//go:build cgo

package graphinvariantscgo

/*
#include "ricemath_graphinv.h"
*/
import "C"

import (
	"math/big"

	pure "github.com/ricemath/ricemath-graph-invariants-rust/go"
)

// This file wraps the 34 C extension exports (the f64 ABI names) so that the
// extension functions can be replayed through cgo against the oracle rows.

type (
	cDetail = C.rm_graphinv_error_detail
	cGraphT = C.rm_graphinv_graph
)

func onGraph[R, T any](g *pure.Graph, f func(*cGraphT, *R, *cDetail) C.int32_t, convert func(*R) (T, error)) (T, error) {
	cg := cGraph(g)
	return call(func(out *R, d *cDetail) C.int32_t { return f(&cg, out, d) }, convert, "g")
}

func onGraphInt[R, T any](g *pure.Graph, name string, f func(*cGraphT, *R, *cDetail) C.int32_t, convert func(*R) (T, error)) (T, error) {
	cg := cGraph(g)
	return call(func(out *R, d *cDetail) C.int32_t { return f(&cg, out, d) }, convert, "g", name)
}

func onOrder(n int, f func(C.size_t, *C.rm_graphinv_u128, *cDetail) C.int32_t) (*big.Int, error) {
	return call(func(out *C.rm_graphinv_u128, d *cDetail) C.int32_t { return f(C.size_t(n), out, d) }, unsigned, "n")
}

func vertexSet(v *C.uint32_t) (uint32, error) { return uint32(*v), nil }
func truth(v *C.int32_t) (bool, error)        { return *v != 0, nil }

// SignlessLaplacianCharacteristicPolynomial computes det(xI - Q) through Rust.
func SignlessLaplacianCharacteristicPolynomial(g *pure.Graph) (pure.IntPoly, error) {
	return onGraph(g, func(c *cGraphT, o *C.rm_graphinv_poly, d *cDetail) C.int32_t {
		return C.rm_graphinv_signless_laplacian_characteristic_polynomial(c, o, d)
	}, polynomial)
}

// DistanceCharacteristicPolynomial computes det(xI - D) through Rust.
func DistanceCharacteristicPolynomial(g *pure.Graph) (pure.IntPoly, error) {
	return onGraph(g, func(c *cGraphT, o *C.rm_graphinv_poly, d *cDetail) C.int32_t {
		return C.rm_graphinv_distance_characteristic_polynomial(c, o, d)
	}, polynomial)
}

// SeidelCharacteristicPolynomial computes det(xI - S) through Rust.
func SeidelCharacteristicPolynomial(g *pure.Graph) (pure.IntPoly, error) {
	return onGraph(g, func(c *cGraphT, o *C.rm_graphinv_poly, d *cDetail) C.int32_t {
		return C.rm_graphinv_seidel_characteristic_polynomial(c, o, d)
	}, polynomial)
}

// DominationPolynomial computes the domination polynomial through Rust.
func DominationPolynomial(g *pure.Graph) (pure.IntPoly, error) {
	return onGraph(g, func(c *cGraphT, o *C.rm_graphinv_poly, d *cDetail) C.int32_t {
		return C.rm_graphinv_domination_polynomial(c, o, d)
	}, polynomial)
}

// FlowPolynomial computes the flow polynomial through Rust.
func FlowPolynomial(g *pure.Graph) (pure.IntPoly, error) {
	return onGraph(g, func(c *cGraphT, o *C.rm_graphinv_poly, d *cDetail) C.int32_t {
		return C.rm_graphinv_flow_polynomial(c, o, d)
	}, polynomial)
}

// ReliabilityPolynomial computes the reliability polynomial through Rust.
func ReliabilityPolynomial(g *pure.Graph) (pure.IntPoly, error) {
	return onGraph(g, func(c *cGraphT, o *C.rm_graphinv_poly, d *cDetail) C.int32_t {
		return C.rm_graphinv_reliability_polynomial(c, o, d)
	}, polynomial)
}

// LineGraph computes the line graph through Rust.
func LineGraph(g *pure.Graph) (pure.Graph, error) {
	return onGraph(g, func(c *cGraphT, o *cGraphT, d *cDetail) C.int32_t {
		return C.rm_graphinv_line_graph(c, o, d)
	}, goGraph)
}

func sizeOn(g *pure.Graph, f func(*cGraphT, *C.size_t, *cDetail) C.int32_t) (int, error) {
	return onGraph(g, f, integer)
}

// ChromaticIndex computes the chromatic index through Rust.
func ChromaticIndex(g *pure.Graph) (int, error) {
	return sizeOn(g, func(c *cGraphT, o *C.size_t, d *cDetail) C.int32_t { return C.rm_graphinv_chromatic_index(c, o, d) })
}

// DominationNumber computes the domination number through Rust.
func DominationNumber(g *pure.Graph) (int, error) {
	return sizeOn(g, func(c *cGraphT, o *C.size_t, d *cDetail) C.int32_t { return C.rm_graphinv_domination_number(c, o, d) })
}

// IndependentDominationNumber computes the independent domination number through Rust.
func IndependentDominationNumber(g *pure.Graph) (int, error) {
	return sizeOn(g, func(c *cGraphT, o *C.size_t, d *cDetail) C.int32_t {
		return C.rm_graphinv_independent_domination_number(c, o, d)
	})
}

// VertexCoverNumber computes the vertex cover number through Rust.
func VertexCoverNumber(g *pure.Graph) (int, error) {
	return sizeOn(g, func(c *cGraphT, o *C.size_t, d *cDetail) C.int32_t { return C.rm_graphinv_vertex_cover_number(c, o, d) })
}

// MatchingNumber computes the matching number through Rust.
func MatchingNumber(g *pure.Graph) (int, error) {
	return sizeOn(g, func(c *cGraphT, o *C.size_t, d *cDetail) C.int32_t { return C.rm_graphinv_matching_number(c, o, d) })
}

// EdgeCoverNumber computes the edge cover number through Rust.
func EdgeCoverNumber(g *pure.Graph) (int, error) {
	return sizeOn(g, func(c *cGraphT, o *C.size_t, d *cDetail) C.int32_t { return C.rm_graphinv_edge_cover_number(c, o, d) })
}

// OddGirth computes the odd girth through Rust.
func OddGirth(g *pure.Graph) (int, error) {
	return sizeOn(g, func(c *cGraphT, o *C.size_t, d *cDetail) C.int32_t { return C.rm_graphinv_odd_girth(c, o, d) })
}

// AcyclicOrientationCount computes the number of acyclic orientations through Rust.
func AcyclicOrientationCount(g *pure.Graph) (*big.Int, error) {
	return onGraph(g, func(c *cGraphT, o *C.rm_graphinv_u128, d *cDetail) C.int32_t {
		return C.rm_graphinv_acyclic_orientation_count(c, o, d)
	}, unsigned)
}

// HosoyaIndex computes the Hosoya index through Rust.
func HosoyaIndex(g *pure.Graph) (*big.Int, error) {
	return onGraph(g, func(c *cGraphT, o *C.rm_graphinv_u128, d *cDetail) C.int32_t {
		return C.rm_graphinv_hosoya_index(c, o, d)
	}, unsigned)
}

// Center returns the center as a vertex bit set through Rust.
func Center(g *pure.Graph) (uint32, error) {
	return onGraph(g, func(c *cGraphT, o *C.uint32_t, d *cDetail) C.int32_t { return C.rm_graphinv_center(c, o, d) }, vertexSet)
}

// Periphery returns the periphery as a vertex bit set through Rust.
func Periphery(g *pure.Graph) (uint32, error) {
	return onGraph(g, func(c *cGraphT, o *C.uint32_t, d *cDetail) C.int32_t { return C.rm_graphinv_periphery(c, o, d) }, vertexSet)
}

// IsBipartite tells whether the graph is bipartite through Rust.
func IsBipartite(g *pure.Graph) (bool, error) {
	return onGraph(g, func(c *cGraphT, o *C.int32_t, d *cDetail) C.int32_t { return C.rm_graphinv_is_bipartite(c, o, d) }, truth)
}

// DegreeDistance computes the degree distance through Rust.
func DegreeDistance(g *pure.Graph) (uint64, error) {
	return onGraph(g, func(c *cGraphT, o *C.uint64_t, d *cDetail) C.int32_t { return C.rm_graphinv_degree_distance(c, o, d) }, count64)
}

// GutmanIndex computes the Gutman index through Rust.
func GutmanIndex(g *pure.Graph) (uint64, error) {
	return onGraph(g, func(c *cGraphT, o *C.uint64_t, d *cDetail) C.int32_t { return C.rm_graphinv_gutman_index(c, o, d) }, count64)
}

// HyperWienerIndex computes the hyper-Wiener index through Rust.
func HyperWienerIndex(g *pure.Graph) (uint64, error) {
	return onGraph(g, func(c *cGraphT, o *C.uint64_t, d *cDetail) C.int32_t {
		return C.rm_graphinv_hyper_wiener_index(c, o, d)
	}, count64)
}

// LabeledRootedTreeCount counts labeled rooted trees on n vertices through Rust.
func LabeledRootedTreeCount(n int) (*big.Int, error) {
	return onOrder(n, func(m C.size_t, o *C.rm_graphinv_u128, d *cDetail) C.int32_t {
		return C.rm_graphinv_labeled_rooted_tree_count(m, o, d)
	})
}

// LabeledForestCount counts labeled forests on n vertices through Rust.
func LabeledForestCount(n int) (*big.Int, error) {
	return onOrder(n, func(m C.size_t, o *C.rm_graphinv_u128, d *cDetail) C.int32_t {
		return C.rm_graphinv_labeled_forest_count(m, o, d)
	})
}

// UnlabeledRootedTreeCount counts unlabeled rooted trees on n vertices through Rust.
func UnlabeledRootedTreeCount(n int) (*big.Int, error) {
	return onOrder(n, func(m C.size_t, o *C.rm_graphinv_u128, d *cDetail) C.int32_t {
		return C.rm_graphinv_unlabeled_rooted_tree_count(m, o, d)
	})
}

// UnlabeledConnectedGraphCount counts unlabeled connected graphs on n vertices through Rust.
func UnlabeledConnectedGraphCount(n int) (*big.Int, error) {
	return onOrder(n, func(m C.size_t, o *C.rm_graphinv_u128, d *cDetail) C.int32_t {
		return C.rm_graphinv_unlabeled_connected_graph_count(m, o, d)
	})
}

// UnlabeledForestCount counts unlabeled forests on n vertices through Rust.
func UnlabeledForestCount(n int) (*big.Int, error) {
	return onOrder(n, func(m C.size_t, o *C.rm_graphinv_u128, d *cDetail) C.int32_t {
		return C.rm_graphinv_unlabeled_forest_count(m, o, d)
	})
}

// LabeledEvenGraphCount counts labeled even graphs on n vertices through Rust.
func LabeledEvenGraphCount(n int) (*big.Int, error) {
	return onOrder(n, func(m C.size_t, o *C.rm_graphinv_u128, d *cDetail) C.int32_t {
		return C.rm_graphinv_labeled_even_graph_count(m, o, d)
	})
}

// LabeledBicolouredGraphCount counts labeled bicoloured graphs on n vertices through Rust.
func LabeledBicolouredGraphCount(n int) (*big.Int, error) {
	return onOrder(n, func(m C.size_t, o *C.rm_graphinv_u128, d *cDetail) C.int32_t {
		return C.rm_graphinv_labeled_bicoloured_graph_count(m, o, d)
	})
}

// Eccentricity computes the eccentricity of vertex v through Rust.
func Eccentricity(g *pure.Graph, v int) (int, error) {
	return onGraphInt(g, "v", func(c *cGraphT, o *C.size_t, d *cDetail) C.int32_t {
		return C.rm_graphinv_eccentricity(c, C.size_t(v), o, d)
	}, integer)
}

// ProperColouringCount counts proper colourings with k colours through Rust.
func ProperColouringCount(g *pure.Graph, k int) (*big.Int, error) {
	return onGraphInt(g, "k", func(c *cGraphT, o *C.rm_graphinv_u128, d *cDetail) C.int32_t {
		return C.rm_graphinv_proper_colouring_count(c, C.uint32_t(k), o, d)
	}, unsigned)
}

// WalkCount counts walks of length k through Rust.
func WalkCount(g *pure.Graph, k int) (*big.Int, error) {
	return onGraphInt(g, "k", func(c *cGraphT, o *C.rm_graphinv_u128, d *cDetail) C.int32_t {
		return C.rm_graphinv_walk_count(c, C.uint32_t(k), o, d)
	}, unsigned)
}

// ClosedWalkCount counts closed walks of length k through Rust.
func ClosedWalkCount(g *pure.Graph, k int) (*big.Int, error) {
	return onGraphInt(g, "k", func(c *cGraphT, o *C.rm_graphinv_u128, d *cDetail) C.int32_t {
		return C.rm_graphinv_closed_walk_count(c, C.uint32_t(k), o, d)
	}, unsigned)
}

// MaximumMatching returns the pairs of one maximum matching through Rust.
func MaximumMatching(g *pure.Graph) ([][2]int, error) {
	cg := cGraph(g)
	var buf [32]C.size_t
	var count C.size_t
	var d cDetail
	if err := statusError(C.rm_graphinv_maximum_matching(&cg, &buf[0], 16, &count, &d), &d, "g"); err != nil {
		return nil, err
	}
	pairs := make([][2]int, int(count))
	for i := range pairs {
		pairs[i] = [2]int{int(buf[2*i]), int(buf[2*i+1])}
	}
	return pairs, nil
}
