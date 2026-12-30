// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_graphinv.h.

import CRiceMathGraphInvariants

/// Builds an empty graph.
public func graphEmpty(_ n: Int) throws -> Graph {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_graph()
    let code = rm_graphinv_graph_empty(n, &out, &detail)
    try check(code, detail)
    return Graph(out)
}

/// Builds a path.
public func graphPath(_ n: Int) throws -> Graph {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_graph()
    let code = rm_graphinv_graph_path(n, &out, &detail)
    try check(code, detail)
    return Graph(out)
}

/// Builds a cycle.
public func graphCycle(_ n: Int) throws -> Graph {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_graph()
    let code = rm_graphinv_graph_cycle(n, &out, &detail)
    try check(code, detail)
    return Graph(out)
}

/// Builds a complete graph.
public func graphComplete(_ n: Int) throws -> Graph {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_graph()
    let code = rm_graphinv_graph_complete(n, &out, &detail)
    try check(code, detail)
    return Graph(out)
}

/// Builds a star.
public func graphStar(_ n: Int) throws -> Graph {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_graph()
    let code = rm_graphinv_graph_star(n, &out, &detail)
    try check(code, detail)
    return Graph(out)
}

/// Builds a wheel.
public func graphWheel(_ n: Int) throws -> Graph {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_graph()
    let code = rm_graphinv_graph_wheel(n, &out, &detail)
    try check(code, detail)
    return Graph(out)
}

/// Builds a hypercube.
public func graphHypercube(_ d: Int) throws -> Graph {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_graph()
    let code = rm_graphinv_graph_hypercube(d, &out, &detail)
    try check(code, detail)
    return Graph(out)
}

/// Builds a complete bipartite graph.
public func graphCompleteBipartite(_ a: Int, _ b: Int) throws -> Graph {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_graph()
    let code = rm_graphinv_graph_complete_bipartite(a, b, &out, &detail)
    try check(code, detail)
    return Graph(out)
}

/// Builds a rectangular grid.
public func graphGrid(_ r: Int, _ c: Int) throws -> Graph {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_graph()
    let code = rm_graphinv_graph_grid(r, c, &out, &detail)
    try check(code, detail)
    return Graph(out)
}

/// Builds the Petersen graph.
public func graphPetersen() throws -> Graph {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_graph()
    let code = rm_graphinv_graph_petersen(&out, &detail)
    try check(code, detail)
    return Graph(out)
}

/// Builds a graph from `edge_count` pairs in edges.
public func graphFromEdges(_ n: Int, _ edges: [Int]) throws -> Graph {
    var detail = rm_graphinv_error_detail()
    if edges.count % 2 != 0 { throw oddEdges() }
    var out = rm_graphinv_graph()
    let code = rm_graphinv_graph_from_edges(n, edges, edges.count / 2, &out, &detail)
    try check(code, detail)
    return Graph(out)
}

/// Writes the adjacency spectrum.
public func adjacencySpectrum(_ g: Graph, capacity: Int? = nil) throws -> [Double] {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    let room = max(capacity ?? g.n, 0)
    var buffer = [Double](repeating: 0, count: max(room, 1))
    var count = 0
    let code = buffer.withUnsafeMutableBufferPointer { out in
        rm_graphinv_adjacency_spectrum(&cg, out.baseAddress, room, &count, &detail)
    }
    try check(code, detail)
    return Array(buffer.prefix(count))
}

/// Writes the adjacency spectrum.
public func adjacencySpectrum(_ g: Graph, capacity: Int? = nil, as type: Float.Type) throws -> [Float] {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    let room = max(capacity ?? g.n, 0)
    var buffer = [Float](repeating: 0, count: max(room, 1))
    var count = 0
    let code = buffer.withUnsafeMutableBufferPointer { out in
        rm_graphinv_adjacency_spectrum_f32(&cg, out.baseAddress, room, &count, &detail)
    }
    try check(code, detail)
    return Array(buffer.prefix(count))
}

/// Writes the Laplacian spectrum.
public func laplacianSpectrum(_ g: Graph, capacity: Int? = nil) throws -> [Double] {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    let room = max(capacity ?? g.n, 0)
    var buffer = [Double](repeating: 0, count: max(room, 1))
    var count = 0
    let code = buffer.withUnsafeMutableBufferPointer { out in
        rm_graphinv_laplacian_spectrum(&cg, out.baseAddress, room, &count, &detail)
    }
    try check(code, detail)
    return Array(buffer.prefix(count))
}

/// Writes the Laplacian spectrum.
public func laplacianSpectrum(_ g: Graph, capacity: Int? = nil, as type: Float.Type) throws -> [Float] {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    let room = max(capacity ?? g.n, 0)
    var buffer = [Float](repeating: 0, count: max(room, 1))
    var count = 0
    let code = buffer.withUnsafeMutableBufferPointer { out in
        rm_graphinv_laplacian_spectrum_f32(&cg, out.baseAddress, room, &count, &detail)
    }
    try check(code, detail)
    return Array(buffer.prefix(count))
}

/// Writes the signless Laplacian spectrum.
public func signlessLaplacianSpectrum(_ g: Graph, capacity: Int? = nil) throws -> [Double] {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    let room = max(capacity ?? g.n, 0)
    var buffer = [Double](repeating: 0, count: max(room, 1))
    var count = 0
    let code = buffer.withUnsafeMutableBufferPointer { out in
        rm_graphinv_signless_laplacian_spectrum(&cg, out.baseAddress, room, &count, &detail)
    }
    try check(code, detail)
    return Array(buffer.prefix(count))
}

/// Writes the signless Laplacian spectrum.
public func signlessLaplacianSpectrum(_ g: Graph, capacity: Int? = nil, as type: Float.Type) throws -> [Float] {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    let room = max(capacity ?? g.n, 0)
    var buffer = [Float](repeating: 0, count: max(room, 1))
    var count = 0
    let code = buffer.withUnsafeMutableBufferPointer { out in
        rm_graphinv_signless_laplacian_spectrum_f32(&cg, out.baseAddress, room, &count, &detail)
    }
    try check(code, detail)
    return Array(buffer.prefix(count))
}

/// Writes the normalized Laplacian spectrum.
public func normalizedLaplacianSpectrum(_ g: Graph, capacity: Int? = nil) throws -> [Double] {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    let room = max(capacity ?? g.n, 0)
    var buffer = [Double](repeating: 0, count: max(room, 1))
    var count = 0
    let code = buffer.withUnsafeMutableBufferPointer { out in
        rm_graphinv_normalized_laplacian_spectrum(&cg, out.baseAddress, room, &count, &detail)
    }
    try check(code, detail)
    return Array(buffer.prefix(count))
}

/// Writes the normalized Laplacian spectrum.
public func normalizedLaplacianSpectrum(_ g: Graph, capacity: Int? = nil, as type: Float.Type) throws -> [Float] {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    let room = max(capacity ?? g.n, 0)
    var buffer = [Float](repeating: 0, count: max(room, 1))
    var count = 0
    let code = buffer.withUnsafeMutableBufferPointer { out in
        rm_graphinv_normalized_laplacian_spectrum_f32(&cg, out.baseAddress, room, &count, &detail)
    }
    try check(code, detail)
    return Array(buffer.prefix(count))
}

/// Characteristic polynomial of the adjacency matrix.
public func characteristicPolynomial(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_characteristic_polynomial(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Characteristic polynomial of the Laplacian matrix.
public func laplacianCharacteristicPolynomial(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_laplacian_characteristic_polynomial(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Chromatic polynomial.
public func chromaticPolynomial(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_chromatic_polynomial(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Matching polynomial.
public func matchingPolynomial(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_matching_polynomial(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Independence polynomial.
public func independencePolynomial(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_independence_polynomial(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Clique polynomial.
public func cliquePolynomial(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_clique_polynomial(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Tutte polynomial.
public func tuttePolynomial(_ g: Graph) throws -> Tutte {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_tutte()
    let code = rm_graphinv_tutte_polynomial(&cg, &out, &detail)
    try check(code, detail)
    return Tutte(out)
}

/// Chromatic number.
public func chromaticNumber(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_chromatic_number(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Independence number.
public func independenceNumber(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_independence_number(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Clique number.
public func cliqueNumber(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_clique_number(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Number of connected components.
public func componentCount(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_component_count(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Diameter.
public func diameter(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_diameter(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Radius.
public func radius(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_radius(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Girth.
public func girth(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_girth(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Triangle count.
public func triangleCount(_ g: Graph) throws -> UInt64 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out: UInt64 = 0
    let code = rm_graphinv_triangle_count(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Wiener index.
public func wienerIndex(_ g: Graph) throws -> UInt64 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out: UInt64 = 0
    let code = rm_graphinv_wiener_index(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Perfect matching count.
public func perfectMatchingCount(_ g: Graph) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_u128()
    let code = rm_graphinv_perfect_matching_count(&cg, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Spanning tree count.
public func spanningTreeCount(_ g: Graph) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_u128()
    let code = rm_graphinv_spanning_tree_count(&cg, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Number of labeled graphs on n vertices.
public func labeledGraphCount(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_labeled_graph_count(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Number of connected labeled graphs on n vertices.
public func connectedLabeledGraphCount(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_connected_labeled_graph_count(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Number of labeled trees on n vertices.
public func labeledTreeCount(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_labeled_tree_count(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Number of unlabeled graphs on n vertices.
public func unlabeledGraphCount(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_unlabeled_graph_count(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Number of unlabeled trees on n vertices.
public func unlabeledTreeCount(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_unlabeled_tree_count(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Characteristic polynomial of the signless Laplacian.
public func signlessLaplacianCharacteristicPolynomial(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_signless_laplacian_characteristic_polynomial(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Characteristic polynomial of the distance matrix.
public func distanceCharacteristicPolynomial(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_distance_characteristic_polynomial(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Characteristic polynomial of the Seidel matrix.
public func seidelCharacteristicPolynomial(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_seidel_characteristic_polynomial(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Returns line graph. Exact for both ABI names.
public func lineGraph(_ g: Graph) throws -> Graph {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_graph()
    let code = rm_graphinv_line_graph(&cg, &out, &detail)
    try check(code, detail)
    return Graph(out)
}

/// Returns line graph. Exact for both ABI names.
public func lineGraphF32(_ g: Graph) throws -> Graph {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_graph()
    let code = rm_graphinv_line_graph_f32(&cg, &out, &detail)
    try check(code, detail)
    return Graph(out)
}

/// Returns chromatic index. Exact for both ABI names.
public func chromaticIndex(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_chromatic_index(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns chromatic index. Exact for both ABI names.
public func chromaticIndexF32(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_chromatic_index_f32(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns acyclic orientation count. Exact for both ABI names.
public func acyclicOrientationCount(_ g: Graph) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_u128()
    let code = rm_graphinv_acyclic_orientation_count(&cg, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns acyclic orientation count. Exact for both ABI names.
public func acyclicOrientationCountF32(_ g: Graph) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_u128()
    let code = rm_graphinv_acyclic_orientation_count_f32(&cg, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns labeled rooted tree count. Exact for both ABI names.
public func labeledRootedTreeCount(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_labeled_rooted_tree_count(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns labeled rooted tree count. Exact for both ABI names.
public func labeledRootedTreeCountF32(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_labeled_rooted_tree_count_f32(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns labeled forest count. Exact for both ABI names.
public func labeledForestCount(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_labeled_forest_count(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns labeled forest count. Exact for both ABI names.
public func labeledForestCountF32(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_labeled_forest_count_f32(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns unlabeled rooted tree count. Exact for both ABI names.
public func unlabeledRootedTreeCount(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_unlabeled_rooted_tree_count(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns unlabeled rooted tree count. Exact for both ABI names.
public func unlabeledRootedTreeCountF32(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_unlabeled_rooted_tree_count_f32(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns unlabeled connected graph count. Exact for both ABI names.
public func unlabeledConnectedGraphCount(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_unlabeled_connected_graph_count(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns unlabeled connected graph count. Exact for both ABI names.
public func unlabeledConnectedGraphCountF32(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_unlabeled_connected_graph_count_f32(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns unlabeled forest count. Exact for both ABI names.
public func unlabeledForestCount(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_unlabeled_forest_count(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns unlabeled forest count. Exact for both ABI names.
public func unlabeledForestCountF32(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_unlabeled_forest_count_f32(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns labeled even graph count. Exact for both ABI names.
public func labeledEvenGraphCount(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_labeled_even_graph_count(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns labeled even graph count. Exact for both ABI names.
public func labeledEvenGraphCountF32(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_labeled_even_graph_count_f32(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns labeled bicoloured graph count. Exact for both ABI names.
public func labeledBicolouredGraphCount(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_labeled_bicoloured_graph_count(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns labeled bicoloured graph count. Exact for both ABI names.
public func labeledBicolouredGraphCountF32(_ n: Int) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var out = rm_graphinv_u128()
    let code = rm_graphinv_labeled_bicoloured_graph_count_f32(n, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns domination polynomial. Exact for both ABI names.
public func dominationPolynomial(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_domination_polynomial(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Returns domination polynomial. Exact for both ABI names.
public func dominationPolynomialF32(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_domination_polynomial_f32(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Returns domination number. Exact for both ABI names.
public func dominationNumber(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_domination_number(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns domination number. Exact for both ABI names.
public func dominationNumberF32(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_domination_number_f32(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns independent domination number. Exact for both ABI names.
public func independentDominationNumber(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_independent_domination_number(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns independent domination number. Exact for both ABI names.
public func independentDominationNumberF32(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_independent_domination_number_f32(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns vertex cover number. Exact for both ABI names.
public func vertexCoverNumber(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_vertex_cover_number(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns vertex cover number. Exact for both ABI names.
public func vertexCoverNumberF32(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_vertex_cover_number_f32(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns matching number. Exact for both ABI names.
public func matchingNumber(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_matching_number(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns matching number. Exact for both ABI names.
public func matchingNumberF32(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_matching_number_f32(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns hosoya index. Exact for both ABI names.
public func hosoyaIndex(_ g: Graph) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_u128()
    let code = rm_graphinv_hosoya_index(&cg, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns hosoya index. Exact for both ABI names.
public func hosoyaIndexF32(_ g: Graph) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_u128()
    let code = rm_graphinv_hosoya_index_f32(&cg, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns edge cover number. Exact for both ABI names.
public func edgeCoverNumber(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_edge_cover_number(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns edge cover number. Exact for both ABI names.
public func edgeCoverNumberF32(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_edge_cover_number_f32(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns center. Exact for both ABI names.
public func center(_ g: Graph) throws -> UInt32 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out: UInt32 = 0
    let code = rm_graphinv_center(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns center. Exact for both ABI names.
public func centerF32(_ g: Graph) throws -> UInt32 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out: UInt32 = 0
    let code = rm_graphinv_center_f32(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns periphery. Exact for both ABI names.
public func periphery(_ g: Graph) throws -> UInt32 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out: UInt32 = 0
    let code = rm_graphinv_periphery(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns periphery. Exact for both ABI names.
public func peripheryF32(_ g: Graph) throws -> UInt32 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out: UInt32 = 0
    let code = rm_graphinv_periphery_f32(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns is bipartite. Exact for both ABI names.
public func isBipartite(_ g: Graph) throws -> Bool {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out: Int32 = 0
    let code = rm_graphinv_is_bipartite(&cg, &out, &detail)
    try check(code, detail)
    return out != 0
}

/// Returns is bipartite. Exact for both ABI names.
public func isBipartiteF32(_ g: Graph) throws -> Bool {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out: Int32 = 0
    let code = rm_graphinv_is_bipartite_f32(&cg, &out, &detail)
    try check(code, detail)
    return out != 0
}

/// Returns odd girth. Exact for both ABI names.
public func oddGirth(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_odd_girth(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns odd girth. Exact for both ABI names.
public func oddGirthF32(_ g: Graph) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_odd_girth_f32(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns hyper wiener index. Exact for both ABI names.
public func hyperWienerIndex(_ g: Graph) throws -> UInt64 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out: UInt64 = 0
    let code = rm_graphinv_hyper_wiener_index(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns hyper wiener index. Exact for both ABI names.
public func hyperWienerIndexF32(_ g: Graph) throws -> UInt64 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out: UInt64 = 0
    let code = rm_graphinv_hyper_wiener_index_f32(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns degree distance. Exact for both ABI names.
public func degreeDistance(_ g: Graph) throws -> UInt64 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out: UInt64 = 0
    let code = rm_graphinv_degree_distance(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns degree distance. Exact for both ABI names.
public func degreeDistanceF32(_ g: Graph) throws -> UInt64 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out: UInt64 = 0
    let code = rm_graphinv_degree_distance_f32(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns gutman index. Exact for both ABI names.
public func gutmanIndex(_ g: Graph) throws -> UInt64 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out: UInt64 = 0
    let code = rm_graphinv_gutman_index(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns gutman index. Exact for both ABI names.
public func gutmanIndexF32(_ g: Graph) throws -> UInt64 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out: UInt64 = 0
    let code = rm_graphinv_gutman_index_f32(&cg, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns flow polynomial. Exact for both ABI names.
public func flowPolynomial(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_flow_polynomial(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Returns flow polynomial. Exact for both ABI names.
public func flowPolynomialF32(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_flow_polynomial_f32(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Returns reliability polynomial. Exact for both ABI names.
public func reliabilityPolynomial(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_reliability_polynomial(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Returns reliability polynomial. Exact for both ABI names.
public func reliabilityPolynomialF32(_ g: Graph) throws -> Polynomial {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_poly()
    let code = rm_graphinv_reliability_polynomial_f32(&cg, &out, &detail)
    try check(code, detail)
    return Polynomial(out)
}

/// Returns vertex eccentricity; exact for both ABI names.
public func eccentricity(_ g: Graph, _ v: Int) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_eccentricity(&cg, v, &out, &detail)
    try check(code, detail)
    return out
}

/// Writes maximum matching pairs as consecutive endpoints; `out_len` is capacity in pairs.
public func maximumMatching(_ g: Graph) throws -> [Int] {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var buffer = [Int](repeating: 0, count: 2 * max(g.n, 1))
    var count = 0
    let code = buffer.withUnsafeMutableBufferPointer { out in
        rm_graphinv_maximum_matching(&cg, out.baseAddress, g.n, &count, &detail)
    }
    try check(code, detail)
    return Array(buffer.prefix(count * 2))
}

/// Returns vertex eccentricity; exact for both ABI names.
public func eccentricityF32(_ g: Graph, _ v: Int) throws -> Int {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = 0
    let code = rm_graphinv_eccentricity_f32(&cg, v, &out, &detail)
    try check(code, detail)
    return out
}

/// Writes maximum matching pairs as consecutive endpoints; `out_len` is capacity in pairs.
public func maximumMatchingF32(_ g: Graph) throws -> [Int] {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var buffer = [Int](repeating: 0, count: 2 * max(g.n, 1))
    var count = 0
    let code = buffer.withUnsafeMutableBufferPointer { out in
        rm_graphinv_maximum_matching_f32(&cg, out.baseAddress, g.n, &count, &detail)
    }
    try check(code, detail)
    return Array(buffer.prefix(count * 2))
}

/// Returns the proper colouring count with k labelled colours.
public func properColouringCount(_ g: Graph, _ k: UInt32) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_u128()
    let code = rm_graphinv_proper_colouring_count(&cg, k, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns the exact proper colouring count; identical to the unsuffixed export.
public func properColouringCountF32(_ g: Graph, _ k: UInt32) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_u128()
    let code = rm_graphinv_proper_colouring_count_f32(&cg, k, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns the walk count of length k (at most 128).
public func walkCount(_ g: Graph, _ k: UInt32) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_u128()
    let code = rm_graphinv_walk_count(&cg, k, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}

/// Returns the closed walk count of length k (at most 128).
public func closedWalkCount(_ g: Graph, _ k: UInt32) throws -> UInt128 {
    var detail = rm_graphinv_error_detail()
    var cg = g.cValue
    var out = rm_graphinv_u128()
    let code = rm_graphinv_closed_walk_count(&cg, k, &out, &detail)
    try check(code, detail)
    return UInt128(out)
}
