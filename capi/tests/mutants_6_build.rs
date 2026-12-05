//! Boundary evidence for the equivalent build comparison mutants through the C ABI.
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

fn check_detail(detail: &capi::RmGraphinvErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!(detail.code, code);
    assert_eq!(
        (detail.set, detail.expected, detail.found, detail.index),
        (0, 0, 0, 0)
    );
    assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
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
    // SAFETY: the export returns a static nul-terminated string for every code.
    let name = unsafe { CStr::from_ptr(capi::rm_graphinv_error_kind_name(code)) };
    assert_eq!(name, if code == 0 { c"ok" } else { c"invalid_input" });
}

#[test]
fn every_single_edge_at_maximum_order_matches_core_through_c() {
    // Given every endpoint pair at order 32, when C rebuilds it, then core topology and walk counts agree.
    for u in 0..32 {
        for v in (u + 1)..32 {
            let reference = Graph::from_edges(32, &[[u, v]]).unwrap();
            let input = capi::RmGraphinvGraph {
                n: 32,
                adjacency: core::array::from_fn(|vertex| reference.neighbors(vertex)),
            };
            assert_eq!(capi::build(&input), Ok(reference));
            let expected = charpoly::walk_count(&reference, 1).unwrap();
            let mut out = capi::RmGraphinvU128 { lo: 17, hi: 19 };
            let mut detail = dirty_detail();
            // SAFETY: input is readable; out and detail are separate aligned writable objects.
            let code = unsafe {
                capi::rm_graphinv_walk_count(&raw const input, 1, &raw mut out, &raw mut detail)
            };
            assert_eq!(code, 0);
            assert_eq!(u128::from(out.hi) << 64 | u128::from(out.lo), expected);
            check_detail(&detail, 0, "", "");
        }
    }
}

#[test]
fn diagonal_and_asymmetric_bits_at_last_vertex_preserve_c_output() {
    // Given invalid bits at vertex 31, when C builds, then it rejects g before writing output.
    let reference = Graph::empty(32).unwrap();
    for (u, v) in [(31, 31), (0, 31), (31, 0)] {
        let mut input = capi::graph_of(&reference);
        *input.adjacency.get_mut(u).unwrap() |= 1 << v;
        let error = capi::build(&input).unwrap_err();
        let ricemath_graph_invariants::Error::InvalidInput { name, reason } = error else {
            panic!("expected an invalid graph");
        };
        let marker = capi::RmGraphinvU128 { lo: 17, hi: 19 };
        let mut out = marker;
        let mut detail = dirty_detail();
        // SAFETY: input is readable; out and detail are separate aligned writable objects.
        let code = unsafe {
            capi::rm_graphinv_walk_count(&raw const input, 1, &raw mut out, &raw mut detail)
        };
        assert_eq!(code, 257);
        assert_eq!(out, marker);
        check_detail(&detail, 257, name, reason);
    }
}
