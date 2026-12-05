"""Petersen graph through ctypes; checked output in docs/python.md."""

import sys

import ricemath_graph_invariants as gi

edges = [
    edge for i in range(5) for edge in ((i, (i + 1) % 5), (i, i + 5), (i + 5, 5 + (i + 2) % 5))
]
graph = gi.from_edges(10, edges)
sys.stdout.write(f"spanning_tree_count: {gi.spanning_tree_count(graph)}\n")
sys.stdout.write(f"chromatic_number: {gi.chromatic_number(graph)}\n")
sys.stdout.write(
    "chromatic_polynomial: " + " ".join(map(str, gi.chromatic_polynomial(graph))) + "\n"
)
tutte = gi.tutte_polynomial(graph)
sys.stdout.write(f"tutte_polynomial(1,1): {sum(map(sum, tutte.coefficients))}\n")
sys.stdout.write(
    "adjacency_spectrum: " + " ".join(f"{v:.15g}" for v in gi.adjacency_spectrum(graph)) + "\n"
)
sys.stdout.write(
    "adjacency_spectrum_f32: "
    + " ".join(f"{v:.6g}" for v in gi.adjacency_spectrum_f32(graph))
    + "\n"
)
sys.stdout.write(f"labeled_tree_count(10): {gi.labeled_tree_count(10)}\n")
try:
    gi.diameter(gi.empty(0))
except gi.NoValueError as error:
    sys.stdout.write(
        f"diameter(empty): {error.code} {error.kind} {error.kind_name} {error.reason}\n"
    )
