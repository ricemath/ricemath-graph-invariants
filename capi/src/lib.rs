//! Stateless C interface. Status is kind + 256 * (argument position + 1).
//! Kinds: 0 success, 1 invalid input, 2 no value, 3 null pointer, 4 panic, 5 unknown error.
//! Errors leave all outputs untouched; success writes each output once.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_graph_invariants::{Error, Graph, IntPoly, TuttePoly};
// The core functions return errors and do not panic; a static library is the last Rust
// artifact of a firmware image, so it must hold the handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
macro_rules! constants {
    ($($name:ident = $v:expr; $doc:literal;)*) => { $(#[doc = $doc] pub const $name: i32 = $v;)* };
}
constants! {
    RM_GRAPHINV_OK = 0; "Success.";
    RM_GRAPHINV_INVALID_INPUT = 1; "Error::InvalidInput.";
    RM_GRAPHINV_NO_VALUE = 2; "Error::NoValue.";
    RM_GRAPHINV_NULL_POINTER = 3; "A pointer argument is null, even if its length is zero.";
    RM_GRAPHINV_PANIC = 4; "A caught Rust panic.";
    RM_GRAPHINV_UNKNOWN_ERROR = 5; "An error variant unknown to this version.";
    RM_GRAPHINV_MAX_VERTICES = 32; "Maximum graph order.";
    RM_GRAPHINV_POLY_LEN = 33; "Polynomial coefficient capacity.";
    RM_GRAPHINV_MAX_TUTTE_EDGES = 24; "Maximum Tutte edge count.";
    RM_GRAPHINV_TUTTE_LEN = 25; "Tutte coefficient capacity per variable.";
}
macro_rules! record {
    ($name:ident, $doc:literal, $($field:ident: $ty:ty => $desc:literal),* $(,)?) => {
        #[doc = $doc] #[repr(C)] #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $name { $(#[doc = $desc] pub $field: $ty),* }
    };
}
record!(RmGraphinvGraph, "Simple undirected graph.", n: u32 => "Vertex count, at most 32.", adjacency: [u32; 32] => "Bit v of adjacency[u] denotes edge {u, v}; zero above n.");
record!(RmGraphinvI128, "Signed value hi * 2^64 + lo (two's complement).", lo: u64 => "Low half.", hi: i64 => "Signed high half.");
record!(RmGraphinvU128, "Unsigned value hi * 2^64 + lo.", lo: u64 => "Low half.", hi: u64 => "High half.");
record!(RmGraphinvPoly, "Integer polynomial.", degree: u32 => "Largest nonzero power (zero for constants).", coefficients: [RmGraphinvI128; 33] => "Coefficient of x^k at k; zero above degree.");
record!(RmGraphinvTutte, "Tutte polynomial.", x_degree: u32 => "Degree in x.", y_degree: u32 => "Degree in y.", coefficients: [u64; 625] => "Coefficient of x^i y^j at i * 25 + j; zero outside degrees.");
/// Validates the plain representation and rebuilds the core graph.
/// # Errors
/// Returns InvalidInput named g for an invalid order or adjacency.
#[must_use]
pub fn build(g: &RmGraphinvGraph) -> Result<Graph, Error> {
    if g.n > 32 {
        return Err(Error::InvalidInput {
            name: "g",
            reason: "n must be at most 32",
        });
    }
    let n = usize::try_from(g.n).unwrap_or(0);
    let mut graph = Graph::empty(n)?;
    for (u, &bits) in g.adjacency.iter().enumerate() {
        for v in 0..32 {
            let set = bits & (1 << v) != 0;
            if set
                && (u >= n
                    || v >= n
                    || u == v
                    || g.adjacency.get(v).copied().unwrap_or(0) & (1 << u) == 0)
            {
                return Err(Error::InvalidInput {
                    name: "g",
                    reason: "adjacency must be symmetric, without loops and without bits at or above n",
                });
            }
            if set && u < v {
                graph = graph.with_edge(u, v);
            }
        }
    }
    Ok(graph)
}
/// Converts a core graph into its C representation.
#[must_use]
pub fn graph_of(g: &Graph) -> RmGraphinvGraph {
    RmGraphinvGraph {
        n: u32::try_from(g.order()).unwrap_or(0),
        adjacency: core::array::from_fn(|v| g.neighbors(v)),
    }
}
/// Splits a signed integer into two's complement halves.
#[must_use]
pub fn i128_of(v: i128) -> RmGraphinvI128 {
    let bytes = v.to_le_bytes();
    RmGraphinvI128 {
        lo: u64::from_le_bytes(core::array::from_fn(|i| bytes.get(i).copied().unwrap_or(0))),
        hi: i64::from_le_bytes(core::array::from_fn(|i| {
            bytes.get(i + 8).copied().unwrap_or(0)
        })),
    }
}
/// Splits an unsigned integer into halves.
#[must_use]
pub fn u128_of(v: u128) -> RmGraphinvU128 {
    let bytes = v.to_le_bytes();
    RmGraphinvU128 {
        lo: u64::from_le_bytes(core::array::from_fn(|i| bytes.get(i).copied().unwrap_or(0))),
        hi: u64::from_le_bytes(core::array::from_fn(|i| {
            bytes.get(i + 8).copied().unwrap_or(0)
        })),
    }
}
/// Converts an integer polynomial, retaining zero padding.
#[must_use]
pub fn poly_of(p: &IntPoly) -> RmGraphinvPoly {
    RmGraphinvPoly {
        degree: u32::try_from(p.degree()).unwrap_or(0),
        coefficients: core::array::from_fn(|k| i128_of(p.coefficient(k))),
    }
}
/// Converts a Tutte polynomial into the fixed stride C layout.
#[must_use]
pub fn tutte_of(t: &TuttePoly) -> RmGraphinvTutte {
    RmGraphinvTutte {
        x_degree: u32::try_from(t.x_degree()).unwrap_or(0),
        y_degree: u32::try_from(t.y_degree()).unwrap_or(0),
        coefficients: core::array::from_fn(|k| t.coefficient(k / 25, k % 25)),
    }
}
/// Encodes an error kind and the position of its named input, when present.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            1 + inputs
                .iter()
                .position(|v| v == name)
                .and_then(|k| i32::try_from(k + 1).ok())
                .and_then(|k| k.checked_mul(256))
                .unwrap_or(0)
        }
        Error::NoValue { .. } => 2,
        _ => 5,
    }
}
fn boundary<T>(
    inputs: &[&str],
    action: impl FnOnce() -> Result<T, Error>,
    write: impl FnOnce(T),
) -> i32 {
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(action)) {
        Ok(v) => v,
        Err(_) => return RM_GRAPHINV_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let result = action();
    match result {
        Ok(value) => {
            write(value);
            RM_GRAPHINV_OK
        }
        Err(e) => error_code(&e, inputs),
    }
}
/// Returns the low-byte error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_graphinv_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns a static nul-terminated name for the error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_graphinv_error_kind_name(code: i32) -> *const c_char {
    match rm_graphinv_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"null_pointer",
        4 => c"panic",
        5 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Returns the core version as a static nul-terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_graphinv_version() -> *const c_char {
    static VERSION: [u8; ricemath_graph_invariants::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_graph_invariants::VERSION.len() + 1];
        let mut dst: &mut [u8] = &mut bytes;
        let mut src = ricemath_graph_invariants::VERSION.as_bytes();
        while let (Some((d, rest)), Some((s, tail))) = (dst.split_first_mut(), src.split_first()) {
            *d = *s;
            dst = rest;
            src = tail;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}
macro_rules! builder {
    ($doc:literal, $name:ident, $core:expr $(, $arg:ident)*) => {
        #[doc = $doc] #[doc = "# Safety\n out must be aligned and writable for one graph."]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: usize,)* out: *mut RmGraphinvGraph) -> i32 {
            let inputs = &[$(stringify!($arg),)* "out"];
            if out.is_null() { return 3 + 256 * i32::try_from(inputs.len()).unwrap_or(0); }
            boundary(inputs, || ($core)($($arg),*), |g| {
                // SAFETY: the caller provides a writable graph and null was checked.
                unsafe { out.write(graph_of(&g)); }
            })
        }
    };
}
builder!(
    "Builds an empty graph.",
    rm_graphinv_graph_empty,
    Graph::empty,
    n
);
builder!("Builds a path.", rm_graphinv_graph_path, Graph::path, n);
builder!("Builds a cycle.", rm_graphinv_graph_cycle, Graph::cycle, n);
builder!(
    "Builds a complete graph.",
    rm_graphinv_graph_complete,
    Graph::complete,
    n
);
builder!("Builds a star.", rm_graphinv_graph_star, Graph::star, n);
builder!("Builds a wheel.", rm_graphinv_graph_wheel, Graph::wheel, n);
builder!(
    "Builds a hypercube.",
    rm_graphinv_graph_hypercube,
    Graph::hypercube,
    d
);
builder!(
    "Builds a complete bipartite graph.",
    rm_graphinv_graph_complete_bipartite,
    Graph::complete_bipartite,
    a,
    b
);
builder!(
    "Builds a rectangular grid.",
    rm_graphinv_graph_grid,
    Graph::grid,
    r,
    c
);
builder!(
    "Builds the Petersen graph.",
    rm_graphinv_graph_petersen,
    || Ok(Graph::petersen())
);
/// Builds a graph from edge_count pairs in edges.
/// # Safety
/// edges must be aligned and readable for 2 * edge_count usize values (at most 496 pairs
/// are read). out must be aligned and writable for one graph. Pointers must be nonnull.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_graphinv_graph_from_edges(
    n: usize,
    edges: *const usize,
    edge_count: usize,
    out: *mut RmGraphinvGraph,
) -> i32 {
    if edges.is_null() {
        return 515;
    }
    if out.is_null() {
        return 1027;
    }
    boundary(
        &["n", "edges", "edge_count", "out"],
        || {
            Graph::empty(n)?;
            if edge_count > 496 {
                return Err(Error::InvalidInput {
                    name: "edges",
                    reason: "at most 496 pairs",
                });
            }
            let mut pairs = [[0; 2]; 496];
            for (i, pair) in pairs.iter_mut().take(edge_count).enumerate() {
                for (j, value) in pair.iter_mut().enumerate() {
                    // SAFETY: caller supplies the readable edge array; i < edge_count <= 496.
                    *value = unsafe { edges.wrapping_add(2 * i + j).read() };
                }
            }
            Graph::from_edges(n, pairs.get(..edge_count).unwrap_or(&[]))
        },
        |g| {
            // SAFETY: caller supplies a writable graph, checked nonnull.
            unsafe {
                out.write(graph_of(&g));
            }
        },
    )
}
macro_rules! spectrum {
    ($doc:literal, $name:ident, $f32:ident, $core:path) => {
        spectrum!(@one $doc, $name, $core, f64);
        spectrum!(@one $doc, $f32, $core, f32);
    };
    (@one $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc] #[doc = "# Safety\n g must be readable for one graph. out must be writable for out_len values and count for one usize, aligned and nonnull. Output regions must not overlap."]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(g: *const RmGraphinvGraph, out: *mut $ty, out_len: usize, count: *mut usize) -> i32 {
            if g.is_null() { return 259; }
            if out.is_null() { return 515; }
            if count.is_null() { return 1027; }
            boundary(&["g", "out", "out_len", "count"], || {
                // SAFETY: caller supplies a readable graph, checked nonnull.
                let input = unsafe { g.read() };
                let graph = build(&input)?;
                let mut values = [0.0; 32];
                let n = $core(&graph, values.get_mut(..out_len.min(32)).unwrap_or(&mut []))?;
                Ok((values, n))
            }, |(values, n)| {
                // SAFETY: caller supplies room for out_len values; n <= out_len, no overlap with local values.
                unsafe { core::ptr::copy_nonoverlapping(values.as_ptr(), out, n); }
                // SAFETY: caller supplies a writable, separate count, checked nonnull.
                unsafe { count.write(n); }
            })
        }
    };
}
spectrum!(
    "Writes the adjacency spectrum.",
    rm_graphinv_adjacency_spectrum,
    rm_graphinv_adjacency_spectrum_f32,
    ricemath_graph_invariants::spectrum::adjacency_spectrum
);
spectrum!(
    "Writes the Laplacian spectrum.",
    rm_graphinv_laplacian_spectrum,
    rm_graphinv_laplacian_spectrum_f32,
    ricemath_graph_invariants::spectrum::laplacian_spectrum
);
spectrum!(
    "Writes the signless Laplacian spectrum.",
    rm_graphinv_signless_laplacian_spectrum,
    rm_graphinv_signless_laplacian_spectrum_f32,
    ricemath_graph_invariants::spectrum::signless_laplacian_spectrum
);
spectrum!(
    "Writes the normalized Laplacian spectrum.",
    rm_graphinv_normalized_laplacian_spectrum,
    rm_graphinv_normalized_laplacian_spectrum_f32,
    ricemath_graph_invariants::spectrum::normalized_laplacian_spectrum
);
#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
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
                    ($ty:ty, $s_export:ident, $s_core:ident) => {{
                        let mut actual = [17.0; 32];
                        let mut expected = actual;
                        let mut count = 99;
                        let n = $s_core(&g, &mut expected).unwrap();
                        // SAFETY: all pointers refer to live, separate buffers of sufficient length.
                        assert_eq!(unsafe { $s_export(&raw const out, actual.as_mut_ptr(), 32, &raw mut count) }, 0);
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
        check!(
            rm_graphinv_graph_complete_bipartite,
            Graph::complete_bipartite(3, 3).unwrap(),
            3,
            3
        );
        check!(rm_graphinv_graph_grid, Graph::grid(3, 4).unwrap(), 3, 4);
        check!(rm_graphinv_graph_petersen, Graph::petersen());
        check!(
            rm_graphinv_graph_from_edges,
            Graph::path(4).unwrap(),
            4,
            [0, 1, 1, 2, 2, 3].as_ptr(),
            3
        );
    }
    #[test]
    fn errors_preserve_outputs() {
        let mut out = [17.0_f64; 32];
        let mut count = 99;
        let mut g = graph_of(&Graph::petersen());
        macro_rules! spectrum {
            ($g:expr, $out:expr, $len:expr, $count:expr, $code:expr) => {{
                // SAFETY: pointers are null or refer to the live local buffers.
                assert_eq!(
                    unsafe { rm_graphinv_adjacency_spectrum($g, $out, $len, $count) },
                    $code
                );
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
        builder!(
            rm_graphinv_graph_from_edges,
            513,
            3,
            [0, 1, 1, 0].as_ptr(),
            2
        );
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
        assert_eq!(
            i128_of(-1),
            RmGraphinvI128 {
                lo: u64::MAX,
                hi: -1
            }
        );
        assert_eq!(u128_of(1 << 64), RmGraphinvU128 { lo: 0, hi: 1 });
        let p = poly_of(&IntPoly::from_coefficients(&[0, -1, 1]).unwrap());
        assert_eq!(p.degree, 2);
        assert_eq!(p.coefficients[1], i128_of(-1));
        assert!(p.coefficients[3..].iter().all(|v| *v == i128_of(0)));
        let t = tutte_of(&TuttePoly::from_coefficients(2, 1, &[0, 1, 1, 0, 1, 0]).unwrap());
        assert_eq!((t.x_degree, t.y_degree), (2, 1));
        for (i, v) in t.coefficients.iter().enumerate() {
            assert_eq!(*v, u64::from([1, 25, 50].contains(&i)));
        }
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        let e = Error::InvalidInput {
            name: "x",
            reason: "r",
        };
        assert_eq!(error_code(&e, &["a", "x"]), 513);
        assert_eq!(error_code(&e, &["a"]), 1);
        for (code, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (257, c"invalid_input"),
            (99, c"unknown"),
        ] {
            // SAFETY: the export returns a static nul-terminated string.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_graphinv_error_kind_name(code)) },
                name
            );
            assert_eq!(rm_graphinv_error_kind(code), code & 255);
        }
        // SAFETY: the export returns a static nul-terminated string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_graphinv_version()) }
                .to_str()
                .unwrap(),
            ricemath_graph_invariants::VERSION
        );
        assert_eq!(
            (
                size_of::<RmGraphinvGraph>(),
                offset_of!(RmGraphinvGraph, adjacency)
            ),
            (132, 4)
        );
        assert_eq!(
            (size_of::<RmGraphinvI128>(), offset_of!(RmGraphinvI128, hi)),
            (16, 8)
        );
        assert_eq!(
            (size_of::<RmGraphinvU128>(), offset_of!(RmGraphinvU128, hi)),
            (16, 8)
        );
        assert_eq!(
            (
                size_of::<RmGraphinvPoly>(),
                offset_of!(RmGraphinvPoly, coefficients)
            ),
            (536, 8)
        );
        assert_eq!(
            (
                size_of::<RmGraphinvTutte>(),
                offset_of!(RmGraphinvTutte, y_degree),
                offset_of!(RmGraphinvTutte, coefficients)
            ),
            (5008, 4, 8)
        );
    }
}
