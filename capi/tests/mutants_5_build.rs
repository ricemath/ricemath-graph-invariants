//! Exhaustive small-graph reconstruction and diagonal rejection through the C ABI.
#[cfg(test)]
mod mutants_5_build {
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
        for (buffer, text) in [
            (detail.field.as_slice(), if code == 0 { "" } else { "g" }),
            (detail.reason.as_slice(), reason),
        ] {
            for (actual, expected) in buffer
                .iter()
                .zip(text.bytes().chain(core::iter::repeat(0)))
            {
                assert_eq!(actual.to_ne_bytes(), [expected]);
            }
            assert_eq!(buffer.last(), Some(&0));
        }
        assert_eq!(capi::rm_graphinv_error_kind(code), code & 255);
        // SAFETY: the export returns a static nul-terminated string for each status.
        let name = unsafe { CStr::from_ptr(capi::rm_graphinv_error_kind_name(code)) };
        assert_eq!(name, if code == 0 { c"ok" } else { c"invalid_input" });
    }

    #[test]
    fn every_simple_graph_through_order_five_rebuilds_exactly() {
        // Given all small simple graphs, when C rebuilds them, then topology and core polynomials agree.
        for n in 0_usize..=5 {
            let pairs: Vec<_> = (0..n)
                .flat_map(|u| ((u + 1)..n).map(move |v| (u, v)))
                .collect();
            for mask in 0_usize..(1 << pairs.len()) {
                let edges: Vec<_> = pairs
                    .iter()
                    .enumerate()
                    .filter_map(|(bit, &edge)| (mask & (1 << bit) != 0).then_some(edge))
                    .collect();
                let reference = Graph::from_edges(n, &edges).unwrap();
                let input = capi::RmGraphinvGraph {
                    n: u32::try_from(n).unwrap(),
                    adjacency: core::array::from_fn(|v| reference.neighbors(v)),
                };
                assert_eq!(capi::build(&input), Ok(reference));
                let expected = charpoly::characteristic_polynomial(&reference).unwrap();
                let mut out = capi::RmGraphinvPoly {
                    degree: u32::MAX,
                    coefficients: [capi::RmGraphinvI128 { lo: 17, hi: 19 }; 33],
                };
                let mut detail = dirty_detail();
                // SAFETY: input is readable; out and detail are separate writable objects.
                let code = unsafe {
                    capi::rm_graphinv_characteristic_polynomial(
                        &raw const input,
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                assert_eq!(code, 0);
                assert_eq!(usize::try_from(out.degree).unwrap(), expected.degree());
                for (k, coefficient) in out.coefficients.iter().enumerate() {
                    let mut bytes = [0; 16];
                    bytes[..8].copy_from_slice(&coefficient.lo.to_le_bytes());
                    bytes[8..].copy_from_slice(&coefficient.hi.to_le_bytes());
                    assert_eq!(i128::from_le_bytes(bytes), expected.coefficient(k));
                }
                check_detail(&detail, 0, "");
            }
        }
    }

    #[test]
    fn each_diagonal_is_rejected_before_insertion_at_every_order() {
        // Given each possible loop, when C rebuilds a graph, then it rejects g and preserves output.
        let marker = capi::RmGraphinvPoly {
            degree: u32::MAX,
            coefficients: [capi::RmGraphinvI128 { lo: 17, hi: 19 }; 33],
        };
        for n in 1..=32 {
            let reference = Graph::path(n).unwrap();
            for vertex in 0..n {
                let mut input = capi::graph_of(&reference);
                input.adjacency[vertex] |= 1 << vertex;
                let mut out = marker;
                let mut detail = dirty_detail();
                // SAFETY: input is readable; out and detail are separate writable objects.
                let code = unsafe {
                    capi::rm_graphinv_characteristic_polynomial(
                        &raw const input,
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
