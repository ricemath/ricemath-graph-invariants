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

use crate::error::{Error, no_value, overflow};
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
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, component_count};
/// let g = Graph::empty(3).unwrap();
/// assert_eq!(component_count(&g), 3);
/// ```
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
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, diameter};
/// let g = Graph::path(4).unwrap();
/// assert_eq!(diameter(&g).unwrap(), 3);
/// ```
///
/// # See also
///
/// [`radius`] gives the smallest eccentricity.
/// [`wiener_index`] sums distances over unordered vertex pairs.
/// [`component_count`] checks whether a nonempty graph is connected.
pub fn diameter(g: &Graph) -> Result<usize, Error> {
    distance_stats(g).map(|(_, maximum, _)| maximum)
}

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
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, radius};
/// let g = Graph::path(4).unwrap();
/// assert_eq!(radius(&g).unwrap(), 2);
/// ```
///
/// # See also
///
/// [`diameter`] gives the largest eccentricity.
/// [`wiener_index`] sums pairwise distances instead of selecting an eccentricity.
/// [`component_count`] checks whether a nonempty graph is connected.
pub fn radius(g: &Graph) -> Result<usize, Error> {
    distance_stats(g).map(|(minimum, _, _)| minimum)
}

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
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, wiener_index};
/// let g = Graph::path(3).unwrap();
/// assert_eq!(wiener_index(&g).unwrap(), 4);
/// ```
///
/// # See also
///
/// [`diameter`] gives the greatest pairwise distance.
/// [`radius`] gives the smallest eccentricity.
/// [`component_count`] checks whether a nonempty graph is connected.
pub fn wiener_index(g: &Graph) -> Result<u64, Error> {
    distance_stats(g).map(|(_, _, sum)| sum)
}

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
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, girth};
/// let g = Graph::cycle(5).unwrap();
/// assert_eq!(girth(&g).unwrap(), 5);
/// ```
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
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, triangle_count};
/// let g = Graph::complete(4).unwrap();
/// assert_eq!(triangle_count(&g), 4);
/// ```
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
