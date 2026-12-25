# Methods of the module graph

Each section says what the code does. A graph is a simple undirected graph of at most 32 vertices (`MAX_VERTICES`), stored as an order `n` and, for each vertex, a `u32` bit set of its neighbours. See docs/bibliography/README.md.

## Graph accessors

What they calculate: `order`, `size`, `has_edge`, `neighbors`, `degree`, `vertex_set` and `edges` read the stored graph.

Definition: `order` is `n`. `size` is the number of edges: half of the sum of the number of set bits over all neighbour sets (each edge is stored twice). `neighbors(v)` is the bit set of the neighbours of `v` (0 if `v` is out of range). `degree(v)` is the number of set bits of `neighbors(v)`. `has_edge(u, v)` tests the bit of `v` in `neighbors(u)`. `vertex_set` is the bit set of the vertices `0..n`. `edges` is an iterator over the pairs `[u, v]` with `u < v`, in order of `u` and then `v`, found by clearing the lowest set bit of the neighbours above `u`.

## Graph::empty

Definition: the graph with `n` vertices and no edge. `n` above 32 gives `Error::InvalidInput` (name `n`).

## Graph::from_edges

Definition: the graph with `n` vertices and the given edges. Steps: start from `Graph::empty(n)` and join each pair. A vertex out of range, a loop (`u == v`) or a repeated edge gives `Error::InvalidInput` (name `edges`).

## Graph::complement

Definition: the graph on the same vertices where `u != v` are joined exactly when they are not joined in `G`. Steps: for each vertex the new neighbour set is the vertex set minus the old neighbour set minus the vertex itself.

## Graph::without_edge

Definition: `G - e`, the graph with the edge `uv` removed. Steps: clear bit `v` of `u` and bit `u` of `v`. If the edge is absent, the graph is unchanged.

## Graph::with_edge

Definition: `G + e`, the graph with the edge `uv` added. Steps: set the two bits. A loop or a vertex out of range leaves the graph unchanged.

## Graph::without_vertex

Definition: `G - v`, the graph on `n - 1` vertices where the vertices above `v` move down by one number. Steps: for each kept vertex, each neighbour set is squeezed: the bits below `v` stay and the bits above `v` shift down one place. A `v` out of range leaves the graph unchanged.

## Graph::contract

Definition: `G / uv`, the graph where `u` and `v` become one vertex joined to every neighbour of either, with no loop and no parallel edge (the graph is simple). Steps: let `a = min(u, v)` and `b = max(u, v)`; join `a` to every neighbour of `a` or `b` other than `a` and `b`, then remove vertex `b` with `without_vertex`. If `a == b` or `b` is out of range, the graph is unchanged. The vertices above `b` move down one number.

## Graph::path

Definition: the path with `n` vertices: vertices `i` and `i + 1` are joined. `n` above 32 gives `Error::InvalidInput`.

## Graph::cycle

Definition: the cycle with `n` vertices: `i` and `i + 1` are joined, and `0` and `n - 1`. `n < 3` gives `Error::InvalidInput` (name `n`), and `n` above 32 too.

## Graph::complete

Definition: the graph with every pair of the `n` vertices joined.

## Graph::complete_bipartite

Definition: the graph on `a + b` vertices where the vertices `0..a` are each joined to the vertices `a..a+b` and no other pair is joined. `a + b` above 32 gives `Error::InvalidInput` (name `a`).

## Graph::star

Definition: the graph on `n` vertices where vertex 0 is joined to every other vertex. `n = 0` gives `Error::InvalidInput` (name `n`).

## Graph::wheel

Definition: the graph on `n` vertices where vertex 0 (the hub) is joined to all others, and the vertices `1..n` form a cycle (`i` and `i + 1`, and `1` and `n - 1`). `n < 4` gives `Error::InvalidInput` (name `n`).

## Graph::hypercube

Definition: the graph on `2^d` vertices (the numbers `0..2^d`) where two are joined when their binary forms differ in exactly one bit. `d` above 5 gives `Error::InvalidInput` (name `d`).

## Graph::grid

Definition: the graph on `r * c` vertices laid out in `r` rows of `c`, row by row, where a vertex is joined to the vertex to its right in the same row and to the vertex below. `r * c` above 32 gives `Error::InvalidInput` (name `r`).

## Graph::petersen

Definition: the graph on 10 vertices with the edges `i, (i+1) mod 5` and `i, i+5` for `i = 0..4`, and `5+i, 5+(i+2) mod 5` (an outer 5-cycle, five spokes and an inner 5-point star). This is the usual construction of the Petersen graph.
