//! Exported graph-build boundaries and packed status decoding against the core API.
#[cfg(test)]
mod mutants_3_build {
    use core::ffi::CStr;
    use ricemath_graph_invariants::{Graph, chromatic, metric};
    use ricemath_graph_invariants_capi as capi;

    fn dirty_detail() -> capi::RmGraphinvErrorDetail {
        capi::RmGraphinvErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [9; 32],
            reason: [9; 128],
        }
    }

    fn check_detail(detail: &capi::RmGraphinvErrorDetail, code: i32) {
        assert_eq!(detail.code, code);
        assert_eq!(
            (detail.set, detail.expected, detail.found, detail.index),
            (0, 0, 0, 0)
        );
        assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
        assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
        let expected_field = if code == 0 { 0 } else { b'g' };
        assert_eq!(
            detail.field.first().map(|v| v.to_ne_bytes()),
            Some([expected_field])
        );
        assert!(detail.field.iter().skip(1).all(|&v| v == 0));
        assert_eq!(detail.reason.last(), Some(&0));
        if code == 0 {
            assert!(detail.reason.iter().all(|&v| v == 0));
        } else {
            assert!(detail.reason.iter().any(|&v| v != 0));
        }
    }

    fn components(graph: &capi::RmGraphinvGraph, expected: Option<usize>) {
        let mut actual = usize::MAX;
        let mut detail = dirty_detail();
        // SAFETY: graph is readable; actual and detail are separate writable objects.
        let code =
            unsafe { capi::rm_graphinv_component_count(graph, &raw mut actual, &raw mut detail) };
        let expected_code = if expected.is_some() { 0 } else { 257 };
        assert_eq!(code, expected_code);
        assert_eq!(actual, expected.unwrap_or(usize::MAX));
        check_detail(&detail, code);
        assert_eq!(capi::rm_graphinv_error_kind(code), code & 255);
        // SAFETY: the export returns a static nul-terminated string for every status.
        let name = unsafe { CStr::from_ptr(capi::rm_graphinv_error_kind_name(code)) };
        assert_eq!(name, if code == 0 { c"ok" } else { c"invalid_input" });
    }

    #[test]
    fn every_edge_orientation_and_diagonal_is_validated_through_c() {
        // Given every endpoint pair, when C rebuilds it, then core counts or errors agree.
        let empty = Graph::empty(32).unwrap();
        for u in 0..32 {
            let mut diagonal = capi::graph_of(&empty);
            diagonal.adjacency[u] = 1 << u;
            components(&diagonal, None);
            for v in (u + 1)..32 {
                let reference = empty.with_edge(u, v);
                let graph = capi::graph_of(&reference);
                components(&graph, Some(metric::component_count(&reference)));
                for missing in [u, v] {
                    let mut asymmetric = graph;
                    asymmetric.adjacency[missing] = 0;
                    components(&asymmetric, None);
                }
            }
        }
    }

    #[test]
    fn line_graph_output_preserves_core_topology_at_each_order() {
        // Given varying orders, when C builds a line graph, then all output rows match core.
        for n in 0..=32 {
            let mut reference = Graph::empty(n).unwrap();
            for v in 1..n {
                reference = reference.with_edge(v - 1, v);
            }
            if n >= 4 {
                reference = reference.with_edge(0, n - 1);
            }
            let input = capi::graph_of(&reference);
            let expected = capi::graph_of(&chromatic::line_graph(&reference).unwrap());
            let mut actual = capi::RmGraphinvGraph {
                n: u32::MAX,
                adjacency: [u32::MAX; 32],
            };
            let mut detail = dirty_detail();
            // SAFETY: input, output and detail are separate live objects of the declared types.
            let code = unsafe {
                capi::rm_graphinv_line_graph(&raw const input, &raw mut actual, &raw mut detail)
            };
            assert_eq!(code, 0);
            assert_eq!(actual, expected);
            check_detail(&detail, 0);
        }
    }

    #[test]
    fn shrinking_order_rejects_previously_valid_edge_without_writing_output() {
        // Given an edge at the last vertex, when order shrinks, then C rejects its bits.
        for n in 2..=32 {
            let reference = Graph::empty(n).unwrap().with_edge(0, n - 1);
            let mut graph = capi::graph_of(&reference);
            components(&graph, Some(metric::component_count(&reference)));
            graph.n -= 1;
            components(&graph, None);
        }
    }

    #[test]
    fn signed_packed_codes_decode_every_low_byte_and_exact_name() {
        // Given every kind and signed high bits, when decoded, then only the low byte matters.
        for kind in 0..=255 {
            let expected = match kind {
                0 => c"ok",
                1 => c"invalid_input",
                2 => c"no_value",
                3 => c"null_pointer",
                4 => c"panic",
                5 => c"unknown_error",
                _ => c"unknown",
            };
            for high_bits in [0, 256, 65_280, i32::MIN, -256] {
                let code = high_bits | kind;
                assert_eq!(capi::rm_graphinv_error_kind(code), kind);
                // SAFETY: the export returns a static nul-terminated string for every status.
                let actual = unsafe { CStr::from_ptr(capi::rm_graphinv_error_kind_name(code)) };
                assert_eq!(actual, expected);
            }
        }
    }
}
