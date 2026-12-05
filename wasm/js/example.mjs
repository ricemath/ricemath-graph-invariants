// Petersen graph through the wrapper; checked output in docs/wasm.md.
import { readFileSync } from 'node:fs';
import { GraphError, load } from './graph-invariants.js';

const m = await load(readFileSync(process.argv[2]));
const edges = [];
for (let i = 0; i < 5; ++i) {
  edges.push([i, (i + 1) % 5], [i, i + 5], [i + 5, 5 + (i + 2) % 5]);
}
const g = m.graphs.fromEdges(10, edges);
const precision = (value, digits) => value.toPrecision(digits)
  .replace(/(\.\d*?[1-9])0+(?=e|$)|\.0+(?=e|$)/, '$1');
console.log(`spanning_tree_count: ${m.spanningTreeCount(g)}`);
console.log(`chromatic_number: ${m.chromaticNumber(g)}`);
console.log(`chromatic_polynomial: ${m.chromaticPolynomial(g).join(' ')}`);
const trees = m.tuttePolynomial(g).coefficients.flat().reduce((sum, value) => sum + value, 0n);
console.log(`tutte_polynomial(1,1): ${trees}`);
console.log(`adjacency_spectrum: ${Array.from(m.adjacencySpectrum(g), v => precision(v, 15)).join(' ')}`);
console.log(`adjacency_spectrum_f32: ${Array.from(m.f32.adjacencySpectrum(g), v => precision(v, 6)).join(' ')}`);
console.log(`labeled_tree_count(10): ${m.labeledTreeCount(10)}`);
console.log(`labeled_graph_count(16): ${m.labeledGraphCount(16)}`);
try {
  m.diameter(m.graphs.empty(0));
  throw new Error('expected diameter(empty) to fail');
} catch (error) {
  if (!(error instanceof GraphError)) throw error;
  console.log(`diameter(empty): ${error.code} ${error.kind} ${error.kindName} ${error.reason}`);
}
