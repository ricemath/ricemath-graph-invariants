//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

#[cfg(test)]
mod common;

use ricemath_graph_invariants::{
    chromatic::*, families::*, independence::*, matching::*, metric::*, spectrum::*, *,
};

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A whole number in `low..high`.
    fn below(&mut self, low: usize, high: usize) -> usize {
        low + usize::try_from(self.next() >> 32).unwrap() % (high - low)
    }

    /// A random graph on `low..high` vertices; each edge is there with probability one half.
    fn graph(&mut self, low: usize, high: usize) -> Graph {
        let n = self.below(low, high);
        let mut edges = Vec::new();
        for u in 0..n {
            for v in u + 1..n {
                if self.next() >> 63 == 1 {
                    edges.push([u, v]);
                }
            }
        }
        Graph::from_edges(n, &edges).unwrap()
    }

    /// A random tree: each vertex joins an earlier one.
    fn tree(&mut self, low: usize, high: usize) -> Graph {
        let n = self.below(low, high);
        let edges: Vec<[usize; 2]> = (1..n).map(|v| [self.below(0, v), v]).collect();
        Graph::from_edges(n, &edges).unwrap()
    }
}

/// Runs a law with a random graph.
fn law(seed: u64, low: usize, high: usize, check: impl Fn(&Graph)) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(&random.graph(low, high));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * (1.0 + want.abs()),
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn the_complement_is_an_involution_and_the_edges_add_up() {
    law(11, 0, 12, |g| {
        let c = g.complement();
        assert_eq!(c.complement(), *g);
        let n = g.order();
        assert_eq!(g.size() + c.size(), n * n.saturating_sub(1) / 2);
    });
}

#[test]
fn independence_and_clique_numbers_swap_under_the_complement() {
    law(13, 1, 11, |g| {
        let c = g.complement();
        assert_eq!(independence_number(g), clique_number(&c));
        assert_eq!(independence_polynomial(g), clique_polynomial(&c));
    });
}

#[test]
fn the_chromatic_polynomial_counts_colourings_and_deletes_and_contracts() {
    law(17, 2, 9, |g| {
        for k in [0, 1, 2, 3, 5] {
            let p = chromatic_polynomial(g).evaluate(i128::from(k)).unwrap();
            assert_eq!(
                p,
                i128::try_from(proper_colouring_count(g, k).unwrap()).unwrap()
            );
        }
        if let Some([u, v]) = g.edges().next() {
            let lhs = chromatic_polynomial(g).evaluate(4).unwrap();
            let rhs = chromatic_polynomial(&g.without_edge(u, v))
                .evaluate(4)
                .unwrap()
                - chromatic_polynomial(&g.contract(u, v)).evaluate(4).unwrap();
            assert_eq!(lhs, rhs);
        }
    });
}

#[test]
fn the_characteristic_polynomial_is_monic_and_has_the_edge_count() {
    law(19, 2, 10, |g| {
        let n = g.order();
        let p = characteristic_polynomial(g).unwrap();
        assert_eq!(p.degree(), n);
        assert_eq!(p.coefficient(n), 1);
        assert_eq!(p.coefficient(n - 1), 0);
        assert_eq!(p.coefficient(n - 2), -i128::try_from(g.size()).unwrap());
        // The coefficient of x^(n-3) is minus twice the number of triangles.
        if n >= 3 {
            assert_eq!(p.coefficient(n - 3), -2 * i128::from(triangle_count(g)));
        }
    });
}

#[test]
fn matchings_obey_the_size_limits() {
    law(23, 1, 11, |g| {
        let n = g.order();
        assert!(2 * matching_number(g) <= n);
        let perfect = perfect_matching_count(g);
        assert_eq!(perfect > 0, 2 * matching_number(g) == n);
        if n % 2 == 1 {
            assert_eq!(perfect, 0);
        }
        // The Gallai identity: the matching number and the edge cover number add up to n.
        if let Ok(cover) = edge_cover_number(g) {
            assert_eq!(matching_number(g) + cover, n);
        }
    });
}

#[test]
fn the_radius_and_the_diameter_obey_the_order() {
    law(29, 2, 12, |g| {
        if component_count(g) == 1 {
            let (r, d) = (radius(g).unwrap(), diameter(g).unwrap());
            assert!(r <= d && d <= 2 * r);
            assert!(wiener_index(g).unwrap() >= u64::try_from(g.size()).unwrap());
        } else {
            assert!(diameter(g).is_err());
        }
    });
}

#[test]
fn the_eigenvalues_add_up_to_the_trace() {
    let mut random = Random(31);
    for _ in 0..CASES {
        let g = random.graph(1, 12);
        let mut out = [0.0_f64; MAX_VERTICES];
        let n = adjacency_spectrum(&g, &mut out).unwrap();
        close("adjacency", out[..n].iter().sum(), 0.0, 1e-10);
        let n = laplacian_spectrum(&g, &mut out).unwrap();
        close(
            "laplacian",
            out[..n].iter().sum(),
            2.0 * f64::from(u32::try_from(g.size()).unwrap()),
            1e-10,
        );
        let n = signless_laplacian_spectrum(&g, &mut out).unwrap();
        close(
            "signless",
            out[..n].iter().sum(),
            2.0 * f64::from(u32::try_from(g.size()).unwrap()),
            1e-10,
        );
    }
}

#[test]
fn the_tree_count_and_the_tutte_polynomial_agree() {
    let mut random = Random(37);
    for _ in 0..CASES {
        let t = random.tree(1, 14);
        assert_eq!(spanning_tree_count(&t).unwrap(), 1);
        let g = random.graph(2, 8);
        if component_count(&g) == 1 && g.size() <= MAX_TUTTE_EDGES {
            let tutte = tutte_polynomial(&g).unwrap().evaluate(1, 1).unwrap();
            assert_eq!(
                tutte,
                i128::try_from(spanning_tree_count(&g).unwrap()).unwrap()
            );
        }
    }
}

#[test]
fn the_counts_of_the_families_follow_their_formulas() {
    for n in 1..=10_usize {
        let pairs = u32::try_from(n * (n - 1) / 2).unwrap();
        assert_eq!(labeled_graph_count(n).unwrap(), 1_u128 << pairs);
        assert_eq!(
            labeled_tree_count(n).unwrap(),
            if n == 1 {
                1
            } else {
                (n as u128).pow(u32::try_from(n - 2).unwrap())
            }
        );
        assert!(unlabeled_graph_count(n).unwrap() <= labeled_graph_count(n).unwrap());
        assert!(connected_labeled_graph_count(n).unwrap() <= labeled_graph_count(n).unwrap());
        assert_eq!(
            spanning_tree_count(&Graph::complete(n).unwrap()).unwrap(),
            labeled_tree_count(n).unwrap()
        );
    }
}
