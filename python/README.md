# pyrmathgraphinvariants

This package calculates exact invariants of small graphs.
It gives polynomials, spanning tree counts, graph counts, distances and spectra.
It is for Python users who work with graphs of at most 32 vertices.
Each integer result is exact. Spectra use 64-bit or 32-bit floats.

## Install

```sh
pip install pyrmathgraphinvariants
```

The package needs Python 3.11 or later.
A wheel has no runtime dependency.
The wheels cover Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).

See also [Install](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/python-install.md),
[Wheels](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/python-wheels.md) and
[Python notes](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathgraphinvariants as gi

graph = gi.petersen()
print("spanning_tree_count:", gi.spanning_tree_count(graph))
print("chromatic_number:", gi.chromatic_number(graph))
print("girth:", gi.girth(graph))
try:
    gi.diameter(gi.empty(0))
except gi.NoValueError as error:
    print("diameter(empty):", error.kind_name, error.reason)
```

The example prints this output:

```text
spanning_tree_count: 2000
chromatic_number: 3
girth: 5
diameter(empty): no_value the graph has no vertices
```

## What you can calculate

- Graph builders: `empty`, `path`, `cycle`, `complete`, `star`, `wheel`, `hypercube`, `complete_bipartite`, `grid`, `petersen` and `from_edges`.
- Spectra: the adjacency, Laplacian, signless Laplacian and normalized Laplacian spectra. Each has an `_f32` version, for example `adjacency_spectrum_f32`.
- Characteristic polynomials: `characteristic_polynomial` and `laplacian_characteristic_polynomial`.
- Colouring: `chromatic_polynomial` and `chromatic_number`.
- Tutte polynomial: `tutte_polynomial`. It accepts at most 24 edges.
- Matchings: `matching_polynomial` and `perfect_matching_count`.
- Independent sets and cliques: `independence_polynomial`, `clique_polynomial`, `independence_number` and `clique_number`.
- Counts: `spanning_tree_count`, `labeled_graph_count`, `connected_labeled_graph_count`, `labeled_tree_count`, `unlabeled_graph_count`, `unlabeled_tree_count` and `component_count`.
- Distances and cycles: `diameter`, `radius`, `wiener_index`, `girth` and `triangle_count`.

The full list of names, with their types, is in [the Python document](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/python.md).

## Errors and number types

All errors of the core are subclasses of `GraphInvariantsError`.
`InvalidInputError` is also a `ValueError`.
`NoValueError` is also an `ArithmeticError`.
`NullPointerError` means that a required C pointer is null.
`LibraryNotFoundError` is an `OSError` that you see when the ctypes layer cannot find its C library.
Python can also raise `TypeError`, `ValueError` or `OverflowError` before the core runs.

Every exact value is a Python `int`, also a 128-bit result or a signed polynomial coefficient.
Polynomials are tuples of coefficients that start with the constant term.
`Graph` and `Tutte` are frozen values.
A spectrum is a tuple of Python floats in ascending order.

## Accuracy

The validation report has 903 exact rows: 856 equal results of an exact Python reference and 47 expected errors.
Spectra have 424 rows for the two precisions.
Each spectrum row must keep the eigenvalue error within k times epsilon times max(1, the largest absolute eigenvalue).
The largest measured normalized error is 5.971, and the largest k is 64.
These numbers come from fixture measurements.
They are not error guarantees for every graph.
Read [the validation report](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/validation-report.json) for the details.

## Rust core

The package calls the Rust crate `ricemath-graph-invariants`.
The crate is on [crates.io](https://crates.io/crates/ricemath-graph-invariants).

## Licence

MIT OR Apache-2.0
