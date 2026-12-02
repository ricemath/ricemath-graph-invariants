#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};
    use ricemath_graph_invariants::spectrum::*;
    #[test]
    fn builders_and_spectra() {
        macro_rules! check {
            ($export:ident, $core:expr $(, $arg:expr)*) => {{
                let g = $core;
                let mut out = graph_of(&Graph::empty(0).unwrap());
                // SAFETY: out is writable and all scalar arguments are valid.
                assert_eq!(unsafe { $export($($arg,)* &raw mut out) }, 0);
                assert_eq!(out, graph_of(&g));
                assert_eq!(build(&out), Ok(g));
                macro_rules! spectra {
                    ($ty:ty, $export:ident, $core:ident) => {{
                        let mut actual = [17.0 as $ty; 32];
                        let mut expected = actual;
                        let mut count = 99;
                        let n = $core(&g, &mut expected).unwrap();
                        // SAFETY: all pointers refer to live, separate buffers of sufficient length.
                        assert_eq!(unsafe { $export(&raw const out, actual.as_mut_ptr(), 32, &raw mut count) }, 0);
                        assert_eq!(count, n);
                        assert_eq!(actual.map(<$ty>::to_bits), expected.map(<$ty>::to_bits));
                    }};
                }
                spectra!(f64, rm_graphinv_adjacency_spectrum, adjacency_spectrum);
                spectra!(f32, rm_graphinv_adjacency_spectrum_f32, adjacency_spectrum);
                spectra!(f64, rm_graphinv_laplacian_spectrum, laplacian_spectrum);
                spectra!(f32, rm_graphinv_laplacian_spectrum_f32, laplacian_spectrum);
                spectra!(f64, rm_graphinv_signless_laplacian_spectrum, signless_laplacian_spectrum);
                spectra!(f32, rm_graphinv_signless_laplacian_spectrum_f32, signless_laplacian_spectrum);
                spectra!(f64, rm_graphinv_normalized_laplacian_spectrum, normalized_laplacian_spectrum);
                spectra!(f32, rm_graphinv_normalized_laplacian_spectrum_f32, normalized_laplacian_spectrum);
            }};
        }
        check!(rm_graphinv_graph_empty, Graph::empty(3).unwrap(), 3);
        check!(rm_graphinv_graph_path, Graph::path(5).unwrap(), 5);
        check!(rm_graphinv_graph_cycle, Graph::cycle(5).unwrap(), 5);
        check!(rm_graphinv_graph_complete, Graph::complete(6).unwrap(), 6);
        check!(rm_graphinv_graph_star, Graph::star(6).unwrap(), 6);
        check!(rm_graphinv_graph_wheel, Graph::wheel(6).unwrap(), 6);
        check!(rm_graphinv_graph_hypercube, Graph::hypercube(3).unwrap(), 3);
        check!(rm_graphinv_graph_complete_bipartite, Graph::complete_bipartite(3, 3).unwrap(), 3, 3);
        check!(rm_graphinv_graph_grid, Graph::grid(3, 4).unwrap(), 3, 4);
        check!(rm_graphinv_graph_petersen, Graph::petersen());
        check!(rm_graphinv_graph_from_edges, Graph::path(4).unwrap(), 4, [0, 1, 1, 2, 2, 3].as_ptr(), 3);
    }
    #[test]
    fn errors_preserve_outputs() {
        let mut out = [17.0_f64; 32];
        let mut count = 99;
        let mut g = graph_of(&Graph::petersen());
        macro_rules! spectrum {
            ($g:expr, $out:expr, $len:expr, $count:expr, $code:expr) => {{
                // SAFETY: pointers are null or refer to the live local buffers.
                assert_eq!(unsafe { rm_graphinv_adjacency_spectrum($g, $out, $len, $count) }, $code);
                assert_eq!(out.map(f64::to_bits), [17.0_f64.to_bits(); 32]);
                assert_eq!(count, 99);
            }};
        }
        spectrum!(&raw const g, out.as_mut_ptr(), 3, &raw mut count, 513);
        spectrum!(ptr::null(), out.as_mut_ptr(), 32, &raw mut count, 259);
        spectrum!(&raw const g, ptr::null_mut(), 0, &raw mut count, 515);
        spectrum!(&raw const g, out.as_mut_ptr(), 32, ptr::null_mut(), 1027);
        g.n = 33;
        spectrum!(&raw const g, out.as_mut_ptr(), 32, &raw mut count, 257);
        for adjacency in [[2, 0, 0], [8, 0, 0], [1, 0, 0], [0, 0, 1]] {
            g = graph_of(&Graph::empty(2).unwrap());
            g.adjacency[..3].copy_from_slice(&adjacency);
            spectrum!(&raw const g, out.as_mut_ptr(), 32, &raw mut count, 257);
        }
        macro_rules! builder {
            ($name:ident, $code:expr $(, $arg:expr)*) => {{
                let before = g;
                // SAFETY: g is writable; input arrays, if present, live through the call.
                assert_eq!(unsafe { $name($($arg,)* &raw mut g) }, $code);
                assert_eq!(g, before);
            }};
        }
        builder!(rm_graphinv_graph_from_edges, 257, 33, [0, 1].as_ptr(), 1);
        builder!(rm_graphinv_graph_from_edges, 513, 3, [0, 1, 1, 0].as_ptr(), 2);
        builder!(rm_graphinv_graph_from_edges, 513, 3, [0, 0].as_ptr(), 1);
        builder!(rm_graphinv_graph_from_edges, 515, 0, ptr::null(), 0);
        builder!(rm_graphinv_graph_from_edges, 513, 3, [0, 1].as_ptr(), 497);
        builder!(rm_graphinv_graph_cycle, 257, 2);
        builder!(rm_graphinv_graph_complete_bipartite, 257, 20, 20);
        builder!(rm_graphinv_graph_grid, 257, 5, 7);
        builder!(rm_graphinv_graph_hypercube, 257, 6);
    }
    #[test]
    fn conversions_codes_and_layouts() {
        assert_eq!(i128_of(-1), RmGraphinvI128 { lo: u64::MAX, hi: -1 });
        assert_eq!(u128_of(1 << 64), RmGraphinvU128 { lo: 0, hi: 1 });
        let p = poly_of(&IntPoly::from_coefficients(&[0, -1, 1]).unwrap());
        assert_eq!(p.degree, 2);
        assert_eq!(p.coefficients[1], i128_of(-1));
        assert!(p.coefficients[3..].iter().all(|v| *v == i128_of(0)));
        let t = tutte_of(&TuttePoly::from_coefficients(2, 1, &[0, 1, 1, 0, 1, 0]).unwrap());
        assert_eq!((t.x_degree, t.y_degree), (2, 1));
        for (i, v) in t.coefficients.iter().enumerate() { assert_eq!(*v, u64::from([1, 25, 50].contains(&i))); }
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        let e = Error::InvalidInput { name: "x", reason: "r" };
        assert_eq!(error_code(&e, &["a", "x"]), 513);
        assert_eq!(error_code(&e, &["a"]), 1);
        for (code, name) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"null_pointer"), (4, c"panic"), (5, c"unknown_error"), (257, c"invalid_input"), (99, c"unknown")] {
            // SAFETY: the export returns a static nul-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_graphinv_error_kind_name(code)) }, name);
            assert_eq!(rm_graphinv_error_kind(code), code & 255);
        }
        // SAFETY: the export returns a static nul-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_graphinv_version()) }.to_str().unwrap(), ricemath_graph_invariants::VERSION);
        assert_eq!((size_of::<RmGraphinvGraph>(), offset_of!(RmGraphinvGraph, adjacency)), (132, 4));
        assert_eq!((size_of::<RmGraphinvI128>(), offset_of!(RmGraphinvI128, hi)), (16, 8));
        assert_eq!((size_of::<RmGraphinvU128>(), offset_of!(RmGraphinvU128, hi)), (16, 8));
        assert_eq!((size_of::<RmGraphinvPoly>(), offset_of!(RmGraphinvPoly, coefficients)), (536, 8));
        assert_eq!((size_of::<RmGraphinvTutte>(), offset_of!(RmGraphinvTutte, y_degree), offset_of!(RmGraphinvTutte, coefficients)), (5008, 4, 8));
    }
}
