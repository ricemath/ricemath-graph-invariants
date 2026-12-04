import type { Graph } from "../../wasm/js/graph-invariants.js";
import { call, coefficients, engine } from "./engine.ts";

/**
 * Exact characteristic polynomial of the adjacency matrix.
 * @customfunction CHARACTERISTIC_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless integer coefficients from x^0 upward, as a column; large integers are digit text.
 */
export function characteristic_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.characteristic_polynomial(g)));
}

/**
 * Exact characteristic polynomial of the Laplacian matrix D - A.
 * @customfunction LAPLACIAN_CHARACTERISTIC_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless integer coefficients from x^0 upward, as a column; large integers are digit text.
 */
export function laplacian_characteristic_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.laplacian_characteristic_polynomial(g)));
}

/**
 * Exact characteristic polynomial of the signless Laplacian matrix D + A.
 * @customfunction SIGNLESS_LAPLACIAN_CHARACTERISTIC_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless integer coefficients from x^0 upward, as a column; large integers are digit text.
 */
export function signless_laplacian_characteristic_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.signless_laplacian_characteristic_polynomial(g)));
}

/**
 * Exact characteristic polynomial of the shortest-path distance matrix.
 * @customfunction DISTANCE_CHARACTERISTIC_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, connected.
 * @returns Dimensionless integer coefficients from x^0 upward, as a column; large integers are digit text.
 */
export function distance_characteristic_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.distance_characteristic_polynomial(g)));
}
/** Exact characteristic polynomial of S = J - I - 2A.
 * @customfunction SEIDEL_CHARACTERISTIC_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.
 */
export function seidel_characteristic_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.seidel_characteristic_polynomial(g)));
}
/** Count walks with ordered endpoints and k edges.
 * @customfunction WALK_COUNT
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @param k Walk length in edges, integer 0 to 128.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function walk_count(g: Graph, k: number): number | string {
  return call(() => exact(engine().f64.walk_count(g, k)));
}
/** Count walks returning to their starting vertex after k edges.
 * @customfunction CLOSED_WALK_COUNT
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @param k Walk length in edges, integer 0 to 128.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function closed_walk_count(g: Graph, k: number): number | string {
  return call(() => exact(engine().f64.closed_walk_count(g, k)));
}
/** Count proper vertex colourings by number of colours.
 * @customfunction CHROMATIC_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.
 */
export function chromatic_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.chromatic_polynomial(g)));
}
/** Minimum number of colours in a proper vertex colouring.
 * @customfunction CHROMATIC_NUMBER
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Number of colours.
 */
export function chromatic_number(g: Graph): number {
  return call(() => engine().f64.chromatic_number(g));
}
/** Build the line graph in input edge order.
 * @customfunction LINE_GRAPH
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, at most 32 edges.
 * @returns One row: vertex count n, then 32 dimensionless adjacency bitsets.
 */
export function line_graph(g: Graph): number[][] {
  return call(() =>
    ((v: Graph): number[][] => [[v.n, ...v.adjacency]])(engine().f64.line_graph(g)),
  );
}
/** Minimum number of colours in a proper edge colouring.
 * @customfunction CHROMATIC_INDEX
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, at most 32 edges.
 * @returns Number of colours.
 */
export function chromatic_index(g: Graph): number {
  return call(() => engine().f64.chromatic_index(g));
}
/** Count acyclic orientations of the graph.
 * @customfunction ACYCLIC_ORIENTATION_COUNT
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function acyclic_orientation_count(g: Graph): number | string {
  return call(() => exact(engine().f64.acyclic_orientation_count(g)));
}
/** Count proper colourings with k labelled colours.
 * @customfunction PROPER_COLOURING_COUNT
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @param k Number of labelled colours, integer 0 to 4294967295.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function proper_colouring_count(g: Graph, k: number): number | string {
  return call(() => exact(engine().f64.proper_colouring_count(g, k)));
}
/** Count labeled graphs on n vertices.
 * @customfunction LABELED_GRAPH_COUNT
 * @param n Vertex count, integer 0 to 16.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function labeled_graph_count(n: number): number | string {
  return call(() => exact(engine().f64.labeled_graph_count(n)));
}
/** Count connected labeled graphs on n vertices.
 * @customfunction CONNECTED_LABELED_GRAPH_COUNT
 * @param n Vertex count, integer 0 to 16.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function connected_labeled_graph_count(n: number): number | string {
  return call(() => exact(engine().f64.connected_labeled_graph_count(n)));
}
/** Count labeled trees on n vertices.
 * @customfunction LABELED_TREE_COUNT
 * @param n Vertex count, integer 0 to 28.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function labeled_tree_count(n: number): number | string {
  return call(() => exact(engine().f64.labeled_tree_count(n)));
}
/** Count unlabeled graphs on n vertices.
 * @customfunction UNLABELED_GRAPH_COUNT
 * @param n Vertex count, integer 0 to 16.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function unlabeled_graph_count(n: number): number | string {
  return call(() => exact(engine().f64.unlabeled_graph_count(n)));
}
/** Count unlabeled free trees on n vertices.
 * @customfunction UNLABELED_TREE_COUNT
 * @param n Vertex count, integer 0 to 84.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function unlabeled_tree_count(n: number): number | string {
  return call(() => exact(engine().f64.unlabeled_tree_count(n)));
}
/** Count labeled rooted trees on n vertices.
 * @customfunction LABELED_ROOTED_TREE_COUNT
 * @param n Vertex count, integer 0 to 27.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function labeled_rooted_tree_count(n: number): number | string {
  return call(() => exact(engine().f64.labeled_rooted_tree_count(n)));
}
/** Count labeled forests on n vertices.
 * @customfunction LABELED_FOREST_COUNT
 * @param n Vertex count, integer 0 to 28.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function labeled_forest_count(n: number): number | string {
  return call(() => exact(engine().f64.labeled_forest_count(n)));
}
/** Count unlabeled rooted trees on n vertices.
 * @customfunction UNLABELED_ROOTED_TREE_COUNT
 * @param n Vertex count, integer 0 to 84.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function unlabeled_rooted_tree_count(n: number): number | string {
  return call(() => exact(engine().f64.unlabeled_rooted_tree_count(n)));
}
/** Count connected unlabeled graphs on n vertices.
 * @customfunction UNLABELED_CONNECTED_GRAPH_COUNT
 * @param n Vertex count, integer 0 to 16.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function unlabeled_connected_graph_count(n: number): number | string {
  return call(() => exact(engine().f64.unlabeled_connected_graph_count(n)));
}
/** Count unlabeled forests on n vertices.
 * @customfunction UNLABELED_FOREST_COUNT
 * @param n Vertex count, integer 0 to 84.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function unlabeled_forest_count(n: number): number | string {
  return call(() => exact(engine().f64.unlabeled_forest_count(n)));
}
/** Count labeled graphs with every vertex degree even on n vertices.
 * @customfunction LABELED_EVEN_GRAPH_COUNT
 * @param n Vertex count, integer 0 to 17.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function labeled_even_graph_count(n: number): number | string {
  return call(() => exact(engine().f64.labeled_even_graph_count(n)));
}
/** Count labeled graphs with a chosen proper two-colouring on n vertices.
 * @customfunction LABELED_BICOLOURED_GRAPH_COUNT
 * @param n Vertex count, integer 0 to 20.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function labeled_bicoloured_graph_count(n: number): number | string {
  return call(() => exact(engine().f64.labeled_bicoloured_graph_count(n)));
}
/** Count independent vertex sets by size.
 * @customfunction INDEPENDENCE_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.
 */
export function independence_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.independence_polynomial(g)));
}
/** Count cliques by vertex count.
 * @customfunction CLIQUE_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.
 */
export function clique_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.clique_polynomial(g)));
}
/** Number of vertices in a largest independent set.
 * @customfunction INDEPENDENCE_NUMBER
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Number of vertices.
 */
export function independence_number(g: Graph): number {
  return call(() => engine().f64.independence_number(g));
}
/** Number of vertices in a largest clique.
 * @customfunction CLIQUE_NUMBER
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Number of vertices.
 */
export function clique_number(g: Graph): number {
  return call(() => engine().f64.clique_number(g));
}
/** Count dominating vertex sets by size.
 * @customfunction DOMINATION_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 24 vertices.
 * @returns Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.
 */
export function domination_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.domination_polynomial(g)));
}
/** Least size of a dominating vertex set.
 * @customfunction DOMINATION_NUMBER
 * @param g Dimensionless simple undirected graph, 0 to 24 vertices.
 * @returns Number of vertices.
 */
export function domination_number(g: Graph): number {
  return call(() => engine().f64.domination_number(g));
}
/** Least size of a maximal independent vertex set.
 * @customfunction INDEPENDENT_DOMINATION_NUMBER
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Number of vertices.
 */
export function independent_domination_number(g: Graph): number {
  return call(() => engine().f64.independent_domination_number(g));
}
/** Least size of a vertex set meeting every edge.
 * @customfunction VERTEX_COVER_NUMBER
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Number of vertices.
 */
export function vertex_cover_number(g: Graph): number {
  return call(() => engine().f64.vertex_cover_number(g));
}
function exact(value: bigint): number | string {
  return value > BigInt(Number.MAX_SAFE_INTEGER) ? String(value) : Number(value);
}
/** Encode matching counts with alternating signs.
 * @customfunction MATCHING_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.
 */
export function matching_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.matching_polynomial(g)));
}
/** Count matchings covering every vertex.
 * @customfunction PERFECT_MATCHING_COUNT
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless exact count or sum; large integers are digit text.
 */
export function perfect_matching_count(g: Graph): number | string {
  return call(() => exact(engine().f64.perfect_matching_count(g)));
}
/** Find the largest matching size.
 * @customfunction MATCHING_NUMBER
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless integer (distance in edges; vertex sets as adjacency bitmasks).
 */
export function matching_number(g: Graph): number {
  return call(() => engine().f64.matching_number(g));
}
/** Find a maximum matching as vertex pairs.
 * @customfunction MAXIMUM_MATCHING
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Rows of vertex indices u, v with u < v, one row per matching edge.
 */
export function maximum_matching(g: Graph): number[][] {
  return call(() => engine().f64.maximum_matching(g));
}
/** Count all matchings including the empty matching.
 * @customfunction HOSOYA_INDEX
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless exact count or sum; large integers are digit text.
 */
export function hosoya_index(g: Graph): number | string {
  return call(() => exact(engine().f64.hosoya_index(g)));
}
/** Find the least number of edges covering every vertex.
 * @customfunction EDGE_COVER_NUMBER
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, with no isolated vertices.
 * @returns Dimensionless integer (distance in edges; vertex sets as adjacency bitmasks).
 */
export function edge_cover_number(g: Graph): number {
  return call(() => engine().f64.edge_cover_number(g));
}
/** Count connected components.
 * @customfunction COMPONENT_COUNT
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless integer (distance in edges; vertex sets as adjacency bitmasks).
 */
export function component_count(g: Graph): number {
  return call(() => engine().f64.component_count(g));
}
/** Find the greatest shortest-path distance.
 * @customfunction DIAMETER
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected.
 * @returns Dimensionless integer (distance in edges; vertex sets as adjacency bitmasks).
 */
export function diameter(g: Graph): number {
  return call(() => engine().f64.diameter(g));
}
/** Find the smallest vertex eccentricity.
 * @customfunction RADIUS
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected.
 * @returns Dimensionless integer (distance in edges; vertex sets as adjacency bitmasks).
 */
export function radius(g: Graph): number {
  return call(() => engine().f64.radius(g));
}
/** Sum distances over unordered vertex pairs.
 * @customfunction WIENER_INDEX
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected.
 * @returns Dimensionless exact count or sum; large integers are digit text.
 */
export function wiener_index(g: Graph): number | string {
  return call(() => exact(engine().f64.wiener_index(g)));
}
/** Find the shortest cycle length.
 * @customfunction GIRTH
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, containing a cycle.
 * @returns Dimensionless integer (distance in edges; vertex sets as adjacency bitmasks).
 */
export function girth(g: Graph): number {
  return call(() => engine().f64.girth(g));
}
/** Count cycles of length three.
 * @customfunction TRIANGLE_COUNT
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless exact count or sum; large integers are digit text.
 */
export function triangle_count(g: Graph): number | string {
  return call(() => exact(engine().f64.triangle_count(g)));
}
/** Find the greatest distance from vertex v.
 * @customfunction ECCENTRICITY
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, connected.
 * @param v Vertex index, integer 0 to g.n - 1.
 * @returns Dimensionless integer (distance in edges; vertex sets as adjacency bitmasks).
 */
export function eccentricity(g: Graph, v: number): number {
  return call(() => engine().f64.eccentricity(g, v));
}
/** Select vertices of minimum eccentricity as a bitmask.
 * @customfunction CENTER
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected.
 * @returns Dimensionless integer (distance in edges; vertex sets as adjacency bitmasks).
 */
export function center(g: Graph): number {
  return call(() => engine().f64.center(g));
}
/** Select vertices of maximum eccentricity as a bitmask.
 * @customfunction PERIPHERY
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected.
 * @returns Dimensionless integer (distance in edges; vertex sets as adjacency bitmasks).
 */
export function periphery(g: Graph): number {
  return call(() => engine().f64.periphery(g));
}
/** Test whether every component admits two vertex colours.
 * @customfunction IS_BIPARTITE
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns TRUE if bipartite, otherwise FALSE.
 */
export function is_bipartite(g: Graph): boolean {
  return call(() => engine().f64.is_bipartite(g));
}
/** Find the shortest odd cycle length.
 * @customfunction ODD_GIRTH
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, containing an odd cycle.
 * @returns Dimensionless integer (distance in edges; vertex sets as adjacency bitmasks).
 */
export function odd_girth(g: Graph): number {
  return call(() => engine().f64.odd_girth(g));
}
/** Sum half the distance plus squared distance over vertex pairs.
 * @customfunction HYPER_WIENER_INDEX
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected.
 * @returns Dimensionless exact count or sum; large integers are digit text.
 */
export function hyper_wiener_index(g: Graph): number | string {
  return call(() => exact(engine().f64.hyper_wiener_index(g)));
}
/** Sum distances weighted by endpoint degree sums.
 * @customfunction DEGREE_DISTANCE
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected.
 * @returns Dimensionless exact count or sum; large integers are digit text.
 */
export function degree_distance(g: Graph): number | string {
  return call(() => exact(engine().f64.degree_distance(g)));
}
/** Sum distances weighted by endpoint degree products.
 * @customfunction GUTMAN_INDEX
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected.
 * @returns Dimensionless exact count or sum; large integers are digit text.
 */
export function gutman_index(g: Graph): number | string {
  return call(() => exact(engine().f64.gutman_index(g)));
}
/** Find ascending eigenvalues of the adjacency matrix.
 * @customfunction ADJACENCY_SPECTRUM
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless eigenvalues in ascending order as a column.
 */
export function adjacency_spectrum(g: Graph): number[][] {
  return call(() => Array.from(engine().f64.adjacency_spectrum(g), (v) => [v]));
}
/** Find ascending eigenvalues of D - A.
 * @customfunction LAPLACIAN_SPECTRUM
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless eigenvalues in ascending order as a column.
 */
export function laplacian_spectrum(g: Graph): number[][] {
  return call(() => Array.from(engine().f64.laplacian_spectrum(g), (v) => [v]));
}
/** Find ascending eigenvalues of D + A.
 * @customfunction SIGNLESS_LAPLACIAN_SPECTRUM
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless eigenvalues in ascending order as a column.
 */
export function signless_laplacian_spectrum(g: Graph): number[][] {
  return call(() => Array.from(engine().f64.signless_laplacian_spectrum(g), (v) => [v]));
}
/** Find ascending normalized Laplacian eigenvalues.
 * @customfunction NORMALIZED_LAPLACIAN_SPECTRUM
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless eigenvalues in ascending order as a column.
 */
export function normalized_laplacian_spectrum(g: Graph): number[][] {
  return call(() => Array.from(engine().f64.normalized_laplacian_spectrum(g), (v) => [v]));
}
/** Count spanning trees exactly.
 * @customfunction SPANNING_TREE_COUNT
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless exact count or sum; large integers are digit text.
 */
export function spanning_tree_count(g: Graph): number | string {
  return call(() => exact(engine().f64.spanning_tree_count(g)));
}
/** Compute the bivariate Tutte polynomial.
 * @customfunction TUTTE_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, at most 24 edges.
 * @returns One row: xDegree, yDegree, then dimensionless coefficients by x power then y power; large integers are digit text.
 */
export function tutte_polynomial(g: Graph): (number | string)[][] {
  return call(() =>
    ((t): (number | string)[][] => [[t.xDegree, t.yDegree, ...t.coefficients.flat().map(exact)]])(
      engine().f64.tutte_polynomial(g),
    ),
  );
}
/** Compute the nowhere-zero flow polynomial.
 * @customfunction FLOW_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, at most 24 edges.
 * @returns Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.
 */
export function flow_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.flow_polynomial(g)));
}
/** Compute the all-terminal reliability polynomial.
 * @customfunction RELIABILITY_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, at most 24 edges.
 * @returns Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.
 */
export function reliability_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.reliability_polynomial(g)));
}
