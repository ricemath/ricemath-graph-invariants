//! Distance and cycle invariants: components, diameter, radius, Wiener index, girth, triangles.
//!
//! Status: implemented. Row `DISTANCE-INVARIANTS` writes this module and its test file `tests/metric.rs`, and sets
//! `status: implemented` in `spec/metric.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn component_count(g: &Graph) -> usize
//! pub fn diameter(g: &Graph) -> Result<usize, Error>
//! pub fn radius(g: &Graph) -> Result<usize, Error>
//! pub fn wiener_index(g: &Graph) -> Result<u64, Error>
//! pub fn girth(g: &Graph) -> Result<usize, Error>
//! pub fn triangle_count(g: &Graph) -> u64
//! ```
//!
//! Output: `component_count` is the number of connected components (0 for the graph with no
//! vertex). `diameter` and `radius` are the largest and the smallest eccentricity (largest
//! distance from a vertex); `wiener_index` is the sum of the distances over all unordered
//! vertex pairs; these three are `Error::NoValue` for the graph with no vertex and for a graph
//! that is not connected (one vertex gives 0). `girth` is the length of a shortest cycle,
//! `Error::NoValue` for a forest. `triangle_count` is the number of triangles.
//!
//! Method (vertex sets as `u32` bitsets, no allocation):
//!
//! ```text
//! distances from s: breadth-first search by frontiers: seen = {s}, f = {s}, d = 0;
//!     while f != 0: d += 1; f = (union of N(v) for v in f) & !seen; seen |= f
//! girth: for each edge {u, v}: 1 + the distance from u to v in g without {u, v}; the smallest
//! triangles: sum over edges {u, v} with u < v of popcount(N(u) & N(v) & (vertices above v))
//! ```

use crate::error::{Error, invalid, no_value, overflow};
use crate::graph::{Graph, MAX_VERTICES, bit, low_bits, lowest};

/// Breadth-first distances; unreachable vertices retain `usize::MAX`.
fn distances(g: &Graph, source: usize) -> [usize; MAX_VERTICES] {
    let mut out = [usize::MAX; MAX_VERTICES];
    let mut frontier = bit(source);
    let mut seen = frontier;
    let mut depth = 0;
    while frontier != 0 {
        let mut next = 0;
        while frontier != 0 {
            let v = lowest(frontier);
            frontier &= frontier - 1;
            if let Some(slot) = out.get_mut(v) {
                *slot = depth;
            }
            next |= g.neighbors(v);
        }
        frontier = next & !seen;
        seen |= frontier;
        // At most 32 layers, so the distance counter cannot overflow.
        depth += 1;
    }
    out
}

/// Tells you how many separate pieces a graph has. Use it to check that a network is in one
/// piece.
///
/// The number of connected components; zero for the graph with no vertices.
/// Accepts every graph representable by [`Graph`].
///
/// # Usage
///
/// Use this to count connected pieces, or to check connectivity before calling
/// [`diameter`]. `g` may be any simple undirected graph on 0 to 32 vertices.
/// The result counts components, not vertices: each isolated vertex forms a
/// component, and the graph with no vertices has `0` components.
///
/// # Citation
///
/// Citation status from `spec/metric.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/metric.md#component_count`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, component_count};
/// let g = Graph::empty(3).unwrap();
/// assert_eq!(component_count(&g), 3);
/// ```
///
/// # How it fits
///
/// See [connected component](https://en.wikipedia.org/wiki/Component_(graph_theory)). Call
/// it before [`diameter`], [`radius`] or [`wiener_index`], which need a graph in one piece.
/// [`laplacian_spectrum`](crate::laplacian_spectrum) has one zero for each piece.
///
/// # See also
///
/// [`diameter`] measures the largest distance in a nonempty connected graph.
/// [`radius`] measures the smallest eccentricity in such a graph.
#[must_use]
pub fn component_count(g: &Graph) -> usize {
    let mut remaining = g.vertex_set();
    let mut count = 0;
    while remaining != 0 {
        let ds = distances(g, lowest(remaining));
        for (v, &d) in ds.iter().enumerate().take(g.order()) {
            if d != usize::MAX {
                remaining &= !bit(v);
            }
        }
        count += 1;
    }
    count
}

/// Minimum and maximum eccentricities and the unordered distance sum.
fn distance_stats(g: &Graph) -> Result<(usize, usize, u64), Error> {
    if g.order() == 0 {
        return Err(no_value("the graph has no vertices"));
    }
    let mut minimum = usize::MAX;
    let mut maximum = 0;
    let mut sum = 0_u64;
    for source in 0..g.order() {
        let ds = distances(g, source);
        let mut eccentricity = 0;
        for (v, &d) in ds.iter().enumerate().take(g.order()) {
            if d == usize::MAX {
                return Err(no_value("the graph is not connected"));
            }
            eccentricity = eccentricity.max(d);
            if v > source {
                sum = sum
                    .checked_add(u64::try_from(d).map_err(|_| overflow())?)
                    .ok_or_else(overflow)?;
            }
        }
        minimum = minimum.min(eccentricity);
        maximum = maximum.max(eccentricity);
    }
    Ok((minimum, maximum, sum))
}

/// Tells you the longest of all the shortest trips between two vertices of a connected
/// graph. Use it to find the worst case for a message that crosses a network.
///
/// The largest eccentricity (maximum distance between vertices).
/// A single vertex has diameter zero.
///
/// # Usage
///
/// Use this for the greatest shortest-path distance; use [`radius`] for the
/// smallest eccentricity instead. `g` must be a connected simple undirected
/// graph on 1 to 32 vertices. Distances count edges, with every edge length `1`.
/// A single vertex gives `0`; disconnected graphs return an error.
///
/// # Errors
///
/// Returns [`Error::NoValue`] when `g` has no vertices or is disconnected.
/// The checked distance sum also returns this error on integer overflow; that
/// sum fits in `u64` for every graph within the 32-vertex limit.
///
/// # Citation
///
/// Citation status from `spec/metric.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/metric.md#diameter`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, diameter};
/// let g = Graph::path(4).unwrap();
/// assert_eq!(diameter(&g).unwrap(), 3);
/// ```
///
/// # How it fits
///
/// The method is a [breadth-first
/// search](https://en.wikipedia.org/wiki/Breadth-first_search) from each vertex. Call
/// [`radius`] for the best-placed vertex, [`wiener_index`] for the sum of all distances,
/// and [`component_count`] to check the graph is in one piece.
///
/// # See also
///
/// [`radius`] gives the smallest eccentricity.
/// [`wiener_index`] sums distances over unordered vertex pairs.
/// [`component_count`] checks whether a nonempty graph is connected.
pub fn diameter(g: &Graph) -> Result<usize, Error> {
    distance_stats(g).map(|(_, maximum, _)| maximum)
}

/// Tells you how far the best-placed vertex of a connected graph is from the vertex that is
/// farthest from it. Use it to find how well one hub can reach all points.
///
/// The smallest eccentricity (maximum distance from a chosen vertex).
/// A single vertex has radius zero.
///
/// # Usage
///
/// Use this for the smallest possible maximum distance from a chosen vertex;
/// use [`diameter`] for the largest distance anywhere. `g` must be a connected
/// simple undirected graph on 1 to 32 vertices. Distances count edges, with
/// every edge length `1`. A single vertex gives `0`; disconnected graphs return
/// an error, rather than the minimum radius among their components.
///
/// # Errors
///
/// Returns [`Error::NoValue`] when `g` has no vertices or is disconnected.
/// The checked distance sum also returns this error on integer overflow; that
/// sum fits in `u64` for every graph within the 32-vertex limit.
///
/// # Citation
///
/// Citation status from `spec/metric.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/metric.md#radius`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, radius};
/// let g = Graph::path(4).unwrap();
/// assert_eq!(radius(&g).unwrap(), 2);
/// ```
///
/// # How it fits
///
/// The method is a [breadth-first
/// search](https://en.wikipedia.org/wiki/Breadth-first_search) from each vertex. Call
/// [`diameter`] for the largest distance anywhere, and [`component_count`] to check the
/// graph is in one piece.
///
/// # See also
///
/// [`diameter`] gives the largest eccentricity.
/// [`wiener_index`] sums pairwise distances instead of selecting an eccentricity.
/// [`component_count`] checks whether a nonempty graph is connected.
pub fn radius(g: &Graph) -> Result<usize, Error> {
    distance_stats(g).map(|(minimum, _, _)| minimum)
}

/// Adds up the shortest distances of all pairs of vertices of a connected graph. Use it as
/// one number for how spread out a network is.
///
/// The sum of distances over unordered pairs of distinct vertices.
/// A single vertex has Wiener index zero.
///
/// # Usage
///
/// Use this for the total shortest-path distance over unordered vertex pairs;
/// use [`diameter`] for only the greatest distance. `g` must be a connected
/// simple undirected graph on 1 to 32 vertices. Each distance counts edges,
/// with every edge length `1`, and the sum is an exact `u64`. Each pair is
/// counted once, not in both directions. A single vertex gives `0`; an empty
/// or disconnected graph returns an error.
///
/// # Errors
///
/// Returns [`Error::NoValue`] when `g` has no vertices or is disconnected.
/// The checked distance sum also returns this error on integer overflow; that
/// sum fits in `u64` for every graph within the 32-vertex limit.
///
/// # Citation
///
/// Citation status from `spec/metric.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/metric.md#wiener_index`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, wiener_index};
/// let g = Graph::path(3).unwrap();
/// assert_eq!(wiener_index(&g).unwrap(), 4);
/// ```
///
/// # How it fits
///
/// See [Wiener index](https://en.wikipedia.org/wiki/Wiener_index). The method is a
/// [breadth-first search](https://en.wikipedia.org/wiki/Breadth-first_search) from each
/// vertex. Call [`diameter`] for only the largest distance, and [`component_count`] to
/// check the graph is in one piece.
///
/// # See also
///
/// [`diameter`] gives the greatest pairwise distance.
/// [`radius`] gives the smallest eccentricity.
/// [`component_count`] checks whether a nonempty graph is connected.
pub fn wiener_index(g: &Graph) -> Result<u64, Error> {
    distance_stats(g).map(|(_, _, sum)| sum)
}

/// Tells you the length of the shortest cycle of a graph. Use it to find the tightest loop
/// in a network.
///
/// The length of a shortest cycle, including in a disconnected graph.
/// Accepts every graph representable by [`Graph`].
///
/// # Usage
///
/// Use this for the shortest cycle length in edges; use [`triangle_count`] to
/// count cycles of length three. `g` may be any simple undirected graph on 0 to
/// 32 vertices, including disconnected graphs. A cycle in any component counts.
/// A forest, including the graph with no vertices, returns an error rather
/// than `0` or an infinite length.
///
/// # Errors
///
/// Returns [`Error::NoValue`] when `g` has no cycle (a forest), including
/// graphs with no vertices or only isolated vertices.
///
/// # Citation
///
/// Citation status from `spec/metric.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/metric.md#girth`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, girth};
/// let g = Graph::cycle(5).unwrap();
/// assert_eq!(girth(&g).unwrap(), 5);
/// ```
///
/// # How it fits
///
/// See [girth](https://en.wikipedia.org/wiki/Girth_(graph_theory)). The method is a
/// [breadth-first search](https://en.wikipedia.org/wiki/Breadth-first_search) from each
/// vertex. Call [`triangle_count`] for cycles of length 3.
///
/// # See also
///
/// [`triangle_count`] counts cycles of length three instead of finding a length.
/// [`diameter`] measures shortest paths rather than cycles.
pub fn girth(g: &Graph) -> Result<usize, Error> {
    let mut shortest = usize::MAX;
    for [u, v] in g.edges() {
        let ds = distances(&g.without_edge(u, v), u);
        if let Some(&d) = ds.get(v).filter(|&&d| d != usize::MAX) {
            // A finite path has at most 31 edges; its cycle has at most 32.
            shortest = shortest.min(d + 1);
        }
    }
    if shortest == usize::MAX {
        Err(no_value("the graph has no cycle"))
    } else {
        Ok(shortest)
    }
}

/// Tells you how many triangles a graph has. A triangle is three vertices that are all
/// joined. Use it to measure how tightly a network groups.
///
/// The number of unordered triples whose vertices are pairwise adjacent.
/// Accepts every [`Graph`]; at most 32 vertices give at most 4960 triangles.
///
/// # Usage
///
/// Use this for the exact `u64` count of triangles; use [`girth`] to find the
/// shortest cycle length instead. `g` may be any simple undirected graph on
/// 0 to 32 vertices, including disconnected graphs. Each unordered triple is
/// counted once, not once per starting vertex or direction. A graph with no
/// vertices or no triangles gives `0`.
///
/// # Citation
///
/// Citation status from `spec/metric.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/metric.md#triangle_count`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, triangle_count};
/// let g = Graph::complete(4).unwrap();
/// assert_eq!(triangle_count(&g), 4);
/// ```
///
/// # How it fits
///
/// Call [`girth`] for the shortest cycle of any length, and
/// [`clique_polynomial`](crate::clique_polynomial) for cliques of every size.
///
/// # See also
///
/// [`girth`] finds the shortest cycle length, including cycles longer than three.
/// [`clique_polynomial`](crate::clique_polynomial) counts cliques of every size.
#[must_use]
pub fn triangle_count(g: &Graph) -> u64 {
    g.edges()
        .map(|[u, v]| u64::from((g.neighbors(u) & g.neighbors(v) & !low_bits(v + 1)).count_ones()))
        .sum()
}

/// Largest distance from `v`, computed by frontier BFS.
/// # Usage
/// Use on a connected graph; costs O(n + m) time and O(n) space.
/// # Errors
/// Returns `InvalidInput` named `v` if out of range, then `NoValue` if disconnected.
/// # Citation
///
/// Citation status from `spec/metric_more.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/metric.md#eccentricity`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u32`, `bool`, `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
///     use ricemath_graph_invariants::{Graph, metric::eccentricity};
///     assert_eq!(eccentricity(&Graph::path(4).unwrap(), 1), Ok(2));
/// # See also
/// [`center`] selects vertices with minimum eccentricity.
pub fn eccentricity(g: &Graph, v: usize) -> Result<usize, Error> {
    if v >= g.order() {
        return Err(invalid("v", "must be less than the graph order"));
    }
    let ds = distances(g, v);
    let maximum = ds.into_iter().take(g.order()).max().unwrap_or(0);
    if maximum == usize::MAX {
        Err(no_value("the graph is not connected"))
    } else {
        Ok(maximum)
    }
}

/// Select the extremal eccentricity bitset; reject empty or disconnected graphs.
fn extremal_vertices(g: &Graph, minimum: bool) -> Result<u32, Error> {
    let best = if minimum { radius(g)? } else { diameter(g)? };
    let mut vertices = 0;
    for v in 0..g.order() {
        if eccentricity(g, v)? == best {
            vertices |= bit(v);
        }
    }
    Ok(vertices)
}

/// Bitset of the vertices whose eccentricity is the radius.
/// # Usage
/// Costs O(n(n + m)) time and O(n) space using frontier BFS.
/// # Errors
/// Returns `NoValue` for an empty or disconnected graph.
/// # Citation
///
/// Citation status from `spec/metric_more.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/metric.md#center`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u32`, `bool`, `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
///     use ricemath_graph_invariants::{Graph, metric::center};
///     assert_eq!(center(&Graph::path(4).unwrap()), Ok(6));
/// # See also
/// [`periphery`] selects the opposite extremum.
pub fn center(g: &Graph) -> Result<u32, Error> {
    extremal_vertices(g, true)
}

/// Bitset of the vertices whose eccentricity is the diameter.
/// # Usage
/// Costs O(n(n + m)) time and O(n) space using frontier BFS.
/// # Errors
/// Returns `NoValue` for an empty or disconnected graph.
/// # Citation
///
/// Citation status from `spec/metric_more.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/metric.md#periphery`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u32`, `bool`, `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
///     use ricemath_graph_invariants::{Graph, metric::periphery};
///     assert_eq!(periphery(&Graph::path(4).unwrap()), Ok(9));
/// # See also
/// [`center`] selects the minimum eccentricity.
pub fn periphery(g: &Graph) -> Result<u32, Error> {
    extremal_vertices(g, false)
}

/// Whether every component admits two vertex colors with no monochromatic edge.
/// # Usage
/// Includes the empty graph. Frontier BFS costs O(n(n + m)) time and O(n) space.
/// # Citation
///
/// Citation status from `spec/metric_more.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/metric.md#is_bipartite`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u32`, `bool`, `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
///     use ricemath_graph_invariants::{Graph, metric::is_bipartite};
///     assert!(is_bipartite(&Graph::path(4).unwrap()));
/// # See also
/// [`odd_girth`] finds the shortest obstruction.
#[must_use]
pub fn is_bipartite(g: &Graph) -> bool {
    odd_girth(g).is_err()
}

/// Length of the shortest odd cycle in any component.
/// # Usage
/// Minimize 2d + 1 over edges within a BFS layer from every source.
/// Costs O(n(n + m)) time and O(n) space.
/// # Errors
/// Returns `NoValue` for a bipartite graph, including the empty graph.
/// # Citation
///
/// Citation status from `spec/metric_more.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/metric.md#odd_girth`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u32`, `bool`, `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
///     use ricemath_graph_invariants::{Graph, metric::odd_girth};
///     assert_eq!(odd_girth(&Graph::cycle(5).unwrap()), Ok(5));
/// # See also
/// [`is_bipartite`] tests whether an odd cycle exists.
pub fn odd_girth(g: &Graph) -> Result<usize, Error> {
    let mut best = usize::MAX;
    for s in 0..g.order() {
        let ds = distances(g, s);
        for [u, v] in g.edges() {
            if let (Some(&a), Some(&b)) = (ds.get(u), ds.get(v)) {
                if a != usize::MAX && a == b {
                    best = best.min(2 * a + 1);
                }
            }
        }
    }
    if best == usize::MAX {
        Err(no_value("the graph has no odd cycle"))
    } else {
        Ok(best)
    }
}

/// Checked unordered pair sums, weighted by distance and optionally degrees.
fn weighted_distances(g: &Graph, kind: u8) -> Result<u64, Error> {
    if g.order() == 0 {
        return Err(no_value("the graph has no vertices"));
    }
    let mut total = 0_u64;
    for u in 0..g.order() {
        for (v, d) in distances(g, u).into_iter().enumerate().take(g.order()) {
            if d == usize::MAX {
                return Err(no_value("the graph is not connected"));
            }
            if v <= u {
                continue;
            }
            let d = u64::try_from(d).map_err(|_| overflow())?;
            let a = u64::from(g.neighbors(u).count_ones());
            let b = u64::from(g.neighbors(v).count_ones());
            let value = match kind {
                0 => d
                    .checked_mul(d)
                    .and_then(|x| x.checked_add(d))
                    .map(|x| x / 2),
                1 => a.checked_add(b).and_then(|x| x.checked_mul(d)),
                _ => a.checked_mul(b).and_then(|x| x.checked_mul(d)),
            }
            .ok_or_else(overflow)?;
            total = total.checked_add(value).ok_or_else(overflow)?;
        }
    }
    Ok(total)
}

/// Sum of (d² + d)/2 over unordered vertex pairs.
/// # Usage
/// Frontier BFS costs O(n(n + m)) time and O(n) space; a singleton gives zero.
/// # Errors
/// Returns `NoValue` for an empty or disconnected graph or checked u64 overflow.
/// # Citation
///
/// Citation status from `spec/metric_more.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/metric.md#hyper_wiener_index`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u32`, `bool`, `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
///     use ricemath_graph_invariants::{Graph, metric::hyper_wiener_index};
///     assert_eq!(hyper_wiener_index(&Graph::path(3).unwrap()), Ok(5));
/// # See also
/// [`wiener_index`] gives a related distance sum.
pub fn hyper_wiener_index(g: &Graph) -> Result<u64, Error> {
    weighted_distances(g, 0)
}

/// Sum of (deg(u) + deg(v)) d over unordered vertex pairs.
/// # Usage
/// Frontier BFS costs O(n(n + m)) time and O(n) space; a singleton gives zero.
/// # Errors
/// Returns `NoValue` for an empty or disconnected graph or checked u64 overflow.
/// # Citation
///
/// Citation status from `spec/metric_more.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/metric.md#degree_distance`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u32`, `bool`, `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
///     use ricemath_graph_invariants::{Graph, metric::degree_distance};
///     assert_eq!(degree_distance(&Graph::path(3).unwrap()), Ok(10));
/// # See also
/// [`gutman_index`] gives a related distance sum.
pub fn degree_distance(g: &Graph) -> Result<u64, Error> {
    weighted_distances(g, 1)
}

/// Sum of deg(u) deg(v) d over unordered vertex pairs.
/// # Usage
/// Frontier BFS costs O(n(n + m)) time and O(n) space; a singleton gives zero.
/// # Errors
/// Returns `NoValue` for an empty or disconnected graph or checked u64 overflow.
/// # Citation
///
/// Citation status from `spec/metric_more.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/metric.md#gutman_index`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u32`, `bool`, `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
///     use ricemath_graph_invariants::{Graph, metric::gutman_index};
///     assert_eq!(gutman_index(&Graph::path(3).unwrap()), Ok(6));
/// # See also
/// [`degree_distance`] gives a related distance sum.
pub fn gutman_index(g: &Graph) -> Result<u64, Error> {
    weighted_distances(g, 2)
}
