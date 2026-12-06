//! Exported graph validation and undirected edge reconstruction boundaries.
#[cfg(test)]
#[path = "../../tests/common/mod.rs"]
mod common;

use core::{ffi::CStr, ptr};
use ricemath_graph_invariants::{Graph, spectrum::adjacency_spectrum};
use ricemath_graph_invariants_capi as capi;

fn dirty_detail() -> capi::RmGraphinvErrorDetail {
    capi::RmGraphinvErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 1,
        found: 2,
        index: 3,
        expected_value: 4.0,
        found_value: 5.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

fn check_detail(d: &capi::RmGraphinvErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!(
        (d.code, d.set, d.expected, d.found, d.index),
        (code, 0, 0, 0, 0)
    );
    assert_eq!(
        (d.expected_value.to_bits(), d.found_value.to_bits()),
        (0, 0)
    );
    for (buffer, text) in [(d.field.as_slice(), field), (d.reason.as_slice(), reason)] {
        let expected = text.bytes().chain(core::iter::repeat(0));
        assert!(
            buffer
                .iter()
                .zip(expected)
                .all(|(actual, byte)| actual.to_ne_bytes()[0] == byte)
        );
    }
}

fn check_spectrum(g: &Graph) {
    let input = capi::graph_of(g);
    let mut expected = [17.0_f64; 32];
    let mut actual = expected;
    let n = adjacency_spectrum(g, &mut expected).unwrap();
    let mut count = usize::MAX;
    let mut detail = dirty_detail();
    // SAFETY: graph, output, count and detail occupy separate live aligned storage.
    let code = unsafe {
        capi::rm_graphinv_adjacency_spectrum(
            &raw const input,
            actual.as_mut_ptr(),
            g.order(),
            &raw mut count,
            &raw mut detail,
        )
    };
    assert_eq!((code, count), (0, n));
    assert_eq!(actual.map(f64::to_bits), expected.map(f64::to_bits));
    check_detail(&detail, 0, "", "");
}

#[test]
fn symmetric_graphs_preserve_core_spectrum_at_order_boundaries() {
    // Given each simple graph on four vertices, when rebuilt through the C export,
    // then both halves of its adjacency yield the core spectrum bit for bit.
    let edges = [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]];
    for mask in 0_u32..64 {
        let selected: Vec<_> = edges
            .iter()
            .copied()
            .enumerate()
            .filter_map(|(i, edge)| (mask & (1 << i) != 0).then_some(edge))
            .collect();
        check_spectrum(&Graph::from_edges(4, &selected).unwrap());
    }
    for n in [0, 1, 32] {
        check_spectrum(&Graph::empty(n).unwrap());
    }
    check_spectrum(&Graph::from_edges(32, &[[0, 31], [1, 30], [30, 31]]).unwrap());
}

#[test]
fn diagonal_bits_are_rejected_before_edge_insertion() {
    // Given a diagonal bit at every possible vertex, when the C export runs,
    // then graph validation fails and leaves both outputs untouched.
    for vertex in 0..32 {
        let mut input = capi::graph_of(&Graph::empty(32).unwrap());
        input.adjacency[vertex] = 1 << vertex;
        let mut output = [17.0_f64; 32];
        let mut count = usize::MAX;
        let mut detail = dirty_detail();
        // SAFETY: all pointers address separate live storage of sufficient capacity.
        let code = unsafe {
            capi::rm_graphinv_adjacency_spectrum(
                &raw const input,
                output.as_mut_ptr(),
                32,
                &raw mut count,
                &raw mut detail,
            )
        };
        assert_eq!(code, 257);
        assert_eq!(capi::rm_graphinv_error_kind(code), 1);
        // SAFETY: the export returns a static nul-terminated string.
        assert_eq!(
            unsafe { CStr::from_ptr(capi::rm_graphinv_error_kind_name(code)) },
            c"invalid_input"
        );
        check_detail(
            &detail,
            257,
            "g",
            "adjacency must be symmetric, without loops and without bits at or above n",
        );
        assert_eq!(output.map(f64::to_bits), [17.0_f64.to_bits(); 32]);
        assert_eq!(count, usize::MAX);
    }
}

#[test]
fn error_kind_names_ignore_argument_position_for_every_kind() {
    for (kind, name) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"no_value"),
        (3, c"null_pointer"),
        (4, c"panic"),
        (5, c"unknown_error"),
        (255, c"unknown"),
    ] {
        for argument in [0, 1, 4, 127] {
            let code = kind + 256 * argument;
            assert_eq!(capi::rm_graphinv_error_kind(code), kind);
            // SAFETY: the export returns a static nul-terminated string.
            assert_eq!(
                unsafe { CStr::from_ptr(capi::rm_graphinv_error_kind_name(code)) },
                name
            );
        }
    }
    // Given a null graph, when the export runs, then it reports argument one.
    let mut output = usize::MAX;
    let mut detail = dirty_detail();
    // SAFETY: the null graph is rejected; outputs are separate live aligned values.
    let code =
        unsafe { capi::rm_graphinv_component_count(ptr::null(), &raw mut output, &raw mut detail) };
    assert_eq!(code, 259);
    check_detail(&detail, 259, "g", "the pointer is null");
    assert_eq!(output, usize::MAX);
}
