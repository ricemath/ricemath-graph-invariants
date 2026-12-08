//! C boundary evidence for the comparison in `build` (see docs/mutants/capi-9-build.md).
use core::ffi::CStr;
use core::ptr;
use ricemath_graph_invariants::{Graph, matching, metric};
use ricemath_graph_invariants_capi as capi;

fn plain(n: u32, edges: &[(usize, usize)]) -> capi::RmGraphinvGraph {
    let mut adjacency = [0_u32; 32];
    for &(u, v) in edges {
        if let Some(row) = adjacency.get_mut(u) {
            *row |= 1 << v;
        }
        if let Some(row) = adjacency.get_mut(v) {
            *row |= 1 << u;
        }
    }
    capi::RmGraphinvGraph { n, adjacency }
}

fn core_graph(n: usize, edges: &[(usize, usize)]) -> Result<Graph, Error> {
    let mut g = Graph::empty(n)?;
    for &(u, v) in edges {
        g = g.with_edge(u, v);
    }
    Ok(g)
}

fn c_triangles(g: &capi::RmGraphinvGraph) -> (i32, u64) {
    let mut out = u64::MAX;
    // SAFETY: g and out are valid, separate and aligned; detail is null.
    let code = unsafe {
        capi::rm_graphinv_triangle_count(ptr::from_ref(g), ptr::from_mut(&mut out), ptr::null_mut())
    };
    (code, out)
}

fn c_components(g: &capi::RmGraphinvGraph) -> (i32, usize) {
    let mut out = usize::MAX;
    // SAFETY: g and out are valid, separate and aligned; detail is null.
    let code = unsafe {
        capi::rm_graphinv_component_count(
            ptr::from_ref(g),
            ptr::from_mut(&mut out),
            ptr::null_mut(),
        )
    };
    (code, out)
}

fn c_matching(g: &capi::RmGraphinvGraph) -> (i32, capi::RmGraphinvPoly) {
    let mut out = capi::RmGraphinvPoly {
        degree: u32::MAX,
        coefficients: [capi::i128_of(-1); 33],
    };
    // SAFETY: g and out are valid, separate and aligned; detail is null.
    let code = unsafe {
        capi::rm_graphinv_matching_polynomial(
            ptr::from_ref(g),
            ptr::from_mut(&mut out),
            ptr::null_mut(),
        )
    };
    (code, out)
}

fn check(n: u32, edges: &[(usize, usize)]) {
    let g = plain(n, edges);
    let order = usize::try_from(n).unwrap_or(usize::MAX);
    let core = core_graph(order, edges);
    assert!(core.is_ok(), "{edges:?}");
    let Ok(core) = core else { return };
    assert_eq!(
        c_triangles(&g),
        (0, metric::triangle_count(&core)),
        "{edges:?}"
    );
    assert_eq!(
        c_components(&g),
        (0, metric::component_count(&core)),
        "{edges:?}"
    );
    let expected = capi::poly_of(&matching::matching_polynomial(&core));
    assert_eq!(c_matching(&g), (0, expected), "{edges:?}");
}

#[test]
fn every_graph_on_four_vertices_gives_core_results_through_c() {
    let pairs: Vec<(usize, usize)> = (0..4)
        .flat_map(|u| ((u + 1)..4).map(move |v| (u, v)))
        .collect();
    for mask in 0_u32..(1 << pairs.len()) {
        let edges: Vec<(usize, usize)> = pairs
            .iter()
            .enumerate()
            .filter(|(k, _)| mask & (1 << k) != 0)
            .map(|(_, &p)| p)
            .collect();
        check(4, &edges);
    }
}

#[test]
fn a_path_through_vertex_31_gives_core_results_through_c() {
    let edges: Vec<(usize, usize)> = (0..31).map(|u| (u, u + 1)).collect();
    check(32, &edges);
    check(32, &[(31, 0), (30, 31), (0, 30)]);
}

fn kind_name(code: i32) -> String {
    // SAFETY: the function returns a static nul-terminated string.
    unsafe { CStr::from_ptr(capi::rm_graphinv_error_kind_name(code)) }
        .to_string_lossy()
        .into_owned()
}

#[test]
fn one_sided_and_diagonal_bits_give_invalid_input_for_g_through_c() {
    for (u, v) in [(1_usize, 0_usize), (0, 1), (31, 30), (2, 2), (31, 31)] {
        let mut g = plain(32, &[]);
        if let Some(row) = g.adjacency.get_mut(u) {
            *row |= 1 << v;
        }
        let mut out = u64::MAX;
        let mut detail = capi::Fault::detail(&capi::fault_of(
            &ricemath_graph_invariants::Error::NoValue { reason: "x" },
            &[],
        ));
        // SAFETY: g, out and detail are valid, separate and aligned.
        let code = unsafe {
            capi::rm_graphinv_triangle_count(
                ptr::from_ref(&g),
                ptr::from_mut(&mut out),
                ptr::from_mut(&mut detail),
            )
        };
        assert_eq!(code, 257, "{u} {v}");
        assert_eq!(capi::rm_graphinv_error_kind(code), 1);
        assert_eq!(kind_name(code), "invalid_input");
        assert_eq!(detail.code, 257);
        assert_eq!(detail.set, 0);
        assert_eq!(
            detail.field.first().copied(),
            Some(core::ffi::c_char::from_ne_bytes([b'g']))
        );
        assert_eq!(detail.field.get(1).copied(), Some(0));
        assert_eq!(out, u64::MAX, "output stays untouched");
    }
}
