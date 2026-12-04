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
  return call(() => coefficients([engine().f64.walk_count(g, k)])[0]?.[0] ?? 0);
}
/** Count walks returning to their starting vertex after k edges.
 * @customfunction CLOSED_WALK_COUNT
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @param k Walk length in edges, integer 0 to 128.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function closed_walk_count(g: Graph, k: number): number | string {
  return call(() => coefficients([engine().f64.closed_walk_count(g, k)])[0]?.[0] ?? 0);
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
  return call(() => coefficients([engine().f64.acyclic_orientation_count(g)])[0]?.[0] ?? 0);
}
/** Count proper colourings with k labelled colours.
 * @customfunction PROPER_COLOURING_COUNT
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @param k Number of labelled colours, integer 0 to 4294967295.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function proper_colouring_count(g: Graph, k: number): number | string {
  return call(() => coefficients([engine().f64.proper_colouring_count(g, k)])[0]?.[0] ?? 0);
}
/** Count labeled graphs on n vertices.
 * @customfunction LABELED_GRAPH_COUNT
 * @param n Vertex count, integer 0 to 16.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function labeled_graph_count(n: number): number | string {
  return call(() => coefficients([engine().f64.labeled_graph_count(n)])[0]?.[0] ?? 0);
}
/** Count connected labeled graphs on n vertices.
 * @customfunction CONNECTED_LABELED_GRAPH_COUNT
 * @param n Vertex count, integer 0 to 16.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function connected_labeled_graph_count(n: number): number | string {
  return call(() => coefficients([engine().f64.connected_labeled_graph_count(n)])[0]?.[0] ?? 0);
}
/** Count labeled trees on n vertices.
 * @customfunction LABELED_TREE_COUNT
 * @param n Vertex count, integer 0 to 28.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function labeled_tree_count(n: number): number | string {
  return call(() => coefficients([engine().f64.labeled_tree_count(n)])[0]?.[0] ?? 0);
}
/** Count unlabeled graphs on n vertices.
 * @customfunction UNLABELED_GRAPH_COUNT
 * @param n Vertex count, integer 0 to 16.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function unlabeled_graph_count(n: number): number | string {
  return call(() => coefficients([engine().f64.unlabeled_graph_count(n)])[0]?.[0] ?? 0);
}
/** Count unlabeled free trees on n vertices.
 * @customfunction UNLABELED_TREE_COUNT
 * @param n Vertex count, integer 0 to 84.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function unlabeled_tree_count(n: number): number | string {
  return call(() => coefficients([engine().f64.unlabeled_tree_count(n)])[0]?.[0] ?? 0);
}
/** Count labeled rooted trees on n vertices.
 * @customfunction LABELED_ROOTED_TREE_COUNT
 * @param n Vertex count, integer 0 to 27.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function labeled_rooted_tree_count(n: number): number | string {
  return call(() => coefficients([engine().f64.labeled_rooted_tree_count(n)])[0]?.[0] ?? 0);
}
/** Count labeled forests on n vertices.
 * @customfunction LABELED_FOREST_COUNT
 * @param n Vertex count, integer 0 to 28.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function labeled_forest_count(n: number): number | string {
  return call(() => coefficients([engine().f64.labeled_forest_count(n)])[0]?.[0] ?? 0);
}
/** Count unlabeled rooted trees on n vertices.
 * @customfunction UNLABELED_ROOTED_TREE_COUNT
 * @param n Vertex count, integer 0 to 84.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function unlabeled_rooted_tree_count(n: number): number | string {
  return call(() => coefficients([engine().f64.unlabeled_rooted_tree_count(n)])[0]?.[0] ?? 0);
}
/** Count connected unlabeled graphs on n vertices.
 * @customfunction UNLABELED_CONNECTED_GRAPH_COUNT
 * @param n Vertex count, integer 0 to 16.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function unlabeled_connected_graph_count(n: number): number | string {
  return call(() => coefficients([engine().f64.unlabeled_connected_graph_count(n)])[0]?.[0] ?? 0);
}
/** Count unlabeled forests on n vertices.
 * @customfunction UNLABELED_FOREST_COUNT
 * @param n Vertex count, integer 0 to 84.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function unlabeled_forest_count(n: number): number | string {
  return call(() => coefficients([engine().f64.unlabeled_forest_count(n)])[0]?.[0] ?? 0);
}
/** Count labeled graphs with every vertex degree even on n vertices.
 * @customfunction LABELED_EVEN_GRAPH_COUNT
 * @param n Vertex count, integer 0 to 17.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function labeled_even_graph_count(n: number): number | string {
  return call(() => coefficients([engine().f64.labeled_even_graph_count(n)])[0]?.[0] ?? 0);
}
/** Count labeled graphs with a chosen proper two-colouring on n vertices.
 * @customfunction LABELED_BICOLOURED_GRAPH_COUNT
 * @param n Vertex count, integer 0 to 20.
 * @returns Dimensionless exact count; large integers are digit text.
 */
export function labeled_bicoloured_graph_count(n: number): number | string {
  return call(() => coefficients([engine().f64.labeled_bicoloured_graph_count(n)])[0]?.[0] ?? 0);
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
