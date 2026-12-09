//! Kills the pruning mutant of `nu_on` in `src/matching.rs`
//! (see `docs/mutants/12-families-eigen.md`).

use core::time::Duration;
use std::sync::mpsc;
use std::thread;

use ricemath_graph_invariants::Graph;
use ricemath_graph_invariants::matching::matching_number;

/// `K_29` on vertices 1 to 29, and the edge from vertex 0 to vertex 30 (31 vertices).
///
/// Vertex 0 with vertex 30, then 14 pairs of the clique, reach the bound `31 / 2 = 15`, so the
/// search may stop there. A search that goes on to leave vertex 0 out has a set of 30 vertices
/// whose bound of 15 cannot be reached (vertex 30 is then isolated), and must try the
/// matchings of `K_29` one by one, which does not end in any practical time.
#[test]
fn matching_number_stops_when_the_bound_is_reached() {
    let mut edges = vec![[0, 30]];
    for u in 1..30 {
        for v in (u + 1)..30 {
            edges.push([u, v]);
        }
    }
    let g = Graph::from_edges(31, &edges).unwrap();
    let (send, receive) = mpsc::channel();
    thread::spawn(move || send.send(matching_number(&g)));
    // The pruned search makes a few dozen calls; the limit only separates that from a
    // search that cannot finish.
    assert_eq!(receive.recv_timeout(Duration::from_secs(4)), Ok(15));
}
