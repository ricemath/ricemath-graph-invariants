//! C caller evidence for the comparison in `build` (see docs/mutants/capi-11-build.md).
use ricemath_graph_invariants::{Graph, chromatic};
use ricemath_graph_invariants_capi as capi;

fn blank_detail() -> capi::RmGraphinvErrorDetail {
    capi::RmGraphinvErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 9,
        found: 9,
        index: 9,
        expected_value: 9.0,
        found_value: 9.0,
        field: [7; 32],
        reason: [7; 128],
    }
}

fn sentinel_graph() -> capi::RmGraphinvGraph {
    capi::RmGraphinvGraph {
        n: 99,
        adjacency: [u32::MAX; 32],
    }
}

fn c_line_graph(
    g: &capi::RmGraphinvGraph,
) -> (i32, capi::RmGraphinvGraph, capi::RmGraphinvErrorDetail) {
    let mut out = sentinel_graph();
    let mut detail = blank_detail();
    // SAFETY: g, out and detail are separate, aligned and valid for one value each.
    let code = unsafe { capi::rm_graphinv_line_graph(g, &raw mut out, &raw mut detail) };
    (code, out, detail)
}

/// The five-vertex graph whose upper-triangle pairs are selected by the bits of `mask`.
fn core_graph(empty: Graph, mask: u32) -> Graph {
    let mut g = empty;
    let mut bit = 0;
    for u in 0..5 {
        for v in u + 1..5 {
            if mask & (1 << bit) != 0 {
                g = g.with_edge(u, v);
            }
            bit += 1;
        }
    }
    g
}

fn bytes_until_nul(text: &[core::ffi::c_char]) -> Vec<u8> {
    text.iter()
        .map(|c| c.to_ne_bytes()[0])
        .take_while(|&b| b != 0)
        .collect()
}

#[test]
fn every_graph_on_five_vertices_gives_the_core_line_graph_through_the_c_function() {
    let empty = Graph::empty(5).expect("order 5 is valid");
    for mask in 0..1024_u32 {
        let base = core_graph(empty, mask);
        let plain = capi::graph_of(&base);
        let expected = chromatic::line_graph(&base).expect("ten edges fit");
        let (code, out, detail) = c_line_graph(&plain);
        assert_eq!(code, capi::RM_GRAPHINV_OK, "mask {mask}");
        assert_eq!(detail.code, 0, "mask {mask}");
        assert_eq!(capi::rm_graphinv_error_kind(code), capi::RM_GRAPHINV_OK);
        assert_eq!(detail.set, 0, "mask {mask}");
        assert_eq!(out, capi::graph_of(&expected), "mask {mask}");
        assert_eq!(
            usize::try_from(out.n).expect("small"),
            base.size(),
            "mask {mask}"
        );
    }
}

#[test]
fn full_order_and_one_sided_bits_at_the_bound() {
    // n exactly at the bound 32 with the last pair {30, 31}: one edge, line graph K1.
    let base = Graph::empty(32)
        .expect("order 32 is valid")
        .with_edge(30, 31);
    let (code, out, detail) = c_line_graph(&capi::graph_of(&base));
    assert_eq!((code, detail.code), (0, 0));
    let expected = chromatic::line_graph(&base).expect("one edge fits");
    assert_eq!(out, capi::graph_of(&expected));
    assert_eq!(out.n, 1);

    // A bit in the lower triangle only, and in the upper triangle only: both rejected.
    for (u, v) in [(3_usize, 1_usize), (1, 3)] {
        let mut g = capi::RmGraphinvGraph {
            n: 4,
            adjacency: [0; 32],
        };
        if let Some(row) = g.adjacency.get_mut(u) {
            *row |= 1 << v;
        }
        let (code, out, detail) = c_line_graph(&g);
        assert_eq!(code, 257, "({u}, {v})");
        assert_eq!(detail.code, 257);
        assert_eq!(
            capi::rm_graphinv_error_kind(code),
            capi::RM_GRAPHINV_INVALID_INPUT
        );
        assert_eq!(detail.set, 0);
        assert_eq!(bytes_until_nul(&detail.field), b"g");
        assert_eq!(out, sentinel_graph(), "outputs stay untouched");
    }
}
