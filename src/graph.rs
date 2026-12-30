//! The graph type of the crate: a simple undirected graph of at most [`MAX_VERTICES`]
//! vertices, stored as one adjacency bitset (`u32`) per vertex.
//!
//! Design point C2 (`PLAN.md`). The vertices are `0..n`. A graph has no loops and no repeated
//! edges; the constructors check this. The type is `Copy` (132 bytes) and needs no
//! allocation. The builders of the common families (paths, cycles, complete and complete
//! bipartite graphs, stars, wheels, hypercubes, grids and the Petersen graph) use the vertex
//! numbering of their doc comments.

use crate::error::{Error, invalid};

/// The largest vertex count of a [`Graph`] (one `u32` bitset per vertex).
pub const MAX_VERTICES: usize = 32;

/// A simple undirected graph on the vertices `0..n`, `n <= MAX_VERTICES`.
///
/// Bit `v` of the bitset of vertex `u` is set when the edge `{u, v}` exists. The bitsets are
/// symmetric, bit `u` of vertex `u` is never set, and no bit at or above `n` is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Graph {
    n: usize,
    adj: [u32; MAX_VERTICES],
}

/// The low `n` bits set (`n <= 32`).
pub(crate) fn low_bits(n: usize) -> u32 {
    u32::try_from(MAX_VERTICES.saturating_sub(n))
        .ok()
        .and_then(|s| u32::MAX.checked_shr(s))
        .unwrap_or(0)
}

/// The bit of vertex `v` (0 when `v >= 32`).
pub(crate) fn bit(v: usize) -> u32 {
    u32::try_from(v)
        .ok()
        .and_then(|s| 1_u32.checked_shl(s))
        .unwrap_or(0)
}

/// The lowest vertex of a nonempty bitset (32 for the empty set).
pub(crate) fn lowest(set: u32) -> usize {
    usize::try_from(set.trailing_zeros()).unwrap_or(MAX_VERTICES)
}

impl Graph {
    /// Makes a graph with `n` vertices and no edge. Use it as a start, then add edges.
    ///
    /// The graph on `n` vertices with no edge.
    ///
    /// # Usage
    ///
    /// Start with isolated vertices before adding edges with [`Self::with_edge`].
    /// `n` counts vertices and must be in `0..=MAX_VERTICES` (at most 32).
    /// Zero gives a graph with no vertices, not a single isolated vertex.
    /// Use [`Self::from_edges`] to validate a complete edge list at once.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `n` when `n > MAX_VERTICES`.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::empty(5).unwrap();
    /// assert_eq!((g.order(), g.size()), (5, 0));
    /// ```
    ///
    /// # How it fits
    ///
    /// Call [`Self::from_edges`] to give all edges at once. Then pass the graph to any
    /// function of the crate, for example [`component_count`](crate::component_count).
    ///
    /// # See also
    ///
    /// - [`Self::from_edges`] builds from a checked edge list.
    /// - [`Self::with_edge`] adds an edge to a copy.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphempty`
    pub fn empty(n: usize) -> Result<Self, Error> {
        if n > MAX_VERTICES {
            return Err(invalid("n", "must be at most MAX_VERTICES"));
        }
        Ok(Self {
            n,
            adj: [0; MAX_VERTICES],
        })
    }

    /// Makes a graph from a list of pairs of vertices. Use it to enter your own network.
    ///
    /// The graph on `n` vertices with the given edges (each a pair of distinct vertices).
    ///
    /// # Usage
    ///
    /// Import an undirected edge list with `n` vertices in `0..=MAX_VERTICES` (at most 32).
    /// Each endpoint is a zero-based vertex label in `0..n`; isolated vertices count in `n`.
    /// List each edge once: `[u, v]` and `[v, u]` denote the same edge.
    /// Use [`Self::empty`] for no edges or [`Self::path`] for a path by vertex count.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `n` when `n > MAX_VERTICES`; `edges` when an edge has a
    /// vertex `>= n`, is a loop `[v, v]`, or repeats an earlier edge (in either order).
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::from_edges(3, &[[0, 1], [1, 2]]).unwrap();
    /// assert!(g.has_edge(2, 1) && !g.has_edge(0, 2));
    /// ```
    ///
    /// # How it fits
    ///
    /// Call [`Self::empty`] when you have no edges yet. Then pass the graph to any function
    /// of the crate, for example [`spanning_tree_count`](crate::spanning_tree_count) or
    /// [`diameter`](crate::diameter).
    ///
    /// # See also
    ///
    /// - [`Self::empty`] creates only isolated vertices.
    /// - [`Self::edges`] iterates the stored edges once each.
    /// - [`Self::with_edge`] adds one edge without returning an error.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphfrom_edges`
    pub fn from_edges(n: usize, edges: &[[usize; 2]]) -> Result<Self, Error> {
        let mut g = Self::empty(n)?;
        for &[u, v] in edges {
            if u >= n || v >= n {
                return Err(invalid("edges", "a vertex is out of range"));
            }
            if u == v {
                return Err(invalid("edges", "a loop is not allowed"));
            }
            if g.has_edge(u, v) {
                return Err(invalid("edges", "an edge is repeated"));
            }
            g.join(u, v);
        }
        Ok(g)
    }

    /// Sets the edge `{u, v}` (both vertices `< n`, `u != v`; checked by the callers).
    fn join(&mut self, u: usize, v: usize) {
        if let Some(a) = self.adj.get_mut(u) {
            *a |= bit(v);
        }
        if let Some(b) = self.adj.get_mut(v) {
            *b |= bit(u);
        }
    }

    /// The number of vertices.
    ///
    /// # Usage
    ///
    /// Read the vertex count, including isolated vertices, in `0..=MAX_VERTICES`.
    /// Vertex labels run from zero up to, but excluding, this count.
    /// Use [`Self::size`] for the edge count; it is a different quantity.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::empty(5).unwrap();
    /// assert_eq!(g.order(), 5);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::size`] counts edges.
    /// - [`Self::vertex_set`] returns the same vertices as a bitset.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graph-accessors`
    #[must_use]
    pub fn order(&self) -> usize {
        self.n
    }

    /// The number of edges.
    ///
    /// # Usage
    ///
    /// Count undirected edges, counting each pair of endpoints once.
    /// Isolated vertices contribute no edges; use [`Self::order`] to count vertices.
    /// Use [`Self::degree`] to count only edges incident to one vertex.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::from_edges(4, &[[0, 1], [1, 2]]).unwrap();
    /// assert_eq!(g.size(), 2);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::order`] counts vertices, including isolated ones.
    /// - [`Self::edges`] visits each edge instead of counting it.
    /// - [`Self::degree`] counts edges incident to one vertex.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graph-accessors`
    #[must_use]
    pub fn size(&self) -> usize {
        let twice: u32 = self.adj.iter().map(|a| a.count_ones()).sum();
        usize::try_from(twice / 2).unwrap_or(0)
    }

    /// True when the edge `{u, v}` exists (false for a vertex out of range).
    ///
    /// # Usage
    ///
    /// Test adjacency using zero-based vertex labels `u` and `v` in `0..self.order()`.
    /// Endpoint order does not matter. A loop or an out-of-range label returns `false`.
    /// Use [`Self::neighbors`] when testing several neighbours of the same vertex.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::from_edges(3, &[[0, 1]]).unwrap();
    /// assert!(g.has_edge(1, 0));
    /// assert!(!g.has_edge(0, 2));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::neighbors`] returns all adjacent vertices as a bitset.
    /// - [`Self::with_edge`] adds an edge to a copy.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graph-accessors`
    #[must_use]
    pub fn has_edge(&self, u: usize, v: usize) -> bool {
        self.neighbors(u) & bit(v) != 0
    }

    /// The neighbours of `v` as a bitset (0 for a vertex out of range).
    ///
    /// # Usage
    ///
    /// Read adjacent vertices as bits: bit `u` is set exactly when `{v, u}` is an edge.
    /// `v` is a zero-based label in `0..self.order()`; an out-of-range label returns zero.
    /// The result is a bitset, not a count. Use [`Self::degree`] for the count or
    /// [`Self::has_edge`] for a single pair. An isolated vertex also returns zero.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::from_edges(4, &[[0, 1], [0, 3]]).unwrap();
    /// assert_eq!(g.neighbors(0), (1_u32 << 1) | (1_u32 << 3));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::degree`] counts the set bits.
    /// - [`Self::has_edge`] tests one neighbour.
    /// - [`Self::vertex_set`] includes all vertices, not just neighbours.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graph-accessors`
    #[must_use]
    pub fn neighbors(&self, v: usize) -> u32 {
        self.adj.get(v).copied().unwrap_or(0)
    }

    /// The degree of `v` (0 for a vertex out of range).
    ///
    /// # Usage
    ///
    /// Count edges incident to the zero-based vertex label `v` in `0..self.order()`.
    /// An isolated vertex and an out-of-range label both return zero.
    /// Use [`Self::size`] for the whole graph or [`Self::neighbors`] for neighbour labels.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::from_edges(4, &[[0, 1], [0, 3]]).unwrap();
    /// assert_eq!(g.degree(0), 2);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::neighbors`] returns the neighbours as bits.
    /// - [`Self::size`] counts all edges once each.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graph-accessors`
    #[must_use]
    pub fn degree(&self, v: usize) -> usize {
        usize::try_from(self.neighbors(v).count_ones()).unwrap_or(0)
    }

    /// The set of all vertices `0..n` as a bitset.
    ///
    /// # Usage
    ///
    /// Obtain a mask with bit `v` set for every vertex label in `0..self.order()`.
    /// Isolated vertices are included. The empty graph returns zero; all 32 vertices
    /// give `u32::MAX`. Use [`Self::order`] for a count rather than a bitset.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::empty(3).unwrap();
    /// assert_eq!(g.vertex_set(), 0b111_u32);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::order`] returns the vertex count.
    /// - [`Self::neighbors`] selects just the neighbours of one vertex.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graph-accessors`
    #[must_use]
    pub fn vertex_set(&self) -> u32 {
        low_bits(self.n)
    }

    /// The complement: the same vertices, an edge exactly where `self` has none.
    ///
    /// # Usage
    ///
    /// Copy the graph with adjacency reversed for every pair of distinct vertices.
    /// Vertex labels and count stay the same, and no loops are introduced.
    /// Isolated vertices participate too; complementing twice restores the original.
    /// Use [`Self::without_edge`] to remove only one edge instead.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::from_edges(3, &[[0, 1]]).unwrap();
    /// let h = g.complement();
    /// assert_eq!(h.edges().collect::<Vec<_>>(), vec![[0, 2], [1, 2]]);
    /// assert_eq!(h.complement(), g);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::without_edge`] removes just one edge.
    /// - [`Self::complete`] builds a graph with every possible edge.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphcomplement`
    #[must_use]
    pub fn complement(&self) -> Self {
        let all = self.vertex_set();
        let mut adj = [0; MAX_VERTICES];
        for (v, a) in adj.iter_mut().enumerate().take(self.n) {
            *a = all & !self.neighbors(v) & !bit(v);
        }
        Self { n: self.n, adj }
    }

    /// The edges `[u, v]`, `u < v`, in increasing order of `u`, then of `v`.
    ///
    /// # Usage
    ///
    /// Iterate undirected edges once each as zero-based endpoint pairs `[u, v]`,
    /// with `0 <= u < v < self.order()`. Isolated vertices produce no items.
    /// The iterator borrows the graph; use [`Self::size`] when only a count is needed.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::from_edges(3, &[[2, 1], [1, 0]]).unwrap();
    /// assert_eq!(g.edges().collect::<Vec<_>>(), vec![[0, 1], [1, 2]]);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::from_edges`] constructs a graph from endpoint pairs.
    /// - [`Self::size`] counts edges without returning pairs.
    /// - [`Self::neighbors`] returns adjacency for one vertex.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graph-accessors`
    #[must_use]
    pub fn edges(&self) -> Edges<'_> {
        Edges {
            g: self,
            u: 0,
            rest: self.neighbors(0) & !low_bits(1),
        }
    }

    /// The graph without the edge `{u, v}` (the same graph when the edge is absent).
    ///
    /// # Usage
    ///
    /// Copy the graph and remove an edge using zero-based labels in `0..self.order()`.
    /// Endpoint order does not matter; an absent edge, equal endpoints, or an
    /// out-of-range label leaves the graph unchanged. Vertex labels and count stay fixed.
    /// Use [`Self::without_vertex`] to remove a vertex and its incident edges instead.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::from_edges(3, &[[0, 1], [1, 2]]).unwrap();
    /// let h = g.without_edge(1, 0);
    /// assert!(!h.has_edge(0, 1) && h.has_edge(1, 2));
    /// assert!(g.has_edge(0, 1));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::with_edge`] adds an edge to a copy.
    /// - [`Self::without_vertex`] also removes a vertex and renumbers higher labels.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphwithout_edge`
    #[must_use]
    pub fn without_edge(&self, u: usize, v: usize) -> Self {
        let mut g = *self;
        if let Some(a) = g.adj.get_mut(u) {
            *a &= !bit(v);
        }
        if let Some(b) = g.adj.get_mut(v) {
            *b &= !bit(u);
        }
        g
    }

    /// The graph with the edge `{u, v}` added (the same graph when `u == v` or a vertex is
    /// out of range).
    ///
    /// # Usage
    ///
    /// Copy the graph and add an edge using distinct zero-based labels in `0..self.order()`.
    /// An existing edge, equal endpoints, or an out-of-range label leaves it unchanged.
    /// This does not add vertices or report invalid labels; use [`Self::from_edges`]
    /// when an invalid edge list must return an error.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::empty(3).unwrap();
    /// let h = g.with_edge(0, 2);
    /// assert!(h.has_edge(0, 2));
    /// assert_eq!(g.size(), 0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::without_edge`] removes an edge from a copy.
    /// - [`Self::from_edges`] validates endpoints, loops, and repeated edges.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphwith_edge`
    #[must_use]
    pub fn with_edge(&self, u: usize, v: usize) -> Self {
        let mut g = *self;
        if u != v && u < self.n && v < self.n {
            g.join(u, v);
        }
        g
    }

    /// The graph with the vertex `v` removed; the vertices above `v` move down by one (the
    /// same graph when `v >= n`).
    ///
    /// # Usage
    ///
    /// Use this to delete a vertex and all its incident edges from a copy of the graph.
    /// `v` is a zero-based vertex label in `0..self.order()`; an out-of-range label is a no-op.
    /// Labels above `v` change, so do not reuse them unchanged in the result.
    /// Use [`Self::without_edge`] to remove only an edge and preserve all labels.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::path(4).unwrap().without_vertex(1);
    /// assert_eq!((g.order(), g.size()), (3, 1));
    /// assert!(g.has_edge(1, 2)); // Former vertices 2 and 3.
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::without_edge`] removes an edge without removing vertices.
    /// - [`Self::contract`] merges two vertices before removing one.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphwithout_vertex`
    #[must_use]
    pub fn without_vertex(&self, v: usize) -> Self {
        if v >= self.n {
            return *self;
        }
        let squeeze = |b: u32| {
            let high = u32::try_from(v + 1)
                .ok()
                .and_then(|s| b.checked_shr(s))
                .unwrap_or(0);
            (b & low_bits(v)) | (high << v)
        };
        let mut adj = [0; MAX_VERTICES];
        let kept = (0..self.n).filter(|&w| w != v);
        for (slot, w) in adj.iter_mut().zip(kept) {
            *slot = squeeze(self.neighbors(w));
        }
        Self { n: self.n - 1, adj }
    }

    /// The graph with the vertices `u` and `v` joined into `min(u, v)` (the edge between them
    /// disappears, parallel edges merge), then `max(u, v)` removed as in
    /// [`without_vertex`](Self::without_vertex) (the same graph when `u == v` or a vertex is
    /// out of range).
    ///
    /// # Usage
    ///
    /// Use this to merge two vertices in a copy, combining their neighbours.
    /// `u` and `v` are zero-based labels in `0..self.order()`; they need not be adjacent.
    /// Equal labels or an out-of-range label leave the graph unchanged.
    /// Labels above `max(u, v)` move down by one; loops and duplicate edges do not survive.
    /// Use [`Self::without_vertex`] when no merging is needed.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// assert_eq!(Graph::cycle(4).unwrap().contract(0, 1), Graph::complete(3).unwrap());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::without_vertex`] deletes a vertex without merging neighbours.
    /// - [`Self::without_edge`] deletes only the edge between two vertices.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphcontract`
    #[must_use]
    pub fn contract(&self, u: usize, v: usize) -> Self {
        let (a, b) = (u.min(v), u.max(v));
        if a == b || b >= self.n {
            return *self;
        }
        let mut g = *self;
        let merged = (self.neighbors(a) | self.neighbors(b)) & !bit(a) & !bit(b);
        for w in 0..self.n {
            if merged & bit(w) != 0 {
                g.join(a, w);
            }
        }
        g.without_vertex(b)
    }

    /// Builds a graph from a vertex count and an edge rule (the count is checked first).
    fn build(n: usize, mut edge: impl FnMut(usize, usize) -> bool) -> Result<Self, Error> {
        let mut g = Self::empty(n)?;
        for u in 0..n {
            for v in (u + 1)..n {
                if edge(u, v) {
                    g.join(u, v);
                }
            }
        }
        Ok(g)
    }

    /// The path `0 - 1 - ... - (n-1)`.
    ///
    /// # Usage
    ///
    /// Use this for a chain with `n` vertices, where `n` is a count in `0..=MAX_VERTICES`.
    /// Zero gives the empty graph; one gives an isolated vertex.
    /// `n` counts vertices, not edges: a nonempty path has `n - 1` edges.
    /// Use [`Self::cycle`] when the last vertex should connect back to the first.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `n` when `n > MAX_VERTICES`.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::path(4).unwrap();
    /// assert_eq!((g.order(), g.size()), (4, 3));
    /// assert!(g.has_edge(1, 2) && !g.has_edge(0, 3));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::cycle`] closes the chain into a cycle.
    /// - [`Self::grid`] builds a rectangular lattice.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphpath`
    pub fn path(n: usize) -> Result<Self, Error> {
        Self::build(n, |u, v| v == u + 1)
    }

    /// The cycle `0 - 1 - ... - (n-1) - 0`.
    ///
    /// # Usage
    ///
    /// Use this for a ring with `n` vertices and `n` edges; `n` is in `3..=MAX_VERTICES`.
    /// A simple graph cannot represent a cycle with fewer than three vertices.
    /// Use [`Self::path`] for an open chain or for counts below three.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `n` when `n < 3` or `n > MAX_VERTICES`.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::cycle(5).unwrap();
    /// assert_eq!((g.size(), g.degree(0)), (5, 2));
    /// assert!(g.has_edge(0, 4));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::path`] leaves the chain open.
    /// - [`Self::wheel`] adds a hub to a rim cycle.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphcycle`
    pub fn cycle(n: usize) -> Result<Self, Error> {
        if n < 3 {
            return Err(invalid("n", "a cycle needs at least 3 vertices"));
        }
        Self::build(n, |u, v| v == u + 1 || (u == 0 && v == n - 1))
    }

    /// The complete graph `K_n`.
    ///
    /// # Usage
    ///
    /// Use this when every pair of distinct vertices must be adjacent.
    /// `n` is a vertex count in `0..=MAX_VERTICES`; zero gives the empty graph.
    /// No vertex has a loop, even though all distinct pairs are connected.
    /// Use [`Self::complete_bipartite`] when edges must join two separate parts only.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `n` when `n > MAX_VERTICES`.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::complete(4).unwrap();
    /// assert_eq!((g.size(), g.degree(0)), (6, 3));
    /// assert!(!g.has_edge(0, 0));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::complete_bipartite`] connects only vertices in different parts.
    /// - [`Self::empty`] creates the same vertex set with no edges.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphcomplete`
    pub fn complete(n: usize) -> Result<Self, Error> {
        Self::build(n, |_, _| true)
    }

    /// The complete bipartite graph `K_{a,b}`: parts `0..a` and `a..a+b`.
    ///
    /// # Usage
    ///
    /// Use this to connect every vertex of one part to every vertex of the other.
    /// `a` and `b` count vertices in each part; their sum must be at most `MAX_VERTICES`.
    /// Either count may be zero, producing an edgeless graph on the remaining vertices.
    /// There are no edges within a part; use [`Self::complete`] if those are needed too.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `a` when `a + b > MAX_VERTICES` or the sum overflows `usize`.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::complete_bipartite(2, 3).unwrap();
    /// assert_eq!((g.order(), g.size()), (5, 6));
    /// assert!(g.has_edge(0, 2) && !g.has_edge(0, 1));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::complete`] also connects pairs within each part.
    /// - [`Self::star`] specializes to one centre and a set of leaves.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphcomplete_bipartite`
    pub fn complete_bipartite(a: usize, b: usize) -> Result<Self, Error> {
        let n = a.checked_add(b).filter(|&n| n <= MAX_VERTICES);
        let n = n.ok_or(invalid("a", "a + b must be at most MAX_VERTICES"))?;
        Self::build(n, |u, v| u < a && v >= a)
    }

    /// The star `K_{1,n-1}`: centre 0, leaves `1..n`.
    ///
    /// # Usage
    ///
    /// Use this for a centre connected to every leaf, with no edges between leaves.
    /// `n` is the total vertex count, including the centre, in `1..=MAX_VERTICES`.
    /// One gives an isolated centre; zero is invalid.
    /// Use [`Self::complete_bipartite`] when both parts may have several vertices.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `n` when `n == 0` or `n > MAX_VERTICES`.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::star(5).unwrap();
    /// assert_eq!((g.degree(0), g.degree(1), g.size()), (4, 1, 4));
    /// assert!(!g.has_edge(1, 2));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::complete_bipartite`] allows arbitrary part sizes.
    /// - [`Self::wheel`] also connects the leaves in a cycle.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphstar`
    pub fn star(n: usize) -> Result<Self, Error> {
        if n == 0 {
            return Err(invalid("n", "a star needs at least 1 vertex"));
        }
        Self::build(n, |u, _| u == 0)
    }

    /// The wheel: hub 0 and the cycle `1 - 2 - ... - (n-1) - 1`.
    ///
    /// # Usage
    ///
    /// Use this for a rim cycle with a hub adjacent to every rim vertex.
    /// `n` is the total vertex count in `4..=MAX_VERTICES`, including the hub.
    /// The rim has `n - 1` vertices, not `n`; at least three are needed for its cycle.
    /// Use [`Self::cycle`] for a rim alone or [`Self::star`] without rim edges.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `n` when `n < 4` or `n > MAX_VERTICES`.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::wheel(5).unwrap();
    /// assert_eq!((g.size(), g.degree(0), g.degree(1)), (8, 4, 3));
    /// assert!(g.has_edge(1, 4));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::cycle`] omits the hub.
    /// - [`Self::star`] omits the rim edges.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphwheel`
    pub fn wheel(n: usize) -> Result<Self, Error> {
        if n < 4 {
            return Err(invalid("n", "a wheel needs at least 4 vertices"));
        }
        Self::build(n, |u, v| u == 0 || v == u + 1 || (u == 1 && v == n - 1))
    }

    /// The hypercube `Q_d`: vertices `0..2^d`, an edge between labels that differ in one bit.
    ///
    /// # Usage
    ///
    /// Use this for the graph of binary labels of length `d`, joined by single-bit flips.
    /// `d` counts dimensions, not vertices, and is in `0..=5` so `2^d <= MAX_VERTICES`.
    /// Zero dimensions gives one isolated vertex, not an empty graph.
    /// Use [`Self::grid`] for a rectangular two-dimensional lattice instead.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `d` when `d > 5`.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::hypercube(3).unwrap();
    /// assert_eq!((g.order(), g.size(), g.degree(0)), (8, 12, 3));
    /// assert!(g.has_edge(0, 4) && !g.has_edge(0, 3));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::grid`] uses row and column neighbours rather than bit flips.
    /// - [`Self::from_edges`] accepts custom labelled connections.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphhypercube`
    pub fn hypercube(d: usize) -> Result<Self, Error> {
        if d > 5 {
            return Err(invalid("d", "must be at most 5"));
        }
        Self::build(1 << d, |u, v| (u ^ v).is_power_of_two())
    }

    /// The `r x c` grid: vertex `i c + j` for row `i`, column `j`; edges between neighbours
    /// in a row or a column.
    ///
    /// # Usage
    ///
    /// Use this for a rectangular lattice without diagonal or wraparound edges.
    /// `r` and `c` count rows and columns; their product must be at most `MAX_VERTICES`.
    /// Either count may be zero, giving the empty graph. Labels use `i * c + j`, with
    /// `i` in `0..r` and `j` in `0..c`; consecutive labels across row boundaries are not adjacent.
    /// Use [`Self::path`] for a single chain or [`Self::hypercube`] for binary-coordinate edges.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `r` when `r * c > MAX_VERTICES` or the product overflows `usize`.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::grid(2, 3).unwrap();
    /// assert_eq!((g.order(), g.size()), (6, 7));
    /// assert!(g.has_edge(0, 3) && !g.has_edge(2, 3));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::path`] builds a chain without row and column coordinates.
    /// - [`Self::hypercube`] connects labels differing in one bit.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphgrid`
    pub fn grid(r: usize, c: usize) -> Result<Self, Error> {
        let n = r.checked_mul(c).filter(|&n| n <= MAX_VERTICES);
        let n = n.ok_or(invalid("r", "r * c must be at most MAX_VERTICES"))?;
        Self::build(n, |u, v| (v == u + 1 && v % c != 0) || v == u + c)
    }

    /// The Petersen graph: outer cycle `0..5`, spokes `i - (i + 5)`, inner pentagram
    /// `(5 + i) - (5 + (i + 2) mod 5)`.
    ///
    /// # Usage
    ///
    /// Use this fixed graph for examples involving a regular graph beyond a simple cycle.
    /// It takes no input and has 10 vertices, 15 edges, and degree three at every vertex.
    /// Inner labels `5..10` form a pentagram, not a cycle in increasing label order.
    /// Use [`Self::cycle`] for a single ring with a chosen vertex count.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::Graph;
    /// let g = Graph::petersen();
    /// assert_eq!((g.order(), g.size()), (10, 15));
    /// assert!((0..g.order()).all(|v| g.degree(v) == 3));
    /// assert!(g.has_edge(5, 7) && !g.has_edge(5, 6));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::cycle`] builds a single cycle of configurable size.
    /// - [`Self::hypercube`] builds a family of regular graphs with binary labels.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/graph.md#graphpetersen`
    #[must_use]
    pub fn petersen() -> Self {
        let mut g = Self {
            n: 10,
            adj: [0; MAX_VERTICES],
        };
        for i in 0..5 {
            g.join(i, (i + 1) % 5);
            g.join(i, i + 5);
            g.join(5 + i, 5 + (i + 2) % 5);
        }
        g
    }
}

/// The iterator of [`Graph::edges`].
#[derive(Clone, Debug)]
pub struct Edges<'a> {
    g: &'a Graph,
    u: usize,
    rest: u32,
}

impl Iterator for Edges<'_> {
    type Item = [usize; 2];

    fn next(&mut self) -> Option<[usize; 2]> {
        while self.rest == 0 {
            self.u += 1;
            if self.u >= self.g.n {
                return None;
            }
            self.rest = self.g.neighbors(self.u) & !low_bits(self.u + 1);
        }
        let v = lowest(self.rest);
        self.rest &= self.rest - 1;
        Some([self.u, v])
    }
}

#[cfg(test)]
mod tests {
    use super::{Graph, MAX_VERTICES, bit, low_bits, lowest};
    use crate::error::Error;

    fn count(g: &Graph) -> usize {
        g.edges().count()
    }

    #[test]
    fn bits() {
        assert_eq!(low_bits(0), 0);
        assert_eq!(low_bits(3), 7);
        assert_eq!(low_bits(32), u32::MAX);
        assert_eq!(bit(31), 1 << 31);
        assert_eq!(bit(32), 0);
        assert_eq!(lowest(0b1000), 3);
        assert_eq!(lowest(0), 32);
    }

    #[test]
    fn constructors_check_their_inputs() {
        assert!(Graph::empty(MAX_VERTICES).is_ok());
        let e = Graph::empty(33);
        assert!(matches!(e, Err(Error::InvalidInput { name: "n", .. })));
        for edges in [&[[0, 3]][..], &[[1, 1]], &[[0, 1], [1, 0]]] {
            let e = Graph::from_edges(3, edges);
            assert!(matches!(e, Err(Error::InvalidInput { name: "edges", .. })));
        }
        assert!(Graph::cycle(2).is_err() && Graph::star(0).is_err() && Graph::wheel(3).is_err());
        assert!(Graph::hypercube(6).is_err() && Graph::grid(5, 7).is_err());
        assert!(Graph::complete_bipartite(20, 13).is_err());
    }

    #[test]
    fn families_have_their_sizes() {
        let sizes = [
            (Graph::path(6).unwrap(), 6, 5),
            (Graph::cycle(5).unwrap(), 5, 5),
            (Graph::complete(32).unwrap(), 32, 496),
            (Graph::complete_bipartite(3, 4).unwrap(), 7, 12),
            (Graph::star(6).unwrap(), 6, 5),
            (Graph::wheel(6).unwrap(), 6, 10),
            (Graph::hypercube(5).unwrap(), 32, 80),
            (Graph::grid(3, 4).unwrap(), 12, 17),
            (Graph::petersen(), 10, 15),
            (Graph::path(0).unwrap(), 0, 0),
        ];
        for (g, n, m) in sizes {
            assert_eq!((g.order(), g.size(), count(&g)), (n, m, m), "{g:?}");
            assert!((0..n).all(|v| g.neighbors(v) & bit(v) == 0));
            assert!(g.edges().all(|[u, v]| u < v && g.has_edge(v, u)));
        }
        let p = Graph::petersen();
        assert!((0..10).all(|v| p.degree(v) == 3));
        assert!(Graph::cycle(4).unwrap().has_edge(0, 3));
        assert!(Graph::wheel(5).unwrap().has_edge(1, 4));
    }

    #[test]
    fn edits() {
        let p4 = Graph::path(4).unwrap();
        assert_eq!(p4.without_edge(1, 2).size(), 2);
        assert_eq!(p4.with_edge(0, 3), Graph::cycle(4).unwrap());
        assert_eq!(p4.without_vertex(0), Graph::path(3).unwrap());
        assert_eq!(p4.without_vertex(9), p4);
        let c4 = Graph::cycle(4).unwrap();
        assert_eq!(c4.contract(0, 1), Graph::complete(3).unwrap());
        assert_eq!(
            Graph::complete(4).unwrap().contract(3, 2),
            Graph::complete(3).unwrap()
        );
        let k = Graph::complete(MAX_VERTICES).unwrap();
        assert_eq!(k.without_vertex(31), Graph::complete(31).unwrap());
        assert_eq!(k.without_vertex(0), Graph::complete(31).unwrap());
    }

    #[test]
    fn complement_and_accessors() {
        let g = Graph::from_edges(4, &[[0, 1], [2, 3]]).unwrap();
        let c = g.complement();
        assert_eq!(c.size(), 4);
        assert_eq!(c.complement(), g);
        assert_eq!(g.vertex_set(), 0b1111);
        assert_eq!(
            (g.neighbors(40), g.degree(40), g.has_edge(0, 40)),
            (0, 0, false)
        );
        let k3 = Graph::complete(3).unwrap();
        let mut e = k3.edges();
        assert_eq!((e.next(), e.next()), (Some([0, 1]), Some([0, 2])));
        assert_eq!((e.next(), e.next()), (Some([1, 2]), None));
        assert_eq!(
            Graph::complete(MAX_VERTICES).unwrap().complement().size(),
            0
        );
    }
}
