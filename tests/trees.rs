//! Tests of the spanning tree count (seed): the replay of every fixture row with the routes O
//! and X, and the route P closed forms.

#[cfg(test)]
mod common;

use ricemath_graph_invariants::trees::spanning_tree_count;
use ricemath_graph_invariants::{Error, Graph};

#[test]
fn replay() {
    let r = common::replay_exact("spanning_tree_count", |g, _| {
        spanning_tree_count(g).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (51, 1));
}

/// Route P: `K_n` gives `n^(n-2)`, `K_{a,b}` gives `a^(b-1) b^(a-1)`, `C_n` gives `n`, a path
/// gives 1, a graph that is not connected gives 0, and `K_32` (`2^150`) gives `NoValue`.
#[test]
fn closed_forms() {
    for n in 1..=28_u32 {
        let want = u128::from(n).pow(n.saturating_sub(2));
        let g = Graph::complete(usize::try_from(n).unwrap()).unwrap();
        assert_eq!(spanning_tree_count(&g), Ok(want), "K_{n}");
    }
    for (a, b) in [(1_u32, 5_u32), (3, 4), (5, 7), (16, 16)] {
        let g = Graph::complete_bipartite(usize::try_from(a).unwrap(), usize::try_from(b).unwrap())
            .unwrap();
        let want = u128::from(a).pow(b - 1) * u128::from(b).pow(a - 1);
        assert_eq!(spanning_tree_count(&g), Ok(want));
    }
    for n in 3..=32 {
        let c = Graph::cycle(n).unwrap();
        assert_eq!(spanning_tree_count(&c), Ok(u128::try_from(n).unwrap()));
        assert_eq!(spanning_tree_count(&Graph::path(n).unwrap()), Ok(1));
    }
    let split = Graph::from_edges(4, &[[0, 1], [2, 3]]).unwrap();
    assert_eq!(spanning_tree_count(&split), Ok(0));
    let k32 = Graph::complete(32).unwrap();
    assert!(matches!(
        spanning_tree_count(&k32),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(
        spanning_tree_count(&Graph::hypercube(5).unwrap()),
        Ok(20_776_019_874_734_407_680)
    );
}

/// Route P: deletion-contraction `tau(G) = tau(G - e) + tau(G / e)` on graphs without
/// triangles (there the contraction makes no parallel edge).
#[test]
fn deletion_contraction() {
    for g in [
        Graph::petersen(),
        Graph::hypercube(3).unwrap(),
        Graph::grid(3, 4).unwrap(),
    ] {
        for [u, v] in g.edges().take(5) {
            let whole = spanning_tree_count(&g).unwrap();
            let del = spanning_tree_count(&g.without_edge(u, v)).unwrap();
            let con = spanning_tree_count(&g.contract(u, v)).unwrap();
            assert_eq!(whole, del + con, "{g:?} {u} {v}");
        }
    }
}
