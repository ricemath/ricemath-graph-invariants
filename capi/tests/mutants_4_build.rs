//! C-visible walk counts and graph-validation boundaries for the build mutants.
#[cfg(test)]
mod mutants_4_build {
    use core::ffi::CStr;
    use ricemath_graph_invariants::{Graph, charpoly};
    use ricemath_graph_invariants_capi as capi;

    fn dirty_detail() -> capi::RmGraphinvErrorDetail {
        capi::RmGraphinvErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: u64::MAX,
            found: u64::MAX,
            index: u64::MAX,
            expected_value: -1.0,
            found_value: -1.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }

    fn check_detail(detail: &capi::RmGraphinvErrorDetail, code: i32, reason: &str) {
        assert_eq!(detail.code, code);
        assert_eq!(
            (detail.set, detail.expected, detail.found, detail.index),
            (0, 0, 0, 0)
        );
        assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
        assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
        let field = if code == 0 { "" } else { "g" };
        for (buffer, expected) in [
            (detail.field.as_slice(), field),
            (detail.reason.as_slice(), reason),
        ] {
            for (actual, byte) in buffer
                .iter()
                .zip(expected.bytes().chain(core::iter::repeat(0)))
            {
                assert_eq!(actual.to_ne_bytes(), [byte]);
            }
            assert_eq!(buffer.last(), Some(&0));
        }
        assert_eq!(capi::rm_graphinv_error_kind(code), code & 255);
        // SAFETY: the exported name is a static nul-terminated string for every code.
        let name = unsafe { CStr::from_ptr(capi::rm_graphinv_error_kind_name(code)) };
        assert_eq!(name, if code == 0 { c"ok" } else { c"invalid_input" });
    }

    #[test]
    fn rebuilt_walk_counts_match_core_at_empty_and_maximum_orders() {
        // Given symmetric graphs at order bounds, when C rebuilds them, then core walk counts agree.
        for n in [0, 1, 2, 31, 32] {
            let mut reference = Graph::empty(n).unwrap();
            for vertex in 1..n {
                reference = reference.with_edge(vertex, 0);
            }
            if n > 2 {
                reference = reference.with_edge(n - 1, 1);
            }
            let graph = capi::graph_of(&reference);
            for length in 0..=3 {
                let expected = charpoly::walk_count(&reference, length).unwrap();
                let mut out = capi::RmGraphinvU128 {
                    lo: u64::MAX,
                    hi: u64::MAX,
                };
                let mut detail = dirty_detail();
                // SAFETY: graph is readable; out and detail are separate writable objects.
                let code = unsafe {
                    capi::rm_graphinv_walk_count(
                        &raw const graph,
                        length,
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                assert_eq!(code, 0);
                assert_eq!(u128::from(out.lo) | (u128::from(out.hi) << 64), expected);
                check_detail(&detail, 0, "");
            }
        }
    }

    #[test]
    fn diagonal_and_one_sided_edges_fail_before_c_outputs_change() {
        // Given diagonal or one-sided bits, when C rebuilds them, then it returns the full graph error.
        for n in [1, 2, 31, 32] {
            for vertex in 0..n {
                let mut graph = capi::graph_of(&Graph::empty(n).unwrap());
                graph.adjacency[vertex] = 1 << vertex;
                let mut invalid = vec![graph];
                if vertex > 0 {
                    graph.adjacency[vertex] = 1;
                    invalid.push(graph);
                    graph.adjacency[vertex] = 0;
                    graph.adjacency[0] = 1 << vertex;
                    invalid.push(graph);
                }
                for graph in invalid {
                    let marker = capi::RmGraphinvU128 { lo: 17, hi: 19 };
                    let mut out = marker;
                    let mut detail = dirty_detail();
                    // SAFETY: graph is readable; out and detail are separate writable objects.
                    let code = unsafe {
                        capi::rm_graphinv_walk_count(
                            &raw const graph,
                            1,
                            &raw mut out,
                            &raw mut detail,
                        )
                    };
                    assert_eq!(code, 257);
                    assert_eq!(out, marker);
                    check_detail(
                        &detail,
                        257,
                        "adjacency must be symmetric, without loops and without bits at or above n",
                    );
                }
            }
        }
    }
}
