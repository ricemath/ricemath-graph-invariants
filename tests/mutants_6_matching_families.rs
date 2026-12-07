//! Tests for the mutants of `nu_on` (src/matching.rs) that do not change a result but
//! remove the pruning at the bound `|set| / 2`. Without the pruning the search on a
//! complete graph visits every matching, so these tests give the search a time limit.

use core::time::Duration;
use std::sync::mpsc;
use std::thread;

use ricemath_graph_invariants::Graph;
use ricemath_graph_invariants::matching::{matching_number, maximum_matching};

/// A limit far above the time of the pruned search (a few microseconds) and far below
/// the time of an unpruned search on 32 vertices (more than 31!! recursive calls).
const LIMIT: Duration = Duration::from_secs(3);

/// Runs `f` on a helper thread and returns its value, or `None` after `LIMIT`.
fn within_limit<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> Option<R> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(LIMIT).ok()
}

#[test]
fn matching_number_of_complete_graph_32_stops_at_the_bound() {
    // K_32 has a perfect matching: 16 edges (exact: 32 / 2).
    let got = within_limit(|| Graph::complete(32).map(|g| matching_number(&g)));
    assert_eq!(got, Some(Ok(16)));
}

#[test]
fn matching_number_of_complete_graph_31_stops_at_the_bound() {
    // An odd complete graph leaves one vertex free: floor(31 / 2) = 15.
    let got = within_limit(|| Graph::complete(31).map(|g| matching_number(&g)));
    assert_eq!(got, Some(Ok(15)));
}

#[test]
fn maximum_matching_of_complete_graph_32_stops_at_the_bound() {
    let got = within_limit(|| {
        let g = Graph::complete(32)?;
        let mut out = [[usize::MAX; 2]; 16];
        let size = maximum_matching(&g, &mut out)?;
        Ok::<_, ricemath_graph_invariants::Error>((size, out))
    });
    let Some(Ok((size, out))) = got else {
        panic!("maximum_matching on K_32 did not stop within {LIMIT:?}: {got:?}");
    };
    assert_eq!(size, 16);
    // The 16 pairs cover every vertex once, each pair with u < v.
    let mut seen = 0_u64;
    for [u, v] in out {
        assert!(u < v && v < 32, "pair [{u}, {v}]");
        assert_eq!(seen & (1 << u), 0);
        assert_eq!(seen & (1 << v), 0);
        seen |= (1 << u) | (1 << v);
    }
    assert_eq!(seen, (1_u64 << 32) - 1);
}

#[test]
fn small_boundary_cases_keep_their_values() {
    // Exact values: the empty graph, one vertex, one edge, and the path P_3.
    for (n, nu) in [(0, 0), (1, 0), (2, 1), (3, 1)] {
        let g = Graph::complete(n).unwrap_or_else(|e| panic!("K_{n}: {e:?}"));
        assert_eq!(matching_number(&g), nu, "K_{n}");
    }
    let p3 = Graph::path(3).unwrap_or_else(|e| panic!("P_3: {e:?}"));
    assert_eq!(matching_number(&p3), 1);
}
