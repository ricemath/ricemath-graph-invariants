// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.graphinvariants.kotlin

import com.ricemath.graphinvariants.GraphInvariants

/**
 * Calls rm_graphinv_error_kind.
 * @param code encoded C error
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun errorKind(code: Int): ErrorKind =
    GraphInvariants.errorKind(code)

/**
 * Calls rm_graphinv_error_kind_name.
 * @param code encoded C error
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun errorKindName(code: Int): String =
    GraphInvariants.errorKindName(code)

/**
 * Calls rm_graphinv_version.
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun version(): String =
    GraphInvariants.version()

/**
 * Calls rm_graphinv_graph_empty.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun graphEmpty(n: Long): Graph =
    GraphInvariants.graphEmpty(n)

/**
 * Calls rm_graphinv_graph_path.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun graphPath(n: Long): Graph =
    GraphInvariants.graphPath(n)

/**
 * Calls rm_graphinv_graph_cycle.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun graphCycle(n: Long): Graph =
    GraphInvariants.graphCycle(n)

/**
 * Calls rm_graphinv_graph_complete.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun graphComplete(n: Long): Graph =
    GraphInvariants.graphComplete(n)

/**
 * Calls rm_graphinv_graph_star.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun graphStar(n: Long): Graph =
    GraphInvariants.graphStar(n)

/**
 * Calls rm_graphinv_graph_wheel.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun graphWheel(n: Long): Graph =
    GraphInvariants.graphWheel(n)

/**
 * Calls rm_graphinv_graph_hypercube.
 * @param d nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun graphHypercube(d: Long): Graph =
    GraphInvariants.graphHypercube(d)

/**
 * Calls rm_graphinv_graph_complete_bipartite.
 * @param a nonnegative vertex, dimension, size, colour count or walk length
 * @param b nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun graphCompleteBipartite(a: Long, b: Long): Graph =
    GraphInvariants.graphCompleteBipartite(a, b)

/**
 * Calls rm_graphinv_graph_grid.
 * @param r nonnegative vertex, dimension, size, colour count or walk length
 * @param c nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun graphGrid(r: Long, c: Long): Graph =
    GraphInvariants.graphGrid(r, c)

/**
 * Calls rm_graphinv_graph_petersen.
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun graphPetersen(): Graph =
    GraphInvariants.graphPetersen()

/**
 * Calls rm_graphinv_graph_from_edges.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @param edges consecutive vertex endpoint pairs
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun graphFromEdges(n: Long, edges: LongArray): Graph =
    GraphInvariants.graphFromEdges(n, edges)

/**
 * Calls rm_graphinv_adjacency_spectrum.
 * @param g graph to measure
 * @param out output array, at least the vertex count (default: a new array of the right size)
 * @return number of eigenvalues written
 * @throws InvariantsException when the C library rejects the input
 */
fun adjacencySpectrum(g: Graph, out: DoubleArray = DoubleArray(g.n())): Int =
    GraphInvariants.adjacencySpectrum(g, out)

/**
 * Calls rm_graphinv_adjacency_spectrum_f32.
 * @param g graph to measure
 * @param out output array, at least the vertex count (default: a new array of the right size)
 * @return number of eigenvalues written
 * @throws InvariantsException when the C library rejects the input
 */
fun adjacencySpectrumF32(g: Graph, out: FloatArray = FloatArray(g.n())): Int =
    GraphInvariants.adjacencySpectrumF32(g, out)

/**
 * Writes the spectrum using 32-bit floating point arithmetic.
 * @param g graph to measure
 * @param out output array, at least the vertex count
 * @return number of eigenvalues written
 * @throws InvariantsException when the C library rejects the input
 */
fun adjacencySpectrum(g: Graph, out: FloatArray): Int =
    GraphInvariants.adjacencySpectrum(g, out)

/**
 * Calls rm_graphinv_laplacian_spectrum.
 * @param g graph to measure
 * @param out output array, at least the vertex count (default: a new array of the right size)
 * @return number of eigenvalues written
 * @throws InvariantsException when the C library rejects the input
 */
fun laplacianSpectrum(g: Graph, out: DoubleArray = DoubleArray(g.n())): Int =
    GraphInvariants.laplacianSpectrum(g, out)

/**
 * Calls rm_graphinv_laplacian_spectrum_f32.
 * @param g graph to measure
 * @param out output array, at least the vertex count (default: a new array of the right size)
 * @return number of eigenvalues written
 * @throws InvariantsException when the C library rejects the input
 */
fun laplacianSpectrumF32(g: Graph, out: FloatArray = FloatArray(g.n())): Int =
    GraphInvariants.laplacianSpectrumF32(g, out)

/**
 * Writes the spectrum using 32-bit floating point arithmetic.
 * @param g graph to measure
 * @param out output array, at least the vertex count
 * @return number of eigenvalues written
 * @throws InvariantsException when the C library rejects the input
 */
fun laplacianSpectrum(g: Graph, out: FloatArray): Int =
    GraphInvariants.laplacianSpectrum(g, out)

/**
 * Calls rm_graphinv_signless_laplacian_spectrum.
 * @param g graph to measure
 * @param out output array, at least the vertex count (default: a new array of the right size)
 * @return number of eigenvalues written
 * @throws InvariantsException when the C library rejects the input
 */
fun signlessLaplacianSpectrum(g: Graph, out: DoubleArray = DoubleArray(g.n())): Int =
    GraphInvariants.signlessLaplacianSpectrum(g, out)

/**
 * Calls rm_graphinv_signless_laplacian_spectrum_f32.
 * @param g graph to measure
 * @param out output array, at least the vertex count (default: a new array of the right size)
 * @return number of eigenvalues written
 * @throws InvariantsException when the C library rejects the input
 */
fun signlessLaplacianSpectrumF32(g: Graph, out: FloatArray = FloatArray(g.n())): Int =
    GraphInvariants.signlessLaplacianSpectrumF32(g, out)

/**
 * Writes the spectrum using 32-bit floating point arithmetic.
 * @param g graph to measure
 * @param out output array, at least the vertex count
 * @return number of eigenvalues written
 * @throws InvariantsException when the C library rejects the input
 */
fun signlessLaplacianSpectrum(g: Graph, out: FloatArray): Int =
    GraphInvariants.signlessLaplacianSpectrum(g, out)

/**
 * Calls rm_graphinv_normalized_laplacian_spectrum.
 * @param g graph to measure
 * @param out output array, at least the vertex count (default: a new array of the right size)
 * @return number of eigenvalues written
 * @throws InvariantsException when the C library rejects the input
 */
fun normalizedLaplacianSpectrum(g: Graph, out: DoubleArray = DoubleArray(g.n())): Int =
    GraphInvariants.normalizedLaplacianSpectrum(g, out)

/**
 * Calls rm_graphinv_normalized_laplacian_spectrum_f32.
 * @param g graph to measure
 * @param out output array, at least the vertex count (default: a new array of the right size)
 * @return number of eigenvalues written
 * @throws InvariantsException when the C library rejects the input
 */
fun normalizedLaplacianSpectrumF32(g: Graph, out: FloatArray = FloatArray(g.n())): Int =
    GraphInvariants.normalizedLaplacianSpectrumF32(g, out)

/**
 * Writes the spectrum using 32-bit floating point arithmetic.
 * @param g graph to measure
 * @param out output array, at least the vertex count
 * @return number of eigenvalues written
 * @throws InvariantsException when the C library rejects the input
 */
fun normalizedLaplacianSpectrum(g: Graph, out: FloatArray): Int =
    GraphInvariants.normalizedLaplacianSpectrum(g, out)

/**
 * Calls rm_graphinv_characteristic_polynomial.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun characteristicPolynomial(g: Graph): Polynomial =
    GraphInvariants.characteristicPolynomial(g)

/**
 * Calls rm_graphinv_laplacian_characteristic_polynomial.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun laplacianCharacteristicPolynomial(g: Graph): Polynomial =
    GraphInvariants.laplacianCharacteristicPolynomial(g)

/**
 * Calls rm_graphinv_chromatic_polynomial.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun chromaticPolynomial(g: Graph): Polynomial =
    GraphInvariants.chromaticPolynomial(g)

/**
 * Calls rm_graphinv_matching_polynomial.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun matchingPolynomial(g: Graph): Polynomial =
    GraphInvariants.matchingPolynomial(g)

/**
 * Calls rm_graphinv_independence_polynomial.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun independencePolynomial(g: Graph): Polynomial =
    GraphInvariants.independencePolynomial(g)

/**
 * Calls rm_graphinv_clique_polynomial.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun cliquePolynomial(g: Graph): Polynomial =
    GraphInvariants.cliquePolynomial(g)

/**
 * Calls rm_graphinv_tutte_polynomial.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun tuttePolynomial(g: Graph): Tutte =
    GraphInvariants.tuttePolynomial(g)

/**
 * Calls rm_graphinv_chromatic_number.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun chromaticNumber(g: Graph): Long =
    GraphInvariants.chromaticNumber(g)

/**
 * Calls rm_graphinv_independence_number.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun independenceNumber(g: Graph): Long =
    GraphInvariants.independenceNumber(g)

/**
 * Calls rm_graphinv_clique_number.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun cliqueNumber(g: Graph): Long =
    GraphInvariants.cliqueNumber(g)

/**
 * Calls rm_graphinv_component_count.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun componentCount(g: Graph): Long =
    GraphInvariants.componentCount(g)

/**
 * Calls rm_graphinv_diameter.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun diameter(g: Graph): Long =
    GraphInvariants.diameter(g)

/**
 * Calls rm_graphinv_radius.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun radius(g: Graph): Long =
    GraphInvariants.radius(g)

/**
 * Calls rm_graphinv_girth.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun girth(g: Graph): Long =
    GraphInvariants.girth(g)

/**
 * Calls rm_graphinv_triangle_count.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun triangleCount(g: Graph): Long =
    GraphInvariants.triangleCount(g)

/**
 * Calls rm_graphinv_wiener_index.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun wienerIndex(g: Graph): Long =
    GraphInvariants.wienerIndex(g)

/**
 * Calls rm_graphinv_perfect_matching_count.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun perfectMatchingCount(g: Graph): UInt128 =
    GraphInvariants.perfectMatchingCount(g)

/**
 * Calls rm_graphinv_spanning_tree_count.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun spanningTreeCount(g: Graph): UInt128 =
    GraphInvariants.spanningTreeCount(g)

/**
 * Calls rm_graphinv_labeled_graph_count.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun labeledGraphCount(n: Long): UInt128 =
    GraphInvariants.labeledGraphCount(n)

/**
 * Calls rm_graphinv_connected_labeled_graph_count.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun connectedLabeledGraphCount(n: Long): UInt128 =
    GraphInvariants.connectedLabeledGraphCount(n)

/**
 * Calls rm_graphinv_labeled_tree_count.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun labeledTreeCount(n: Long): UInt128 =
    GraphInvariants.labeledTreeCount(n)

/**
 * Calls rm_graphinv_unlabeled_graph_count.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun unlabeledGraphCount(n: Long): UInt128 =
    GraphInvariants.unlabeledGraphCount(n)

/**
 * Calls rm_graphinv_unlabeled_tree_count.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun unlabeledTreeCount(n: Long): UInt128 =
    GraphInvariants.unlabeledTreeCount(n)

/**
 * Calls rm_graphinv_signless_laplacian_characteristic_polynomial.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun signlessLaplacianCharacteristicPolynomial(g: Graph): Polynomial =
    GraphInvariants.signlessLaplacianCharacteristicPolynomial(g)

/**
 * Calls rm_graphinv_distance_characteristic_polynomial.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun distanceCharacteristicPolynomial(g: Graph): Polynomial =
    GraphInvariants.distanceCharacteristicPolynomial(g)

/**
 * Calls rm_graphinv_seidel_characteristic_polynomial.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun seidelCharacteristicPolynomial(g: Graph): Polynomial =
    GraphInvariants.seidelCharacteristicPolynomial(g)

/**
 * Calls rm_graphinv_line_graph.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun lineGraph(g: Graph): Graph =
    GraphInvariants.lineGraph(g)

/**
 * Calls rm_graphinv_line_graph_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun lineGraphF32(g: Graph): Graph =
    GraphInvariants.lineGraphF32(g)

/**
 * Calls rm_graphinv_chromatic_index.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun chromaticIndex(g: Graph): Long =
    GraphInvariants.chromaticIndex(g)

/**
 * Calls rm_graphinv_chromatic_index_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun chromaticIndexF32(g: Graph): Long =
    GraphInvariants.chromaticIndexF32(g)

/**
 * Calls rm_graphinv_acyclic_orientation_count.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun acyclicOrientationCount(g: Graph): UInt128 =
    GraphInvariants.acyclicOrientationCount(g)

/**
 * Calls rm_graphinv_acyclic_orientation_count_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun acyclicOrientationCountF32(g: Graph): UInt128 =
    GraphInvariants.acyclicOrientationCountF32(g)

/**
 * Calls rm_graphinv_labeled_rooted_tree_count.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun labeledRootedTreeCount(n: Long): UInt128 =
    GraphInvariants.labeledRootedTreeCount(n)

/**
 * Calls rm_graphinv_labeled_rooted_tree_count_f32.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun labeledRootedTreeCountF32(n: Long): UInt128 =
    GraphInvariants.labeledRootedTreeCountF32(n)

/**
 * Calls rm_graphinv_labeled_forest_count.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun labeledForestCount(n: Long): UInt128 =
    GraphInvariants.labeledForestCount(n)

/**
 * Calls rm_graphinv_labeled_forest_count_f32.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun labeledForestCountF32(n: Long): UInt128 =
    GraphInvariants.labeledForestCountF32(n)

/**
 * Calls rm_graphinv_unlabeled_rooted_tree_count.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun unlabeledRootedTreeCount(n: Long): UInt128 =
    GraphInvariants.unlabeledRootedTreeCount(n)

/**
 * Calls rm_graphinv_unlabeled_rooted_tree_count_f32.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun unlabeledRootedTreeCountF32(n: Long): UInt128 =
    GraphInvariants.unlabeledRootedTreeCountF32(n)

/**
 * Calls rm_graphinv_unlabeled_connected_graph_count.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun unlabeledConnectedGraphCount(n: Long): UInt128 =
    GraphInvariants.unlabeledConnectedGraphCount(n)

/**
 * Calls rm_graphinv_unlabeled_connected_graph_count_f32.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun unlabeledConnectedGraphCountF32(n: Long): UInt128 =
    GraphInvariants.unlabeledConnectedGraphCountF32(n)

/**
 * Calls rm_graphinv_unlabeled_forest_count.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun unlabeledForestCount(n: Long): UInt128 =
    GraphInvariants.unlabeledForestCount(n)

/**
 * Calls rm_graphinv_unlabeled_forest_count_f32.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun unlabeledForestCountF32(n: Long): UInt128 =
    GraphInvariants.unlabeledForestCountF32(n)

/**
 * Calls rm_graphinv_labeled_even_graph_count.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun labeledEvenGraphCount(n: Long): UInt128 =
    GraphInvariants.labeledEvenGraphCount(n)

/**
 * Calls rm_graphinv_labeled_even_graph_count_f32.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun labeledEvenGraphCountF32(n: Long): UInt128 =
    GraphInvariants.labeledEvenGraphCountF32(n)

/**
 * Calls rm_graphinv_labeled_bicoloured_graph_count.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun labeledBicolouredGraphCount(n: Long): UInt128 =
    GraphInvariants.labeledBicolouredGraphCount(n)

/**
 * Calls rm_graphinv_labeled_bicoloured_graph_count_f32.
 * @param n nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun labeledBicolouredGraphCountF32(n: Long): UInt128 =
    GraphInvariants.labeledBicolouredGraphCountF32(n)

/**
 * Calls rm_graphinv_domination_polynomial.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun dominationPolynomial(g: Graph): Polynomial =
    GraphInvariants.dominationPolynomial(g)

/**
 * Calls rm_graphinv_domination_polynomial_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun dominationPolynomialF32(g: Graph): Polynomial =
    GraphInvariants.dominationPolynomialF32(g)

/**
 * Calls rm_graphinv_domination_number.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun dominationNumber(g: Graph): Long =
    GraphInvariants.dominationNumber(g)

/**
 * Calls rm_graphinv_domination_number_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun dominationNumberF32(g: Graph): Long =
    GraphInvariants.dominationNumberF32(g)

/**
 * Calls rm_graphinv_independent_domination_number.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun independentDominationNumber(g: Graph): Long =
    GraphInvariants.independentDominationNumber(g)

/**
 * Calls rm_graphinv_independent_domination_number_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun independentDominationNumberF32(g: Graph): Long =
    GraphInvariants.independentDominationNumberF32(g)

/**
 * Calls rm_graphinv_vertex_cover_number.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun vertexCoverNumber(g: Graph): Long =
    GraphInvariants.vertexCoverNumber(g)

/**
 * Calls rm_graphinv_vertex_cover_number_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun vertexCoverNumberF32(g: Graph): Long =
    GraphInvariants.vertexCoverNumberF32(g)

/**
 * Calls rm_graphinv_matching_number.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun matchingNumber(g: Graph): Long =
    GraphInvariants.matchingNumber(g)

/**
 * Calls rm_graphinv_matching_number_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun matchingNumberF32(g: Graph): Long =
    GraphInvariants.matchingNumberF32(g)

/**
 * Calls rm_graphinv_hosoya_index.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun hosoyaIndex(g: Graph): UInt128 =
    GraphInvariants.hosoyaIndex(g)

/**
 * Calls rm_graphinv_hosoya_index_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun hosoyaIndexF32(g: Graph): UInt128 =
    GraphInvariants.hosoyaIndexF32(g)

/**
 * Calls rm_graphinv_edge_cover_number.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun edgeCoverNumber(g: Graph): Long =
    GraphInvariants.edgeCoverNumber(g)

/**
 * Calls rm_graphinv_edge_cover_number_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun edgeCoverNumberF32(g: Graph): Long =
    GraphInvariants.edgeCoverNumberF32(g)

/**
 * Calls rm_graphinv_center.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun center(g: Graph): Long =
    GraphInvariants.center(g)

/**
 * Calls rm_graphinv_center_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun centerF32(g: Graph): Long =
    GraphInvariants.centerF32(g)

/**
 * Calls rm_graphinv_periphery.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun periphery(g: Graph): Long =
    GraphInvariants.periphery(g)

/**
 * Calls rm_graphinv_periphery_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun peripheryF32(g: Graph): Long =
    GraphInvariants.peripheryF32(g)

/**
 * Calls rm_graphinv_is_bipartite.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun isBipartite(g: Graph): Boolean =
    GraphInvariants.isBipartite(g)

/**
 * Calls rm_graphinv_is_bipartite_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun isBipartiteF32(g: Graph): Boolean =
    GraphInvariants.isBipartiteF32(g)

/**
 * Calls rm_graphinv_odd_girth.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun oddGirth(g: Graph): Long =
    GraphInvariants.oddGirth(g)

/**
 * Calls rm_graphinv_odd_girth_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun oddGirthF32(g: Graph): Long =
    GraphInvariants.oddGirthF32(g)

/**
 * Calls rm_graphinv_hyper_wiener_index.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun hyperWienerIndex(g: Graph): Long =
    GraphInvariants.hyperWienerIndex(g)

/**
 * Calls rm_graphinv_hyper_wiener_index_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun hyperWienerIndexF32(g: Graph): Long =
    GraphInvariants.hyperWienerIndexF32(g)

/**
 * Calls rm_graphinv_degree_distance.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun degreeDistance(g: Graph): Long =
    GraphInvariants.degreeDistance(g)

/**
 * Calls rm_graphinv_degree_distance_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun degreeDistanceF32(g: Graph): Long =
    GraphInvariants.degreeDistanceF32(g)

/**
 * Calls rm_graphinv_gutman_index.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun gutmanIndex(g: Graph): Long =
    GraphInvariants.gutmanIndex(g)

/**
 * Calls rm_graphinv_gutman_index_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun gutmanIndexF32(g: Graph): Long =
    GraphInvariants.gutmanIndexF32(g)

/**
 * Calls rm_graphinv_flow_polynomial.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun flowPolynomial(g: Graph): Polynomial =
    GraphInvariants.flowPolynomial(g)

/**
 * Calls rm_graphinv_flow_polynomial_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun flowPolynomialF32(g: Graph): Polynomial =
    GraphInvariants.flowPolynomialF32(g)

/**
 * Calls rm_graphinv_reliability_polynomial.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun reliabilityPolynomial(g: Graph): Polynomial =
    GraphInvariants.reliabilityPolynomial(g)

/**
 * Calls rm_graphinv_reliability_polynomial_f32.
 * @param g graph to measure
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun reliabilityPolynomialF32(g: Graph): Polynomial =
    GraphInvariants.reliabilityPolynomialF32(g)

/**
 * Calls rm_graphinv_eccentricity.
 * @param g graph to measure
 * @param v nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun eccentricity(g: Graph, v: Long): Long =
    GraphInvariants.eccentricity(g, v)

/**
 * Calls rm_graphinv_maximum_matching.
 * @param g graph to measure
 * @param out endpoint pairs; capacity in pairs is half its length (default: a new array of the right size)
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun maximumMatching(g: Graph, out: LongArray = LongArray(2 * g.n())): LongArray =
    GraphInvariants.maximumMatching(g, out)

/**
 * Calls rm_graphinv_eccentricity_f32.
 * @param g graph to measure
 * @param v nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun eccentricityF32(g: Graph, v: Long): Long =
    GraphInvariants.eccentricityF32(g, v)

/**
 * Calls rm_graphinv_maximum_matching_f32.
 * @param g graph to measure
 * @param out endpoint pairs; capacity in pairs is half its length (default: a new array of the right size)
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun maximumMatchingF32(g: Graph, out: LongArray = LongArray(2 * g.n())): LongArray =
    GraphInvariants.maximumMatchingF32(g, out)

/**
 * Calls rm_graphinv_proper_colouring_count.
 * @param g graph to measure
 * @param k nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun properColouringCount(g: Graph, k: Long): UInt128 =
    GraphInvariants.properColouringCount(g, k)

/**
 * Calls rm_graphinv_proper_colouring_count_f32.
 * @param g graph to measure
 * @param k nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun properColouringCountF32(g: Graph, k: Long): UInt128 =
    GraphInvariants.properColouringCountF32(g, k)

/**
 * Calls rm_graphinv_walk_count.
 * @param g graph to measure
 * @param k nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun walkCount(g: Graph, k: Long): UInt128 =
    GraphInvariants.walkCount(g, k)

/**
 * Calls rm_graphinv_closed_walk_count.
 * @param g graph to measure
 * @param k nonnegative vertex, dimension, size, colour count or walk length
 * @return detached Java result
 * @throws InvariantsException when the C library rejects the input
 */
fun closedWalkCount(g: Graph, k: Long): UInt128 =
    GraphInvariants.closedWalkCount(g, k)
