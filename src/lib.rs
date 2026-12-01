//! Graph invariants of small graphs: exact integer invariants (chromatic, Tutte, matching,
//! independence and characteristic polynomials, spanning tree counts, distance invariants,
//! counts of graph families) and floating-point spectra (`f32` and `f64`).
//!
//! A [`Graph`] is a simple undirected graph of at most [`MAX_VERTICES`] (32) vertices, stored
//! as one adjacency bitset per vertex; it is `Copy` and needs no allocation. Polynomials come
//! back as [`IntPoly`] (`i128` coefficients) and [`TuttePoly`] (`u64` coefficients); spectra
//! go into a caller slice.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`spectrum`] (the adjacency, Laplacian, signless Laplacian and
//! normalized Laplacian spectra) and [`trees`] (the spanning tree count) are written. Each
//! other function module holds the description of the functions that a row writes;
//! functions are called by their module path, for example
//! `ricemath_graph_invariants::trees::spanning_tree_count`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. The square
//! root goes through `libm`, so the spectra are the same bits on every platform; the exact
//! functions are exact.
//!
//! ```
//! use ricemath_graph_invariants::{Graph, adjacency_spectrum, spanning_tree_count};
//! let q3 = Graph::hypercube(3).unwrap();
//! assert_eq!(spanning_tree_count(&q3), Ok(384));
//! let mut ev = [0.0_f32; 8];
//! assert_eq!(adjacency_spectrum(&q3, &mut ev), Ok(8));
//! assert!((ev[0] + 3.0).abs() < 1e-5 && (ev[7] - 3.0).abs() < 1e-5);
//! ```
//! Every function module is also available through the crate root:
//!
//! ```
//! use ricemath_graph_invariants as graph;
//! let g = graph::Graph::path(3)?;
//! assert_eq!(graph::characteristic_polynomial(&g)?.degree(), 3);
//! assert_eq!(graph::chromatic_number(&g), 2);
//! assert_eq!(graph::tutte_polynomial(&g)?.evaluate(1, 1)?, 1);
//! assert_eq!(graph::perfect_matching_count(&g), 0);
//! assert_eq!(graph::independence_number(&g), 2);
//! assert_eq!(graph::labeled_tree_count(3)?, 3);
//! assert_eq!(graph::diameter(&g)?, 2);
//! # Ok::<(), graph::Error>(())
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod eigen;
mod error;
mod float;
mod graph;
mod poly;

pub mod charpoly;
pub mod chromatic;
pub mod families;
pub mod independence;
pub mod matching;
pub mod metric;
pub mod spectrum;
pub mod trees;
pub mod tutte;

pub use error::Error;
pub use float::Float;
pub use graph::{Edges, Graph, MAX_VERTICES};
pub use poly::{IntPoly, MAX_TUTTE_EDGES, TuttePoly};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use spectrum::{
    adjacency_spectrum, laplacian_spectrum, normalized_laplacian_spectrum,
    signless_laplacian_spectrum,
};
pub use trees::spanning_tree_count;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.contains('.'));
    }
}
