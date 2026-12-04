//! C-observable graph validation boundaries for the two equivalent build mutations.
#[cfg(test)]
mod mutants_2_build {
    use core::{ffi::CStr, ptr};
    use ricemath_graph_invariants::{Graph, metric};
    use ricemath_graph_invariants_capi as capi;

    fn dirty_detail() -> capi::RmGraphinvErrorDetail {
        capi::RmGraphinvErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: 7,
            found: 7,
            index: 7,
            expected_value: 7.0,
            found_value: 7.0,
            field: [7; 32],
            reason: [7; 128],
        }
    }

    fn check_detail(d: &capi::RmGraphinvErrorDetail, code: i32, field: &[u8]) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!(d.expected_value.to_bits(), 0.0_f64.to_bits());
        assert_eq!(d.found_value.to_bits(), 0.0_f64.to_bits());
        let actual: Vec<_> = d.field.iter().map(|v| v.to_ne_bytes()[0]).collect();
        assert_eq!(&actual[..field.len()], field);
        assert!(actual[field.len()..].iter().all(|&v| v == 0));
        assert_eq!(d.reason.last(), Some(&0));
    }

    #[test]
    fn symmetric_edges_reach_c_invariants_in_either_orientation() {
        // Given valid symmetric graphs, when C rebuilds them, then core counts agree.
        for n in [0, 1, 2, 31, 32] {
            let mut reference = Graph::empty(n).unwrap();
            if n >= 2 {
                reference = reference.with_edge(n - 1, 0);
            }
            if n >= 3 {
                reference = reference.with_edge(n - 2, n - 1).with_edge(0, n - 2);
            }
            let graph = capi::graph_of(&reference);
            let mut detail = dirty_detail();
            let mut components = usize::MAX;
            let mut triangles = u64::MAX;
            // SAFETY: graph is readable; outputs and detail are separate writable objects.
            let code = unsafe {
                capi::rm_graphinv_component_count(
                    &raw const graph,
                    &raw mut components,
                    &raw mut detail,
                )
            };
            assert_eq!(code, 0);
            assert_eq!(components, metric::component_count(&reference));
            check_detail(&detail, 0, b"");
            assert!(detail.reason.iter().all(|&v| v == 0));
            // SAFETY: graph is readable and triangles is writable; null detail is permitted.
            let code = unsafe {
                capi::rm_graphinv_triangle_count(
                    &raw const graph,
                    &raw mut triangles,
                    ptr::null_mut(),
                )
            };
            assert_eq!(code, 0);
            assert_eq!(triangles, metric::triangle_count(&reference));
        }
    }

    #[test]
    fn rebuilt_topology_preserves_spectrum_bits_and_output_bounds() {
        // Given a graph with unequal degrees, when C rebuilds it, then its spectrum matches core.
        let reference = Graph::empty(32)
            .unwrap()
            .with_edge(0, 31)
            .with_edge(1, 31)
            .with_edge(1, 30)
            .with_edge(2, 30)
            .with_edge(1, 2);
        let graph = capi::graph_of(&reference);
        let mut expected = [17.0_f64; 33];
        let expected_count = ricemath_graph_invariants::adjacency_spectrum(
            &reference,
            &mut expected,
        )
        .unwrap();
        for capacity in [31, 32, 33] {
            let mut actual = [17.0_f64; 33];
            let mut count = usize::MAX;
            let mut detail = dirty_detail();
            // SAFETY: graph is readable; separate output buffers have the declared capacity.
            let code = unsafe {
                capi::rm_graphinv_adjacency_spectrum(
                    &raw const graph,
                    actual.as_mut_ptr(),
                    capacity,
                    &raw mut count,
                    &raw mut detail,
                )
            };
            if capacity < expected_count {
                assert_eq!(code, 513);
                assert_eq!(count, usize::MAX);
                assert_eq!(actual.map(f64::to_bits), [17.0_f64.to_bits(); 33]);
                check_detail(&detail, code, b"out");
            } else {
                assert_eq!(code, 0);
                assert_eq!(count, expected_count);
                assert_eq!(actual.map(f64::to_bits), expected.map(f64::to_bits));
                check_detail(&detail, code, b"");
            }
        }
    }

    #[test]
    fn diagonal_bits_are_rejected_before_edge_insertion() {
        // Given a diagonal bit at every valid vertex, when called, then C rejects it.
        for vertex in 0..32 {
            let mut graph = capi::graph_of(&Graph::empty(32).unwrap());
            graph.adjacency[vertex] = 1 << vertex;
            let mut out = usize::MAX;
            let mut detail = dirty_detail();
            // SAFETY: all three arguments refer to separate live objects of the right type.
            let code = unsafe {
                capi::rm_graphinv_component_count(&raw const graph, &raw mut out, &raw mut detail)
            };
            assert_eq!(code, 257);
            assert_eq!(capi::rm_graphinv_error_kind(code), 1);
            assert_eq!(out, usize::MAX);
            check_detail(&detail, 257, b"g");
            assert!(detail.reason.iter().any(|&v| v != 0));
        }
    }

    #[test]
    fn asymmetric_and_outside_bits_leave_c_output_untouched() {
        // Given invalid representations, when rebuilt, then C returns the graph error.
        let mut asymmetric = capi::graph_of(&Graph::empty(32).unwrap());
        asymmetric.adjacency[31] = 1;
        let mut outside = capi::graph_of(&Graph::empty(31).unwrap());
        outside.adjacency[0] = 1 << 31;
        outside.adjacency[31] = 1;
        let mut too_large = capi::graph_of(&Graph::empty(32).unwrap());
        too_large.n = 33;
        for graph in [asymmetric, outside, too_large] {
            let mut out = usize::MAX;
            let mut detail = dirty_detail();
            // SAFETY: graph is readable and out/detail are separate writable objects.
            let code = unsafe {
                capi::rm_graphinv_component_count(&raw const graph, &raw mut out, &raw mut detail)
            };
            assert_eq!(code, 257);
            assert_eq!(out, usize::MAX);
            check_detail(&detail, code, b"g");
        }
    }

    #[test]
    fn exported_kind_and_name_match_every_documented_kind() {
        // Given packed status codes, when decoded, then their exact low-byte names agree.
        for (kind, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (255, c"unknown"),
        ] {
            for position in [0, 1, 2, 127] {
                let code = kind + 256 * position;
                assert_eq!(capi::rm_graphinv_error_kind(code), kind);
                // SAFETY: the export returns a static nul-terminated string for any code.
                let actual = unsafe { CStr::from_ptr(capi::rm_graphinv_error_kind_name(code)) };
                assert_eq!(actual, name);
            }
        }
    }
}
