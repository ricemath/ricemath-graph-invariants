//! Tests for `build`, compared against the core crate.
#[cfg(test)]
mod mutants_1_build {
    use ricemath_graph_invariants::Graph;
    use ricemath_graph_invariants_capi::{
        RM_GRAPHINV_INVALID_INPUT, RmGraphinvGraph, build, fault_of, graph_of,
    };

    fn sample() -> Graph {
        Graph::empty(4)
            .unwrap()
            .with_edge(0, 1)
            .with_edge(0, 2)
            .with_edge(1, 2)
            .with_edge(2, 3)
    }

    #[test]
    fn build_round_trips_core_graph() {
        let g = sample();
        let rebuilt = build(&graph_of(&g)).unwrap();
        assert_eq!(rebuilt, g);
        assert_eq!(rebuilt.size(), 4);
    }

    #[test]
    fn build_accepts_empty_and_full_order() {
        let empty = RmGraphinvGraph {
            n: 0,
            adjacency: [0; 32],
        };
        assert_eq!(build(&empty).unwrap().order(), 0);
        let g = Graph::empty(32).unwrap().with_edge(0, 31).with_edge(30, 31);
        assert_eq!(build(&graph_of(&g)).unwrap(), g);
    }

    #[test]
    fn build_rejects_asymmetric_loop_and_outside_bits() {
        let mut a = [0_u32; 32];
        a[0] = 1 << 1;
        assert!(build(&RmGraphinvGraph { n: 2, adjacency: a }).is_err());
        let mut a = [0_u32; 32];
        a[1] = 1 << 1;
        assert!(build(&RmGraphinvGraph { n: 2, adjacency: a }).is_err());
        let mut a = [0_u32; 32];
        a[0] = 1 << 5;
        a[5] = 1;
        let e = build(&RmGraphinvGraph { n: 2, adjacency: a }).unwrap_err();
        assert_eq!(
            fault_of(&e, &["g"]).detail().code & 255,
            RM_GRAPHINV_INVALID_INPUT
        );
        assert!(
            build(&RmGraphinvGraph {
                n: 33,
                adjacency: [0; 32]
            })
            .is_err()
        );
    }
}
