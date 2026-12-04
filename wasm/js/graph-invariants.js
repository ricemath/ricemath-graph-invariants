/** Status kinds, including malformed wrapper/ABI calls. */
export const KIND = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NULL_POINTER: 3, PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100 });

/** A module status and its caller-owned detail texts. */
export class GraphError extends Error {
  /** @override */
  name = 'GraphError';
  /** @param {number} code @param {string} kindName @param {string} [field] @param {string} [reason] */
  constructor(code, kindName, field = '', reason = '') {
    super(`${kindName} (code ${code})${field || reason ? `: ${[field, reason].filter(Boolean).join(': ')}` : ''}`);
    this.code = code;
    this.kind = code & 255;
    this.kindName = kindName;
    this.position = code < 256 ? -1 : (code >> 8) - 1;
    this.field = field;
    this.reason = reason;
  }
}

/** @typedef {import('./graph-invariants.js').Graph} Graph */
/** @typedef {WebAssembly.Exports & {memory: WebAssembly.Memory,
 * rm_graphinv_wasm_args: (n: number) => number,
 * rm_graphinv_wasm_call: (n: number) => number, rm_graphinv_wasm_call_f32: (n: number) => number,
 * rm_graphinv_wasm_result_len: () => number, rm_graphinv_wasm_result_ptr: () => number,
 * rm_graphinv_wasm_detail_ptr: () => number, rm_graphinv_wasm_kind_name: (n: number) => number,
 * rm_graphinv_wasm_function_count: () => number, rm_graphinv_wasm_function_name: (n: number) => number,
 * rm_graphinv_wasm_version: () => number}} ModuleExports */

// Member, module name, argument kind, result kind. Numbers come only from the module.
const members = /** @type {const} */ ([
  ['empty', 'graph_empty', 'n', 'graph'],
  ['path', 'graph_path', 'n', 'graph'],
  ['cycle', 'graph_cycle', 'n', 'graph'],
  ['complete', 'graph_complete', 'n', 'graph'],
  ['star', 'graph_star', 'n', 'graph'],
  ['wheel', 'graph_wheel', 'n', 'graph'],
  ['hypercube', 'graph_hypercube', 'n', 'graph'],
  ['completeBipartite', 'graph_complete_bipartite', 'two', 'graph'],
  ['grid', 'graph_grid', 'two', 'graph'],
  ['petersen', 'graph_petersen', 'none', 'graph'],
  ['fromEdges', 'graph_from_edges', 'edges', 'graph'],
  ['adjacencySpectrum', 'adjacency_spectrum', 'spectrum', 'spectrum'],
  ['laplacianSpectrum', 'laplacian_spectrum', 'spectrum', 'spectrum'],
  ['signlessLaplacianSpectrum', 'signless_laplacian_spectrum', 'spectrum', 'spectrum'],
  ['normalizedLaplacianSpectrum', 'normalized_laplacian_spectrum', 'spectrum', 'spectrum'],
  ['characteristicPolynomial', 'characteristic_polynomial', 'graph', 'poly'],
  ['laplacianCharacteristicPolynomial', 'laplacian_characteristic_polynomial', 'graph', 'poly'],
  ['chromaticPolynomial', 'chromatic_polynomial', 'graph', 'poly'],
  ['matchingPolynomial', 'matching_polynomial', 'graph', 'poly'],
  ['independencePolynomial', 'independence_polynomial', 'graph', 'poly'],
  ['cliquePolynomial', 'clique_polynomial', 'graph', 'poly'],
  ['tuttePolynomial', 'tutte_polynomial', 'graph', 'tutte'],
  ['chromaticNumber', 'chromatic_number', 'graph', 'number'],
  ['independenceNumber', 'independence_number', 'graph', 'number'],
  ['cliqueNumber', 'clique_number', 'graph', 'number'],
  ['componentCount', 'component_count', 'graph', 'number'],
  ['diameter', 'diameter', 'graph', 'number'],
  ['radius', 'radius', 'graph', 'number'],
  ['girth', 'girth', 'graph', 'number'],
  ['triangleCount', 'triangle_count', 'graph', 'bigint'],
  ['wienerIndex', 'wiener_index', 'graph', 'bigint'],
  ['perfectMatchingCount', 'perfect_matching_count', 'graph', 'bigint'],
  ['spanningTreeCount', 'spanning_tree_count', 'graph', 'bigint'],
  ['labeledGraphCount', 'labeled_graph_count', 'n', 'bigint'],
  ['connectedLabeledGraphCount', 'connected_labeled_graph_count', 'n', 'bigint'],
  ['labeledTreeCount', 'labeled_tree_count', 'n', 'bigint'],
  ['unlabeledGraphCount', 'unlabeled_graph_count', 'n', 'bigint'],
  ['unlabeledTreeCount', 'unlabeled_tree_count', 'n', 'bigint'],
  ['signlessLaplacianCharacteristicPolynomial', 'signless_laplacian_characteristic_polynomial', 'graph', 'poly'],
  ['distanceCharacteristicPolynomial', 'distance_characteristic_polynomial', 'graph', 'poly'],
  ['seidelCharacteristicPolynomial', 'seidel_characteristic_polynomial', 'graph', 'poly'],
  ['walkCount', 'walk_count', 'graphInt', 'bigint'],
  ['closedWalkCount', 'closed_walk_count', 'graphInt', 'bigint'],
  ['lineGraph', 'line_graph', 'graph', 'graph'],
  ['chromaticIndex', 'chromatic_index', 'graph', 'number'],
  ['acyclicOrientationCount', 'acyclic_orientation_count', 'graph', 'bigint'],
  ['properColouringCount', 'proper_colouring_count', 'graphInt', 'bigint'],
  ['labeledRootedTreeCount', 'labeled_rooted_tree_count', 'n', 'bigint'],
  ['labeledForestCount', 'labeled_forest_count', 'n', 'bigint'],
  ['unlabeledRootedTreeCount', 'unlabeled_rooted_tree_count', 'n', 'bigint'],
  ['unlabeledConnectedGraphCount', 'unlabeled_connected_graph_count', 'n', 'bigint'],
  ['unlabeledForestCount', 'unlabeled_forest_count', 'n', 'bigint'],
  ['labeledEvenGraphCount', 'labeled_even_graph_count', 'n', 'bigint'],
  ['labeledBicolouredGraphCount', 'labeled_bicoloured_graph_count', 'n', 'bigint'],
  ['dominationPolynomial', 'domination_polynomial', 'graph', 'poly'],
  ['dominationNumber', 'domination_number', 'graph', 'number'],
  ['independentDominationNumber', 'independent_domination_number', 'graph', 'number'],
  ['vertexCoverNumber', 'vertex_cover_number', 'graph', 'number'],
  ['matchingNumber', 'matching_number', 'graph', 'number'],
  ['maximumMatching', 'maximum_matching', 'graph', 'pairs'],
  ['hosoyaIndex', 'hosoya_index', 'graph', 'bigint'],
  ['edgeCoverNumber', 'edge_cover_number', 'graph', 'number'],
  ['eccentricity', 'eccentricity', 'graphInt', 'number'],
  ['center', 'center', 'graph', 'number'],
  ['periphery', 'periphery', 'graph', 'number'],
  ['isBipartite', 'is_bipartite', 'graph', 'boolean'],
  ['oddGirth', 'odd_girth', 'graph', 'number'],
  ['hyperWienerIndex', 'hyper_wiener_index', 'graph', 'bigint'],
  ['degreeDistance', 'degree_distance', 'graph', 'bigint'],
  ['gutmanIndex', 'gutman_index', 'graph', 'bigint'],
  ['flowPolynomial', 'flow_polynomial', 'graph', 'poly'],
  ['reliabilityPolynomial', 'reliability_polynomial', 'graph', 'poly'],
]);

/** Instantiate caller-supplied bytes or a compiled module, without imports.
 * @param {BufferSource | WebAssembly.Module} source
 * @returns {Promise<import('./graph-invariants.js').GraphInvariants>}
 */
export async function load(source) {
  const instantiated = await WebAssembly.instantiate(source, {});
  const instance = instantiated instanceof WebAssembly.Instance ? instantiated : instantiated.instance;
  const exports = /** @type {ModuleExports} */ (instance.exports);
  const decoder = new TextDecoder();
  /** @param {number} address @param {number} [length] */
  function text(address, length) {
    const bytes = new Uint8Array(exports.memory.buffer, address, length);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  }
  const functionNames = Object.freeze(Array.from({ length: exports.rm_graphinv_wasm_function_count() },
    (_, i) => text(exports.rm_graphinv_wasm_function_name(i))));
  /** @param {number} code @param {boolean} [detail] @param {string} [reason] */
  function fault(code, detail = false, reason = '') {
    const kindName = text(exports.rm_graphinv_wasm_kind_name(code));
    const address = detail ? exports.rm_graphinv_wasm_detail_ptr() : 0;
    return new GraphError(code, kindName, detail ? text(address + 48, 32) : '',
      detail ? text(address + 80, 128) : reason);
  }
  /** @param {string} name @param {number[]} words @param {boolean} [single] */
  function call(name, words, single = false) {
    const number = functionNames.indexOf(name);
    if (number < 0) throw fault(KIND.BAD_CALL, false, 'unknown function name');
    if (!Array.isArray(words) || !words.every(v => Number.isInteger(v) && v >= 0 && v <= 0xffffffff)) {
      throw fault(KIND.BAD_CALL, false, 'arguments must be u32 words');
    }
    const address = exports.rm_graphinv_wasm_args(words.length);
    new Uint32Array(exports.memory.buffer, address, words.length).set(words);
    const code = single ? exports.rm_graphinv_wasm_call_f32(number) : exports.rm_graphinv_wasm_call(number);
    if (code !== KIND.OK) throw fault(code, true);
    const length = exports.rm_graphinv_wasm_result_len();
    const pointer = exports.rm_graphinv_wasm_result_ptr();
    return new BigUint64Array(exports.memory.buffer, pointer, length).slice();
  }
  /** @param {string} kind @param {unknown[]} args @returns {number[]} */
  function argumentsFor(kind, args) {
    if (kind === 'none') return [];
    if (kind === 'n') return [/** @type {number} */ (args[0])];
    if (kind === 'two') return /** @type {number[]} */ (args);
    if (kind === 'edges') {
      const edges = /** @type {[number, number][]} */ (args[1]);
      return [/** @type {number} */ (args[0]), edges.length, ...edges.flat()];
    }
    const g = /** @type {Graph} */ (args[0]);
    return [g.n, ...g.adjacency, ...(kind === 'spectrum' ? [32] : kind === 'graphInt' ? [/** @type {number} */ (args[1])] : [])];
  }
  /** @param {string} kind @param {BigUint64Array} words */
  function resultFor(kind, words) {
    if (kind === 'graph') return Object.freeze({ n: Number(words[0]), adjacency: Uint32Array.from(words.slice(1), Number) });
    if (kind === 'spectrum') return new Float64Array(words.buffer, words.byteOffset, words.length).slice();
    if (kind === 'boolean') return words[0] !== 0n;
    if (kind === 'pairs') return Array.from({ length: Number(words[0]) }, (_, i) => [Number(words[1 + 2*i]), Number(words[2 + 2*i])]);
    if (kind === 'number') return Number(words[0]);
    if (kind === 'poly') return Array.from({ length: Number(words[0]) + 1 }, (_, i) =>
      BigInt.asIntN(64, words[2 * i + 2]) * 2n ** 64n + words[2 * i + 1]);
    if (kind === 'tutte') {
      const xDegree = Number(words[0]), yDegree = Number(words[1]);
      const coefficients = Array.from({ length: xDegree + 1 }, (_, i) =>
        Array.from(words.slice(2 + i * (yDegree + 1), 2 + (i + 1) * (yDegree + 1))));
      return { xDegree, yDegree, coefficients };
    }
    return words.reduce((value, word, i) => value + (word << BigInt(64 * i)), 0n);
  }
  /** @type {Record<string, unknown>} */
  const graphs = {}, f32 = {}, f64 = {};
  /** @type {Record<string, unknown>} */
  const api = { version: text(exports.rm_graphinv_wasm_version()), exports, functionNames, call, graphs, f32, f64 };
  for (const [member, name, argument, result] of members) {
    /** @param {boolean} single */
    const method = single => (/** @type {unknown[]} */ ...args) => resultFor(result, call(name, argumentsFor(argument, args), single));
    if (functionNames.indexOf(name) < 38) (name.startsWith('graph_') ? graphs : api)[member] = method(false);
    if (!name.startsWith('graph_')) f64[name] = (/** @type {unknown[]} */ ...args) => {
      if (argument === 'n' || argument === 'graphInt') {
        const value = args[argument === 'n' ? 0 : 1];
        const field = argument === 'n' ? 'n' : name === 'eccentricity' ? 'v' : 'k';
        if (typeof value !== 'number' || !Number.isInteger(value) || value < 0 || value > 0xffffffff) {
          throw new GraphError(KIND.INVALID_INPUT, 'invalid_input', field, 'expected an integer in 0..4294967295');
        }
      }
      return method(false)(...args);
    };
    if (result === 'spectrum') f32[member] = method(true);
  }
  return /** @type {import('./graph-invariants.js').GraphInvariants} */ (/** @type {unknown} */ (api));
}
