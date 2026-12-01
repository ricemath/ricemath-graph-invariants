# Guide index: graph invariants in Rust
This index lists every how-to page of `ricemath-graph-invariants` and maps common questions to the page that answers them.

## Pages
### Spectra and polynomials
- [Compute adjacency and Laplacian spectra](compute-graph-spectra.md): adjacency, Laplacian, signless Laplacian and normalized Laplacian eigenvalues.
- [Compute characteristic polynomials](compute-characteristic-polynomials.md): adjacency and Laplacian determinants by Faddeev-LeVerrier recursion.
- [Compute chromatic and Tutte polynomials](compute-chromatic-and-tutte-polynomials.md): proper colourings, chromatic number and the Tutte polynomial.
- [Count matchings, independent sets and cliques](count-matchings-independent-sets-and-cliques.md): polynomials, perfect matchings and largest set sizes.

### Counts
- [Count spanning trees](count-spanning-trees.md): exact counts by Kirchhoff's matrix-tree theorem.
- [Count labeled and unlabeled graphs and trees](count-graph-and-tree-families.md): graph enumeration, Polya counting and Otter's tree formula.

### Distances and cycles
- [Compute graph distances and cycles](compute-graph-distances-and-cycles.md): components, diameter, radius, Wiener index, girth and triangles.

## Which function do I need?
| Question or synonym | Function | Page |
|---|---|---|
| Eigenvalues of the adjacency matrix | `adjacency_spectrum` | [spectra](compute-graph-spectra.md) |
| Laplacian, signless Laplacian or normalized Laplacian eigenvalues | `laplacian_spectrum`, `signless_laplacian_spectrum`, `normalized_laplacian_spectrum` | [spectra](compute-graph-spectra.md) |
| Tree number, complexity, number of spanning trees, matrix-tree theorem | `spanning_tree_count` | [spanning trees](count-spanning-trees.md) |
| Characteristic polynomial, det(xI - A) | `characteristic_polynomial`, `laplacian_characteristic_polynomial` | [characteristic polynomials](compute-characteristic-polynomials.md) |
| Number of proper colourings with k colours | `chromatic_polynomial` | [chromatic and Tutte](compute-chromatic-and-tutte-polynomials.md) |
| Chromatic number, minimum colours | `chromatic_number` | [chromatic and Tutte](compute-chromatic-and-tutte-polynomials.md) |
| Tutte polynomial | `tutte_polynomial` | [chromatic and Tutte](compute-chromatic-and-tutte-polynomials.md) |
| Matching polynomial, perfect matchings | `matching_polynomial`, `perfect_matching_count` | [matchings](count-matchings-independent-sets-and-cliques.md) |
| Independent sets, independence number | `independence_polynomial`, `independence_number` | [matchings](count-matchings-independent-sets-and-cliques.md) |
| Cliques, clique number | `clique_polynomial`, `clique_number` | [matchings](count-matchings-independent-sets-and-cliques.md) |
| How many graphs on n vertices (labeled or unlabeled) | `labeled_graph_count`, `unlabeled_graph_count`, `connected_labeled_graph_count` | [families](count-graph-and-tree-families.md) |
| How many trees on n vertices, Cayley's formula, Otter's formula | `labeled_tree_count`, `unlabeled_tree_count` | [families](count-graph-and-tree-families.md) |
| Connected components | `component_count` | [distances](compute-graph-distances-and-cycles.md) |
| Diameter, radius | `diameter`, `radius` | [distances](compute-graph-distances-and-cycles.md) |
| Wiener index, sum of distances | `wiener_index` | [distances](compute-graph-distances-and-cycles.md) |
| Shortest cycle, girth | `girth` | [distances](compute-graph-distances-and-cycles.md) |
| Number of triangles | `triangle_count` | [distances](compute-graph-distances-and-cycles.md) |

## Pages still to write
None. Every task group of the README has a page.
