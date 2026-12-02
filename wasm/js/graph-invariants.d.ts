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
  hypercube(n: number): Graph;
  completeBipartite(a: number, b: number): Graph;
  grid(a: number, b: number): Graph;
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
