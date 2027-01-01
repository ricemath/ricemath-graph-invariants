//go:build cgo && ricemath_capi

package graphinvariantscgo_test

import (
	"testing"

	binding "ricemath.com/graph-invariants/cgo"
	"ricemath.com/graph-invariants/internal/fresh"
)

// Given fresh oracle rows, each callable must reproduce the value or named error.
func TestFreshReplayCgo(t *testing.T) {
	calls := map[string]any{
		"characteristic_polynomial":                    binding.CharacteristicPolynomial,
		"laplacian_characteristic_polynomial":          binding.LaplacianCharacteristicPolynomial,
		"signless_laplacian_characteristic_polynomial": binding.SignlessLaplacianCharacteristicPolynomial,
		"distance_characteristic_polynomial":           binding.DistanceCharacteristicPolynomial,
		"seidel_characteristic_polynomial":             binding.SeidelCharacteristicPolynomial,
		"walk_count":                                   binding.WalkCount,
		"closed_walk_count":                            binding.ClosedWalkCount,
		"chromatic_polynomial":                         binding.ChromaticPolynomial,
		"chromatic_number":                             binding.ChromaticNumber,
		"line_graph":                                   binding.LineGraph,
		"chromatic_index":                              binding.ChromaticIndex,
		"acyclic_orientation_count":                    binding.AcyclicOrientationCount,
		"proper_colouring_count":                       binding.ProperColouringCount,
		"labeled_graph_count":                          binding.LabeledGraphCount,
		"connected_labeled_graph_count":                binding.ConnectedLabeledGraphCount,
		"labeled_tree_count":                           binding.LabeledTreeCount,
		"unlabeled_graph_count":                        binding.UnlabeledGraphCount,
		"unlabeled_tree_count":                         binding.UnlabeledTreeCount,
		"labeled_rooted_tree_count":                    binding.LabeledRootedTreeCount,
		"labeled_forest_count":                         binding.LabeledForestCount,
		"unlabeled_rooted_tree_count":                  binding.UnlabeledRootedTreeCount,
		"unlabeled_connected_graph_count":              binding.UnlabeledConnectedGraphCount,
		"unlabeled_forest_count":                       binding.UnlabeledForestCount,
		"labeled_even_graph_count":                     binding.LabeledEvenGraphCount,
		"labeled_bicoloured_graph_count":               binding.LabeledBicolouredGraphCount,
		"independence_polynomial":                      binding.IndependencePolynomial,
		"clique_polynomial":                            binding.CliquePolynomial,
		"independence_number":                          binding.IndependenceNumber,
		"clique_number":                                binding.CliqueNumber,
		"domination_polynomial":                        binding.DominationPolynomial,
		"domination_number":                            binding.DominationNumber,
		"independent_domination_number":                binding.IndependentDominationNumber,
		"vertex_cover_number":                          binding.VertexCoverNumber,
		"matching_polynomial":                          binding.MatchingPolynomial,
		"perfect_matching_count":                       binding.PerfectMatchingCount,
		"matching_number":                              binding.MatchingNumber,
		"maximum_matching":                             binding.MaximumMatching,
		"hosoya_index":                                 binding.HosoyaIndex,
		"edge_cover_number":                            binding.EdgeCoverNumber,
		"component_count":                              binding.ComponentCount,
		"diameter":                                     binding.Diameter,
		"radius":                                       binding.Radius,
		"wiener_index":                                 binding.WienerIndex,
		"girth":                                        binding.Girth,
		"triangle_count":                               binding.TriangleCount,
		"eccentricity":                                 binding.Eccentricity,
		"center":                                       binding.Center,
		"periphery":                                    binding.Periphery,
		"is_bipartite":                                 binding.IsBipartite,
		"odd_girth":                                    binding.OddGirth,
		"hyper_wiener_index":                           binding.HyperWienerIndex,
		"degree_distance":                              binding.DegreeDistance,
		"gutman_index":                                 binding.GutmanIndex,
		"spanning_tree_count":                          binding.SpanningTreeCount,
		"tutte_polynomial":                             binding.TuttePolynomial,
		"flow_polynomial":                              binding.FlowPolynomial,
		"reliability_polynomial":                       binding.ReliabilityPolynomial,
		"adjacency_spectrum":                           binding.AdjacencySpectrum[float64],
		"adjacency_spectrum_f32":                       binding.AdjacencySpectrum[float32],
		"laplacian_spectrum":                           binding.LaplacianSpectrum[float64],
		"laplacian_spectrum_f32":                       binding.LaplacianSpectrum[float32],
		"signless_laplacian_spectrum":                  binding.SignlessLaplacianSpectrum[float64],
		"signless_laplacian_spectrum_f32":              binding.SignlessLaplacianSpectrum[float32],
		"normalized_laplacian_spectrum":                binding.NormalizedLaplacianSpectrum[float64],
		"normalized_laplacian_spectrum_f32":            binding.NormalizedLaplacianSpectrum[float32],
	}
	fresh.Run(t, "../../tests/sverif/generated/fresh_points.tsv", calls)
}
