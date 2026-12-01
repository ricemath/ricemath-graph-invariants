//! Distance and cycle invariants: components, diameter, radius, Wiener index, girth, triangles.
//!
//! Status: planned. Row `DISTANCE-INVARIANTS` writes this module and its test file `tests/metric.rs`, and sets
//! `status: implemented` in `spec/metric.yaml`. Nothing else is in this file yet.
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
