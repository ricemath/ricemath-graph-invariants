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
export declare function load(source: BufferSource | WebAssembly.Module): Promise<GraphInvariants>;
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

export interface InvariantsF64 {
  adjacency_spectrum(g: Graph): Float64Array;
  laplacian_spectrum(g: Graph): Float64Array;
  signless_laplacian_spectrum(g: Graph): Float64Array;
  normalized_laplacian_spectrum(g: Graph): Float64Array;
  characteristic_polynomial(g: Graph): bigint[];
  laplacian_characteristic_polynomial(g: Graph): bigint[];
  chromatic_polynomial(g: Graph): bigint[];
  matching_polynomial(g: Graph): bigint[];
  independence_polynomial(g: Graph): bigint[];
  clique_polynomial(g: Graph): bigint[];
  tutte_polynomial(g: Graph): Tutte;
  chromatic_number(g: Graph): number;
  independence_number(g: Graph): number;
  clique_number(g: Graph): number;
  component_count(g: Graph): number;
  diameter(g: Graph): number;
  radius(g: Graph): number;
  girth(g: Graph): number;
  triangle_count(g: Graph): bigint;
  wiener_index(g: Graph): bigint;
  perfect_matching_count(g: Graph): bigint;
  spanning_tree_count(g: Graph): bigint;
  labeled_graph_count(n: number): bigint;
  connected_labeled_graph_count(n: number): bigint;
  labeled_tree_count(n: number): bigint;
  unlabeled_graph_count(n: number): bigint;
  unlabeled_tree_count(n: number): bigint;
  signless_laplacian_characteristic_polynomial(g: Graph): bigint[];
  distance_characteristic_polynomial(g: Graph): bigint[];
  seidel_characteristic_polynomial(g: Graph): bigint[];
  walk_count(g: Graph, k: number): bigint;
  closed_walk_count(g: Graph, k: number): bigint;
  line_graph(g: Graph): Graph;
  chromatic_index(g: Graph): number;
  acyclic_orientation_count(g: Graph): bigint;
  proper_colouring_count(g: Graph, k: number): bigint;
  labeled_rooted_tree_count(n: number): bigint;
  labeled_forest_count(n: number): bigint;
  unlabeled_rooted_tree_count(n: number): bigint;
  unlabeled_connected_graph_count(n: number): bigint;
  unlabeled_forest_count(n: number): bigint;
  labeled_even_graph_count(n: number): bigint;
  labeled_bicoloured_graph_count(n: number): bigint;
  domination_polynomial(g: Graph): bigint[];
  domination_number(g: Graph): number;
  independent_domination_number(g: Graph): number;
  vertex_cover_number(g: Graph): number;
  matching_number(g: Graph): number;
  maximum_matching(g: Graph): [number, number][];
  hosoya_index(g: Graph): bigint;
  edge_cover_number(g: Graph): number;
  eccentricity(g: Graph, v: number): number;
  center(g: Graph): number;
  periphery(g: Graph): number;
  is_bipartite(g: Graph): boolean;
  odd_girth(g: Graph): number;
  hyper_wiener_index(g: Graph): bigint;
  degree_distance(g: Graph): bigint;
  gutman_index(g: Graph): bigint;
  flow_polynomial(g: Graph): bigint[];
  reliability_polynomial(g: Graph): bigint[];
}
