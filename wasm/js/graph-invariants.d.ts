export declare const KIND: { readonly OK: 0; readonly INVALID_INPUT: 1; readonly NO_VALUE: 2; readonly NULL_POINTER: 3; readonly PANIC: 4; readonly UNKNOWN_ERROR: 5; readonly BAD_CALL: 100 };
export declare class GraphError extends Error {
  name: string;
  code: number;
  kind: number;
  kindName: string;
  position: number;
  field: string;
  reason: string;
  constructor(code: number, kindName: string, field?: string, reason?: string);
}
export declare const WASM_FILE: "ricemath_graph_invariants_wasm.wasm";
/** With no argument, loads the module packaged next to graph-invariants.js. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<GraphInvariants>;
export interface Graph {
  readonly n: number;
  readonly adjacency: Uint32Array;
}
export interface Tutte {
  xDegree: number;
  yDegree: number;
  coefficients: bigint[][];
}
export interface Graphs {
  empty(n: number): Graph;
  path(n: number): Graph;
  cycle(n: number): Graph;
  complete(n: number): Graph;
  star(n: number): Graph;
  wheel(n: number): Graph;
  hypercube(d: number): Graph;
  completeBipartite(a: number, b: number): Graph;
  grid(r: number, c: number): Graph;
  petersen(): Graph;
  fromEdges(n: number, edges: [number, number][]): Graph;
}
export interface Spectra {
  adjacencySpectrum(g: Graph): Float64Array;
  laplacianSpectrum(g: Graph): Float64Array;
  signlessLaplacianSpectrum(g: Graph): Float64Array;
  normalizedLaplacianSpectrum(g: Graph): Float64Array;
}
export interface GraphInvariants {
  version: string;
  exports: WebAssembly.Exports & { memory: WebAssembly.Memory };
  functionNames: readonly string[];
  call(name: string, words: number[], single?: boolean): BigUint64Array;
  graphs: Graphs;
  f32: Spectra;
  f64: InvariantsF64;
  adjacencySpectrum(g: Graph): Float64Array;
  laplacianSpectrum(g: Graph): Float64Array;
  signlessLaplacianSpectrum(g: Graph): Float64Array;
  normalizedLaplacianSpectrum(g: Graph): Float64Array;
  characteristicPolynomial(g: Graph): bigint[];
  laplacianCharacteristicPolynomial(g: Graph): bigint[];
  chromaticPolynomial(g: Graph): bigint[];
  matchingPolynomial(g: Graph): bigint[];
  independencePolynomial(g: Graph): bigint[];
  cliquePolynomial(g: Graph): bigint[];
  tuttePolynomial(g: Graph): Tutte;
  chromaticNumber(g: Graph): number;
  independenceNumber(g: Graph): number;
  cliqueNumber(g: Graph): number;
  componentCount(g: Graph): number;
  diameter(g: Graph): number;
  radius(g: Graph): number;
  girth(g: Graph): number;
  triangleCount(g: Graph): bigint;
  wienerIndex(g: Graph): bigint;
  perfectMatchingCount(g: Graph): bigint;
  spanningTreeCount(g: Graph): bigint;
  labeledGraphCount(n: number): bigint;
  connectedLabeledGraphCount(n: number): bigint;
  labeledTreeCount(n: number): bigint;
  unlabeledGraphCount(n: number): bigint;
  unlabeledTreeCount(n: number): bigint;
}

export type InvariantsF64 =
  { [K in "adjacency_spectrum" | "laplacian_spectrum" | "signless_laplacian_spectrum" | "normalized_laplacian_spectrum"]: (g: Graph) => Float64Array } &
  { [K in "characteristic_polynomial" | "laplacian_characteristic_polynomial" | "chromatic_polynomial" | "matching_polynomial" | "independence_polynomial" | "clique_polynomial" | "signless_laplacian_characteristic_polynomial" | "distance_characteristic_polynomial" | "seidel_characteristic_polynomial" | "domination_polynomial" | "flow_polynomial" | "reliability_polynomial"]: (g: Graph) => bigint[] } &
  { [K in "tutte_polynomial"]: (g: Graph) => Tutte } &
  { [K in "chromatic_number" | "independence_number" | "clique_number" | "component_count" | "diameter" | "radius" | "girth" | "chromatic_index" | "domination_number" | "independent_domination_number" | "vertex_cover_number" | "matching_number" | "edge_cover_number" | "center" | "periphery" | "odd_girth"]: (g: Graph) => number } &
  { [K in "triangle_count" | "wiener_index" | "perfect_matching_count" | "spanning_tree_count" | "acyclic_orientation_count" | "hosoya_index" | "hyper_wiener_index" | "degree_distance" | "gutman_index"]: (g: Graph) => bigint } &
  { [K in "labeled_graph_count" | "connected_labeled_graph_count" | "labeled_tree_count" | "unlabeled_graph_count" | "unlabeled_tree_count" | "labeled_rooted_tree_count" | "labeled_forest_count" | "unlabeled_rooted_tree_count" | "unlabeled_connected_graph_count" | "unlabeled_forest_count" | "labeled_even_graph_count" | "labeled_bicoloured_graph_count"]: (n: number) => bigint } &
  { [K in "walk_count" | "closed_walk_count" | "proper_colouring_count"]: (g: Graph, k: number) => bigint } &
  { [K in "line_graph"]: (g: Graph) => Graph } &
  { [K in "maximum_matching"]: (g: Graph) => [number, number][] } &
  { [K in "eccentricity"]: (g: Graph, v: number) => number } &
  { [K in "is_bipartite"]: (g: Graph) => boolean };
