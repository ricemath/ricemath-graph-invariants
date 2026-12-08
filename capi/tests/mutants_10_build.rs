//! C caller evidence for the comparison in `build` (see docs/mutants/capi-10-build.md).
use ricemath_graph_invariants::{Graph, matching};
use ricemath_graph_invariants_capi as capi;

fn set_bit(adjacency: &mut [u32; 32], u: usize, v: usize) {
    if let Some(row) = adjacency.get_mut(u) {
        *row |= 1 << v;
    }
}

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

fn c_matching(g: &capi::RmGraphinvGraph) -> (i32, Vec<[usize; 2]>, capi::RmGraphinvErrorDetail) {
    let mut out = [[usize::MAX; 2]; 16];
    let mut count = usize::MAX;
    let mut detail = blank_detail();
    // SAFETY: g, out (16 pairs), count and detail are separate, aligned and valid.
    let code = unsafe {
        capi::rm_graphinv_maximum_matching(
            g,
            out.as_mut_ptr().cast::<usize>(),
            16,
            &raw mut count,
            &raw mut detail,
        )
    };
    if count == usize::MAX {
        assert!(
            out.iter().all(|p| *p == [usize::MAX; 2]),
            "outputs untouched"
        );
    }
    let pairs = out.get(..count.min(16)).unwrap_or(&[]).to_vec();
    (code, pairs, detail)
}

fn field_text(detail: &capi::RmGraphinvErrorDetail) -> Vec<u8> {
    detail
        .field
        .iter()
        .map(|c| c.to_ne_bytes()[0])
        .take_while(|&b| b != 0)
        .collect()
}

#[test]
fn every_graph_on_four_vertices_matches_the_core_result_through_the_c_function() {
    let pairs: Vec<(usize, usize)> = (0..4)
        .flat_map(|u| ((u + 1)..4).map(move |v| (u, v)))
        .collect();
    for mask in 0_u32..(1 << pairs.len()) {
        let mut g = capi::RmGraphinvGraph {
            n: 4,
            adjacency: [0; 32],
        };
        let mut reference = Graph::empty(4).expect("order 4 is valid");
        for (k, &(u, v)) in pairs.iter().enumerate() {
            if mask & (1 << k) != 0 {
                set_bit(&mut g.adjacency, u, v);
                set_bit(&mut g.adjacency, v, u);
                reference = reference.with_edge(u, v);
            }
        }
        let mut expected = [[0_usize; 2]; 16];
        let n = matching::maximum_matching(&reference, &mut expected).expect("core matching");
        let (code, got, detail) = c_matching(&g);
        assert_eq!(code, capi::RM_GRAPHINV_OK, "mask {mask}");
        assert_eq!(detail.code, 0, "mask {mask}");
        assert_eq!(detail.set, 0, "mask {mask}");
        assert_eq!(
            got,
            expected.get(..n).unwrap_or(&[]).to_vec(),
            "mask {mask}"
        );
    }
}

#[test]
fn diagonal_and_one_sided_bits_give_invalid_input_at_position_one() {
    for (u, v) in [(0_usize, 0_usize), (3, 3), (0, 1), (1, 0), (2, 3), (3, 2)] {
        let mut g = capi::RmGraphinvGraph {
            n: 4,
            adjacency: [0; 32],
        };
        set_bit(&mut g.adjacency, u, v);
        let (code, _, detail) = c_matching(&g);
        assert_eq!(code, 257, "{u} {v}");
        assert_eq!(
            capi::rm_graphinv_error_kind(code),
            capi::RM_GRAPHINV_INVALID_INPUT
        );
        assert_eq!(detail.code, 257, "{u} {v}");
        assert_eq!(detail.set, 0, "{u} {v}");
        assert_eq!(field_text(&detail), b"g".to_vec(), "{u} {v}");
    }
}
