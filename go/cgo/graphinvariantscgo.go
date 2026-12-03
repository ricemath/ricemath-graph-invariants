//go:build cgo

package graphinvariantscgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_graph_invariants_capi.a -ldl -lpthread -lm
#include "ricemath_graphinv.h"
*/
import "C"

import (
	"fmt"
	"math/big"

	pure "github.com/ricemath/ricemath-graph-invariants-rust/go"
)

func statusError(code C.int32_t, d *C.rm_graphinv_error_detail, inputs ...string) error {
	if code == 0 {
		return nil
	}
	name, reason := C.GoString(&d.field[0]), C.GoString(&d.reason[0])
	position := int(code>>8) - 1
	if name == "" && position >= 0 && position < len(inputs) {
		name = inputs[position]
	}
	switch code & 255 {
	case C.RM_GRAPHINV_INVALID_INPUT:
		return &pure.InvalidInputError{Name: name, Reason: reason}
	case C.RM_GRAPHINV_NO_VALUE:
		return &pure.NoValueError{Reason: reason}
	default:
		return fmt.Errorf("%s (status %d): %s: %s", C.GoString(C.rm_graphinv_error_kind_name(code)), int32(code), name, reason)
	}
}

func call[R, T any](f func(*R, *C.rm_graphinv_error_detail) C.int32_t, convert func(R) (T, error), inputs ...string) (T, error) {
	var out R
	var d C.rm_graphinv_error_detail
	if err := statusError(f(&out, &d), &d, inputs...); err != nil {
		var zero T
		return zero, err
	}
	return convert(out)
}
func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}
func cGraph(g *pure.Graph) C.rm_graphinv_graph {
	var out C.rm_graphinv_graph
	out.n = C.uint32_t(g.Order())
	for i := range out.adjacency {
		out.adjacency[i] = C.uint32_t(g.Neighbors(i))
	}
	return out
}

func goGraph(g C.rm_graphinv_graph) (pure.Graph, error) {
	var edges [][2]int
	for u := 0; u < int(g.n); u++ {
		for v := u + 1; v < int(g.n); v++ {
			if uint32(g.adjacency[u])&(uint32(1)<<v) != 0 {
				edges = append(edges, [2]int{u, v})
			}
		}
	}
	return pure.GraphFromEdges(int(g.n), edges)
}

func unsigned(v C.rm_graphinv_u128) (*big.Int, error) {
	hi := new(big.Int).SetUint64(uint64(v.hi))
	hi.Lsh(hi, 64)
	return hi.Add(hi, new(big.Int).SetUint64(uint64(v.lo))), nil
}

func polynomial(p C.rm_graphinv_poly) (pure.IntPoly, error) {
	coeffs := make([]*big.Int, int(p.degree)+1)
	for i := range coeffs {
		v := p.coefficients[i]
		hi := big.NewInt(int64(v.hi))
		hi.Lsh(hi, 64)
		coeffs[i] = hi.Add(hi, new(big.Int).SetUint64(uint64(v.lo)))
	}
	return pure.IntPolyFromCoefficients(coeffs)
}

func tutte(p C.rm_graphinv_tutte) (pure.TuttePoly, error) {
	dx, dy := int(p.x_degree), int(p.y_degree)
	coeffs := make([]uint64, 0, (dx+1)*(dy+1))
	for i := 0; i <= dx; i++ {
		for j := 0; j <= dy; j++ {
			coeffs = append(coeffs, uint64(p.coefficients[i*25+j]))
		}
	}
	return pure.TuttePolyFromCoefficients(dx, dy, coeffs)
}
func integer(v C.size_t) (int, error)      { return int(v), nil }
func count64(v C.uint64_t) (uint64, error) { return uint64(v), nil }

// GraphEmpty constructs the same graph as graphinvariants.GraphEmpty through Rust.
func GraphEmpty(n int) (pure.Graph, error) {
	return call(func(out *C.rm_graphinv_graph, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_graph_empty(C.size_t(n), out, d)
	}, goGraph, "n")
}

// GraphPath constructs the same graph as graphinvariants.GraphPath through Rust.
func GraphPath(n int) (pure.Graph, error) {
	return call(func(out *C.rm_graphinv_graph, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_graph_path(C.size_t(n), out, d)
	}, goGraph, "n")
}

// GraphCycle constructs the same graph as graphinvariants.GraphCycle through Rust.
func GraphCycle(n int) (pure.Graph, error) {
	return call(func(out *C.rm_graphinv_graph, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_graph_cycle(C.size_t(n), out, d)
	}, goGraph, "n")
}

// GraphComplete constructs the same graph as graphinvariants.GraphComplete through Rust.
func GraphComplete(n int) (pure.Graph, error) {
	return call(func(out *C.rm_graphinv_graph, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_graph_complete(C.size_t(n), out, d)
	}, goGraph, "n")
}

// GraphStar constructs the same graph as graphinvariants.GraphStar through Rust.
func GraphStar(n int) (pure.Graph, error) {
	return call(func(out *C.rm_graphinv_graph, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_graph_star(C.size_t(n), out, d)
	}, goGraph, "n")
}

// GraphWheel constructs the same graph as graphinvariants.GraphWheel through Rust.
func GraphWheel(n int) (pure.Graph, error) {
	return call(func(out *C.rm_graphinv_graph, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_graph_wheel(C.size_t(n), out, d)
	}, goGraph, "n")
}

// GraphHypercube constructs the same graph as graphinvariants.GraphHypercube through Rust.
func GraphHypercube(d int) (pure.Graph, error) {
	return call(func(out *C.rm_graphinv_graph, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_graph_hypercube(C.size_t(d), out, d)
	}, goGraph, "d")
}

// GraphCompleteBipartite constructs the same graph as graphinvariants.GraphCompleteBipartite through Rust.
func GraphCompleteBipartite(a, b int) (pure.Graph, error) {
	if a < 0 || b < 0 {
		return pure.Graph{}, &pure.InvalidInputError{Name: "a", Reason: "counts must be nonnegative"}
	}
	return call(func(out *C.rm_graphinv_graph, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_graph_complete_bipartite(C.size_t(a), C.size_t(b), out, d)
	}, goGraph, "a", "b")
}

// GraphGrid constructs the same graph as graphinvariants.GraphGrid through Rust.
func GraphGrid(r, c int) (pure.Graph, error) {
	if r < 0 || c < 0 {
		return pure.Graph{}, &pure.InvalidInputError{Name: "r", Reason: "counts must be nonnegative"}
	}
	return call(func(out *C.rm_graphinv_graph, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_graph_grid(C.size_t(r), C.size_t(c), out, d)
	}, goGraph, "r", "c")
}

// GraphPetersen constructs the same graph as graphinvariants.GraphPetersen through Rust.
func GraphPetersen() pure.Graph {
	return must(call(func(out *C.rm_graphinv_graph, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_graph_petersen(out, d)
	}, goGraph))
}

// GraphFromEdges validates vertices and edges through the C library.
func GraphFromEdges(n int, edges [][2]int) (pure.Graph, error) {
	data := make([]C.size_t, max(1, 2*len(edges)))
	for i, e := range edges {
		data[2*i] = C.size_t(e[0])
		data[2*i+1] = C.size_t(e[1])
	}
	return call(func(out *C.rm_graphinv_graph, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_graph_from_edges(C.size_t(n), &data[0], C.size_t(len(edges)), out, d)
	}, goGraph, "n", "edges", "edge_count")
}

// AdjacencySpectrum writes the Rust spectrum into out, returning the number written.
func AdjacencySpectrum(g *pure.Graph, out []float64) (int, error) {
	cg := cGraph(g)
	var data [pure.MaxVertices]C.double
	var count C.size_t
	var d C.rm_graphinv_error_detail
	err := statusError(C.rm_graphinv_adjacency_spectrum(&cg, &data[0], C.size_t(len(out)), &count, &d), &d, "g", "out")
	if err != nil {
		return 0, err
	}
	for i := 0; i < int(count); i++ {
		out[i] = float64(data[i])
	}
	return int(count), nil
}

// AdjacencySpectrumF32 writes the Rust spectrum into out, returning the number written.
func AdjacencySpectrumF32(g *pure.Graph, out []float32) (int, error) {
	cg := cGraph(g)
	var data [pure.MaxVertices]C.float
	var count C.size_t
	var d C.rm_graphinv_error_detail
	err := statusError(C.rm_graphinv_adjacency_spectrum_f32(&cg, &data[0], C.size_t(len(out)), &count, &d), &d, "g", "out")
	if err != nil {
		return 0, err
	}
	for i := 0; i < int(count); i++ {
		out[i] = float32(data[i])
	}
	return int(count), nil
}

// LaplacianSpectrum writes the Rust spectrum into out, returning the number written.
func LaplacianSpectrum(g *pure.Graph, out []float64) (int, error) {
	cg := cGraph(g)
	var data [pure.MaxVertices]C.double
	var count C.size_t
	var d C.rm_graphinv_error_detail
	err := statusError(C.rm_graphinv_laplacian_spectrum(&cg, &data[0], C.size_t(len(out)), &count, &d), &d, "g", "out")
	if err != nil {
		return 0, err
	}
	for i := 0; i < int(count); i++ {
		out[i] = float64(data[i])
	}
	return int(count), nil
}

// LaplacianSpectrumF32 writes the Rust spectrum into out, returning the number written.
func LaplacianSpectrumF32(g *pure.Graph, out []float32) (int, error) {
	cg := cGraph(g)
	var data [pure.MaxVertices]C.float
	var count C.size_t
	var d C.rm_graphinv_error_detail
	err := statusError(C.rm_graphinv_laplacian_spectrum_f32(&cg, &data[0], C.size_t(len(out)), &count, &d), &d, "g", "out")
	if err != nil {
		return 0, err
	}
	for i := 0; i < int(count); i++ {
		out[i] = float32(data[i])
	}
	return int(count), nil
}

// SignlessLaplacianSpectrum writes the Rust spectrum into out, returning the number written.
func SignlessLaplacianSpectrum(g *pure.Graph, out []float64) (int, error) {
	cg := cGraph(g)
	var data [pure.MaxVertices]C.double
	var count C.size_t
	var d C.rm_graphinv_error_detail
	err := statusError(C.rm_graphinv_signless_laplacian_spectrum(&cg, &data[0], C.size_t(len(out)), &count, &d), &d, "g", "out")
	if err != nil {
		return 0, err
	}
	for i := 0; i < int(count); i++ {
		out[i] = float64(data[i])
	}
	return int(count), nil
}

// SignlessLaplacianSpectrumF32 writes the Rust spectrum into out, returning the number written.
func SignlessLaplacianSpectrumF32(g *pure.Graph, out []float32) (int, error) {
	cg := cGraph(g)
	var data [pure.MaxVertices]C.float
	var count C.size_t
	var d C.rm_graphinv_error_detail
	err := statusError(C.rm_graphinv_signless_laplacian_spectrum_f32(&cg, &data[0], C.size_t(len(out)), &count, &d), &d, "g", "out")
	if err != nil {
		return 0, err
	}
	for i := 0; i < int(count); i++ {
		out[i] = float32(data[i])
	}
	return int(count), nil
}

// NormalizedLaplacianSpectrum writes the Rust spectrum into out, returning the number written.
func NormalizedLaplacianSpectrum(g *pure.Graph, out []float64) (int, error) {
	cg := cGraph(g)
	var data [pure.MaxVertices]C.double
	var count C.size_t
	var d C.rm_graphinv_error_detail
	err := statusError(C.rm_graphinv_normalized_laplacian_spectrum(&cg, &data[0], C.size_t(len(out)), &count, &d), &d, "g", "out")
	if err != nil {
		return 0, err
	}
	for i := 0; i < int(count); i++ {
		out[i] = float64(data[i])
	}
	return int(count), nil
}

// NormalizedLaplacianSpectrumF32 writes the Rust spectrum into out, returning the number written.
func NormalizedLaplacianSpectrumF32(g *pure.Graph, out []float32) (int, error) {
	cg := cGraph(g)
	var data [pure.MaxVertices]C.float
	var count C.size_t
	var d C.rm_graphinv_error_detail
	err := statusError(C.rm_graphinv_normalized_laplacian_spectrum_f32(&cg, &data[0], C.size_t(len(out)), &count, &d), &d, "g", "out")
	if err != nil {
		return 0, err
	}
	for i := 0; i < int(count); i++ {
		out[i] = float32(data[i])
	}
	return int(count), nil
}

// CharacteristicPolynomial returns the Rust result for graphinvariants.CharacteristicPolynomial.
func CharacteristicPolynomial(g *pure.Graph) (pure.IntPoly, error) {
	cg := cGraph(g)
	return call(func(out *C.rm_graphinv_poly, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_characteristic_polynomial(&cg, out, d)
	}, polynomial, "g")
}

// LaplacianCharacteristicPolynomial returns the Rust result for graphinvariants.LaplacianCharacteristicPolynomial.
func LaplacianCharacteristicPolynomial(g *pure.Graph) (pure.IntPoly, error) {
	cg := cGraph(g)
	return call(func(out *C.rm_graphinv_poly, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_laplacian_characteristic_polynomial(&cg, out, d)
	}, polynomial, "g")
}

// ChromaticPolynomial returns the Rust result for graphinvariants.ChromaticPolynomial.
func ChromaticPolynomial(g *pure.Graph) pure.IntPoly {
	cg := cGraph(g)
	return must(call(func(out *C.rm_graphinv_poly, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_chromatic_polynomial(&cg, out, d)
	}, polynomial, "g"))
}

// MatchingPolynomial returns the Rust result for graphinvariants.MatchingPolynomial.
func MatchingPolynomial(g *pure.Graph) pure.IntPoly {
	cg := cGraph(g)
	return must(call(func(out *C.rm_graphinv_poly, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_matching_polynomial(&cg, out, d)
	}, polynomial, "g"))
}

// IndependencePolynomial returns the Rust result for graphinvariants.IndependencePolynomial.
func IndependencePolynomial(g *pure.Graph) pure.IntPoly {
	cg := cGraph(g)
	return must(call(func(out *C.rm_graphinv_poly, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_independence_polynomial(&cg, out, d)
	}, polynomial, "g"))
}

// CliquePolynomial returns the Rust result for graphinvariants.CliquePolynomial.
func CliquePolynomial(g *pure.Graph) pure.IntPoly {
	cg := cGraph(g)
	return must(call(func(out *C.rm_graphinv_poly, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_clique_polynomial(&cg, out, d)
	}, polynomial, "g"))
}

// TuttePolynomial returns the Rust result for graphinvariants.TuttePolynomial.
func TuttePolynomial(g *pure.Graph) (pure.TuttePoly, error) {
	cg := cGraph(g)
	return call(func(out *C.rm_graphinv_tutte, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_tutte_polynomial(&cg, out, d)
	}, tutte, "g")
}

// ChromaticNumber returns the Rust result for graphinvariants.ChromaticNumber.
func ChromaticNumber(g *pure.Graph) int {
	cg := cGraph(g)
	return must(call(func(out *C.size_t, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_chromatic_number(&cg, out, d)
	}, integer, "g"))
}

// IndependenceNumber returns the Rust result for graphinvariants.IndependenceNumber.
func IndependenceNumber(g *pure.Graph) int {
	cg := cGraph(g)
	return must(call(func(out *C.size_t, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_independence_number(&cg, out, d)
	}, integer, "g"))
}

// CliqueNumber returns the Rust result for graphinvariants.CliqueNumber.
func CliqueNumber(g *pure.Graph) int {
	cg := cGraph(g)
	return must(call(func(out *C.size_t, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_clique_number(&cg, out, d)
	}, integer, "g"))
}

// ComponentCount returns the Rust result for graphinvariants.ComponentCount.
func ComponentCount(g *pure.Graph) int {
	cg := cGraph(g)
	return must(call(func(out *C.size_t, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_component_count(&cg, out, d)
	}, integer, "g"))
}

// Diameter returns the Rust result for graphinvariants.Diameter.
func Diameter(g *pure.Graph) (int, error) {
	cg := cGraph(g)
	return call(func(out *C.size_t, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_diameter(&cg, out, d)
	}, integer, "g")
}

// Radius returns the Rust result for graphinvariants.Radius.
func Radius(g *pure.Graph) (int, error) {
	cg := cGraph(g)
	return call(func(out *C.size_t, d *C.rm_graphinv_error_detail) C.int32_t { return C.rm_graphinv_radius(&cg, out, d) }, integer, "g")
}

// Girth returns the Rust result for graphinvariants.Girth.
func Girth(g *pure.Graph) (int, error) {
	cg := cGraph(g)
	return call(func(out *C.size_t, d *C.rm_graphinv_error_detail) C.int32_t { return C.rm_graphinv_girth(&cg, out, d) }, integer, "g")
}

// TriangleCount returns the Rust result for graphinvariants.TriangleCount.
func TriangleCount(g *pure.Graph) uint64 {
	cg := cGraph(g)
	return must(call(func(out *C.uint64_t, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_triangle_count(&cg, out, d)
	}, count64, "g"))
}

// WienerIndex returns the Rust result for graphinvariants.WienerIndex.
func WienerIndex(g *pure.Graph) (uint64, error) {
	cg := cGraph(g)
	return call(func(out *C.uint64_t, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_wiener_index(&cg, out, d)
	}, count64, "g")
}

// PerfectMatchingCount returns the Rust result for graphinvariants.PerfectMatchingCount.
func PerfectMatchingCount(g *pure.Graph) *big.Int {
	cg := cGraph(g)
	return must(call(func(out *C.rm_graphinv_u128, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_perfect_matching_count(&cg, out, d)
	}, unsigned, "g"))
}

// SpanningTreeCount returns the Rust result for graphinvariants.SpanningTreeCount.
func SpanningTreeCount(g *pure.Graph) (*big.Int, error) {
	cg := cGraph(g)
	return call(func(out *C.rm_graphinv_u128, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_spanning_tree_count(&cg, out, d)
	}, unsigned, "g")
}

// LabeledGraphCount returns the Rust result for graphinvariants.LabeledGraphCount.
func LabeledGraphCount(n int) (*big.Int, error) {
	return call(func(out *C.rm_graphinv_u128, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_labeled_graph_count(C.size_t(n), out, d)
	}, unsigned, "n")
}

// ConnectedLabeledGraphCount returns the Rust result for graphinvariants.ConnectedLabeledGraphCount.
func ConnectedLabeledGraphCount(n int) (*big.Int, error) {
	return call(func(out *C.rm_graphinv_u128, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_connected_labeled_graph_count(C.size_t(n), out, d)
	}, unsigned, "n")
}

// LabeledTreeCount returns the Rust result for graphinvariants.LabeledTreeCount.
func LabeledTreeCount(n int) (*big.Int, error) {
	return call(func(out *C.rm_graphinv_u128, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_labeled_tree_count(C.size_t(n), out, d)
	}, unsigned, "n")
}

// UnlabeledGraphCount returns the Rust result for graphinvariants.UnlabeledGraphCount.
func UnlabeledGraphCount(n int) (*big.Int, error) {
	return call(func(out *C.rm_graphinv_u128, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_unlabeled_graph_count(C.size_t(n), out, d)
	}, unsigned, "n")
}

// UnlabeledTreeCount returns the Rust result for graphinvariants.UnlabeledTreeCount.
func UnlabeledTreeCount(n int) (*big.Int, error) {
	return call(func(out *C.rm_graphinv_u128, d *C.rm_graphinv_error_detail) C.int32_t {
		return C.rm_graphinv_unlabeled_tree_count(C.size_t(n), out, d)
	}, unsigned, "n")
}
