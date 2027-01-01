//! Stateless C interface. Status is kind + 256 * (argument position + 1).
//! Kinds: 0 success, 1 invalid input, 2 no value, 3 null pointer, 4 panic, 5 unknown error.
//! Errors leave all outputs untouched; success writes each output once.
#![cfg_attr(not(feature = "std"), no_std)]
// Host static libraries need a panic runtime even when the core uses no_std.
// Firmware targets supply the handler below instead.
#[cfg(all(not(feature = "std"), not(target_os = "none")))]
extern crate std;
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
    RM_GRAPHINV_OK = 0; "Success."; RM_GRAPHINV_INVALID_INPUT = 1; "`Error::InvalidInput`.";
    RM_GRAPHINV_NO_VALUE = 2; "`Error::NoValue`."; RM_GRAPHINV_NULL_POINTER = 3; "A pointer argument is null, even if its length is zero.";
    RM_GRAPHINV_PANIC = 4; "A caught Rust panic."; RM_GRAPHINV_UNKNOWN_ERROR = 5; "An error variant unknown to this version.";
    RM_GRAPHINV_MAX_VERTICES = 32; "Maximum graph order."; RM_GRAPHINV_POLY_LEN = 33; "Polynomial coefficient capacity.";
    RM_GRAPHINV_MAX_TUTTE_EDGES = 24; "Maximum Tutte edge count."; RM_GRAPHINV_TUTTE_LEN = 25; "Tutte coefficient capacity per variable.";
}
macro_rules! record {
    ($name:ident, $doc:literal, $($field:ident: $ty:ty => $desc:literal),* $(,)?) => {
        #[doc = $doc] #[repr(C)] #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $name { $(#[doc = $desc] pub $field: $ty),* }
    };
}
record!(RmGraphinvGraph, "Simple undirected graph.", n: u32 => "Vertex count, at most 32.", adjacency: [u32; 32] => "Bit v of `adjacency[u]` denotes edge {u, v}; zero above n.");
record!(RmGraphinvI128, "Signed value hi * 2^64 + lo (two's complement).", lo: u64 => "Low half.", hi: i64 => "Signed high half.");
record!(RmGraphinvU128, "Unsigned value hi * 2^64 + lo.", lo: u64 => "Low half.", hi: u64 => "High half.");
record!(RmGraphinvPoly, "Integer polynomial.", degree: u32 => "Largest nonzero power (zero for constants).", coefficients: [RmGraphinvI128; 33] => "Coefficient of x^k at k; zero above degree.");
record!(RmGraphinvTutte, "Tutte polynomial.", x_degree: u32 => "Degree in x.", y_degree: u32 => "Degree in y.", coefficients: [u64; 625] => "Coefficient of x^i y^j at i * 25 + j; zero outside degrees.");
record!(RmRatio, "Signed ratio num / den for exact C inputs and outputs.", num: i64 => "Numerator.", den: i64 => "Denominator.");
/// Validates the plain representation and rebuilds the core graph.
/// # Errors
/// Returns `InvalidInput` named g for an invalid order or adjacency.
#[must_use = "check graph validation before using the result"]
pub fn build(g: &RmGraphinvGraph) -> Result<Graph, Error> {
    let invalid = |reason| Error::InvalidInput { name: "g", reason };
    if g.n > 32 {
        return Err(invalid("n must be at most 32"));
    }
    let n = usize::try_from(g.n).unwrap_or(0);
    let mut graph = Graph::empty(n)?;
    for (u, &bits) in g.adjacency.iter().enumerate() {
        for v in 0..32 {
            let set = bits & (1 << v) != 0;
            let outside = u >= n || v >= n;
            let reverse = g.adjacency.get(v).copied().unwrap_or(0) & (1 << u) != 0;
            if set && (outside || u == v || !reverse) {
                return Err(invalid(
                    "adjacency must be symmetric, without loops and without bits at or above n",
                ));
            }
            if set && u < v {
                graph = graph.with_edge(u, v);
            }
        }
    }
    Ok(graph)
}
macro_rules! conversion {
    ($doc:literal, pub fn $name:ident($arg:ident: $ty:ty) -> $out:ident { $($field:ident: $value:expr),* $(,)? }) => {
        #[doc = $doc] #[must_use]
        pub fn $name($arg: $ty) -> $out { $out { $($field: $value),* } }
    };
}
conversion! { "Converts a core graph.", pub fn graph_of(g: &Graph) -> RmGraphinvGraph { n: u32::try_from(g.order()).unwrap_or(0), adjacency: core::array::from_fn(|v| g.neighbors(v)) } }
conversion! { "Splits a signed integer into two's complement halves.", pub fn i128_of(v: i128) -> RmGraphinvI128 { lo: u64::from_le_bytes(half(v.to_le_bytes(), 0)), hi: i64::from_le_bytes(half(v.to_le_bytes(), 8)) } }
conversion! { "Splits an unsigned integer into halves.", pub fn u128_of(v: u128) -> RmGraphinvU128 { lo: u64::from_le_bytes(half(v.to_le_bytes(), 0)), hi: u64::from_le_bytes(half(v.to_le_bytes(), 8)) } }
fn half(bytes: [u8; 16], offset: usize) -> [u8; 8] {
    core::array::from_fn(|i| bytes.get(i + offset).copied().unwrap_or(0))
}
conversion! { "Converts an integer polynomial, retaining zero padding.", pub fn poly_of(p: &IntPoly) -> RmGraphinvPoly { degree: u32::try_from(p.degree()).unwrap_or(0), coefficients: core::array::from_fn(|k| i128_of(p.coefficient(k))) } }
conversion! { "Converts a Tutte polynomial into the fixed stride C layout.", pub fn tutte_of(t: &TuttePoly) -> RmGraphinvTutte { x_degree: u32::try_from(t.x_degree()).unwrap_or(0), y_degree: u32::try_from(t.y_degree()).unwrap_or(0), coefficients: core::array::from_fn(|k| t.coefficient(k / 25, k % 25)) } }
fn invalid_ratio(name: &'static str) -> Error {
    Error::InvalidInput {
        name,
        reason: "must be an integer that `f64` holds, or a ratio with a denominator other than 0",
    }
}
/// Converts a core exact [`ricemath_graph_invariants::Fraction`] into [`RmRatio`].
///
/// # Errors
/// Returns `NoValue` when the reduced numerator or denominator does not fit in `i64`.
pub fn ratio_of(v: ricemath_graph_invariants::Fraction) -> Result<RmRatio, Error> {
    let overflow = || Error::NoValue {
        reason: "an integer of the ratio result does not fit in 64 bits; use the plain form",
    };
    Ok(RmRatio {
        num: i64::try_from(v.numer()).map_err(|_| overflow())?,
        den: i64::try_from(v.denom()).map_err(|_| overflow())?,
    })
}
/// Converts a C [`RmRatio`] into an exact [`ricemath_graph_invariants::Fraction`].
///
/// # Errors
/// Returns `InvalidInput` named `name` when `v.den == 0`.
pub fn ratio_to_fraction(
    v: RmRatio,
    name: &'static str,
) -> Result<ricemath_graph_invariants::Fraction, Error> {
    ricemath_graph_invariants::Fraction::new(i128::from(v.num), i128::from(v.den))
        .ok_or_else(|| invalid_ratio(name))
}
/// Converts a C [`RmRatio`] to `f64` with one rounding, refusing `den == 0` and integers `f64` cannot hold.
///
/// # Errors
/// Returns `InvalidInput` named `name` when `v.den == 0` or when `v` reduces to an integer that `f64`
/// cannot hold without loss, or `NoValue` if the conversion fails.
pub fn ratio_to_f64(v: RmRatio, name: &'static str) -> Result<f64, Error> {
    let frac = ratio_to_fraction(v, name)?;
    if frac.denom() == 1 {
        let size = frac.numer().unsigned_abs();
        let bits = 128 - size.leading_zeros();
        if bits > 53 + size.trailing_zeros() {
            return Err(invalid_ratio(name));
        }
    }
    frac.to_float::<f64>().ok_or(Error::NoValue {
        reason: "the ratio is outside the range of `f64`",
    })
}
/// Converts a C `int64_t` into an exact [`ricemath_graph_invariants::Fraction`].
#[must_use]
pub fn i64_to_fraction(v: i64) -> ricemath_graph_invariants::Fraction {
    ricemath_graph_invariants::Fraction::from_int(i128::from(v))
}
/// Converts a C `int64_t` to `f64`, refusing integers that `f64` cannot hold without loss.
///
/// # Errors
/// Returns `InvalidInput` named `name` when `f64` cannot hold `v` exactly.
pub fn i64_to_f64(v: i64, name: &'static str) -> Result<f64, Error> {
    ricemath_graph_invariants::ExactNumber::to_f64(v).ok_or_else(|| invalid_ratio(name))
}
/// Rounds a finite `f64` result once to `f32`, failing when the rounded value overflows `f32`.
///
/// # Errors
/// Returns `NoValue` when `v` is finite and outside the finite range of `f32`.
pub fn f64_to_f32(v: f64) -> Result<f32, Error> {
    let single = <f32 as ricemath_graph_invariants::Float>::from_f64(v);
    if ricemath_graph_invariants::Float::is_finite(single)
        || !ricemath_graph_invariants::Float::is_finite(v)
    {
        Ok(single)
    } else {
        Err(Error::NoValue {
            reason: "it is outside the range of `f32`",
        })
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
/// Caller-owned error information; numeric fields are valid only when their set bit is present.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmGraphinvErrorDetail {
    /// Encoded status, identical to the return value.
    pub code: i32,
    /// Bit mask of valid numeric fields; unset fields are zero.
    pub set: u32,
    /// Expected count, if present.
    pub expected: u64,
    /// Found count, if present.
    pub found: u64,
    /// Index, if present.
    pub index: u64,
    /// Expected floating value, if present.
    pub expected_value: f64,
    /// Found floating value, if present.
    pub found_value: f64,
    /// Core input name as nul-terminated UTF-8.
    pub field: [c_char; 32],
    /// Reason as nul-terminated UTF-8.
    pub reason: [c_char; 128],
}
/// The expected count is present.
pub const RM_GRAPHINV_DETAIL_EXPECTED: u32 = 1;
/// The found count is present.
pub const RM_GRAPHINV_DETAIL_FOUND: u32 = 2;
/// The index is present.
pub const RM_GRAPHINV_DETAIL_INDEX: u32 = 4;
/// The expected floating value is present.
pub const RM_GRAPHINV_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found floating value is present.
pub const RM_GRAPHINV_DETAIL_FOUND_VALUE: u32 = 16;
/// Small internal error representation, expanded only at the C boundary.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
/// Retains the core name and reason while encoding the C argument position.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}
impl Fault {
    /// Expands this fault into a fully initialized detail, with no numeric fields set.
    #[must_use]
    pub fn detail(&self) -> RmGraphinvErrorDetail {
        let mut d = RmGraphinvErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        copy_text(&mut d.field, self.field);
        copy_text(&mut d.reason, self.reason);
        d
    }
}
fn copy_text(dst: &mut [c_char], text: &str) {
    dst.fill(0);
    let mut end = text.len().min(dst.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (slot, byte) in dst.iter_mut().zip(text.bytes().take(end)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}
fn null_fault(code: i32, field: &'static str) -> Fault {
    Fault {
        code,
        field,
        reason: "the pointer is null",
    }
}
fn finish(result: Result<(), Fault>, detail: *mut RmGraphinvErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: the C caller provides a separate aligned writable detail, checked nonnull.
        unsafe {
            detail.write(fault.detail());
        }
    }
    fault.code
}
fn boundary<T>(
    inputs: &[&str],
    action: impl FnOnce() -> Result<T, Error>,
    write: impl FnOnce(T),
) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(action)) else {
        return Err(Fault {
            code: RM_GRAPHINV_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = action();
    result.map_err(|e| fault_of(&e, inputs)).map(write)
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
        #[doc = $doc] #[doc = "# Safety\n out must be aligned and writable for one graph. detail is null, or aligned and valid for a write of one struct, and it does not overlap another argument. The library does not check overlap. A thread or task uses its own struct for each call in progress."]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: usize,)* out: *mut RmGraphinvGraph, detail: *mut RmGraphinvErrorDetail) -> i32 {
            let inputs = &[$(stringify!($arg),)* "out"];
            if out.is_null() { return finish(Err(null_fault(3 + 256 * i32::try_from(inputs.len()).unwrap_or(0), "out")), detail); }
            let result = boundary(inputs, || ($core)($($arg),*), |g| {
                // SAFETY: the caller provides a writable graph and null was checked.
                unsafe { out.write(graph_of(&g)); }
            });
            finish(result, detail)
        }
    };
}
builder! { "Builds an empty graph.", rm_graphinv_graph_empty, Graph::empty, n }
builder! { "Builds a path.", rm_graphinv_graph_path, Graph::path, n }
builder! { "Builds a cycle.", rm_graphinv_graph_cycle, Graph::cycle, n }
builder! { "Builds a complete graph.", rm_graphinv_graph_complete, Graph::complete, n }
builder! { "Builds a star.", rm_graphinv_graph_star, Graph::star, n }
builder! { "Builds a wheel.", rm_graphinv_graph_wheel, Graph::wheel, n }
builder! { "Builds a hypercube.", rm_graphinv_graph_hypercube, Graph::hypercube, d }
builder! { "Builds a complete bipartite graph.", rm_graphinv_graph_complete_bipartite, Graph::complete_bipartite, a, b }
builder! { "Builds a rectangular grid.", rm_graphinv_graph_grid, Graph::grid, r, c }
builder! { "Builds the Petersen graph.", rm_graphinv_graph_petersen, || Ok(Graph::petersen()) }
/// Builds a graph from `edge_count` pairs in edges.
/// # Safety
/// edges must be aligned and readable for 2 * `edge_count` usize values (at most 496 pairs
/// are read). out must be aligned and writable for one graph. These pointers must be nonnull.
/// detail is null, or aligned and valid for a write of one struct, and it does not overlap
/// another argument. The library does not check overlap. A thread or task uses its own
/// struct for each call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_graphinv_graph_from_edges(
    n: usize,
    edges: *const usize,
    edge_count: usize,
    out: *mut RmGraphinvGraph,
    detail: *mut RmGraphinvErrorDetail,
) -> i32 {
    if edges.is_null() {
        return finish(Err(null_fault(515, "edges")), detail);
    }
    if out.is_null() {
        return finish(Err(null_fault(1027, "out")), detail);
    }
    let result = boundary(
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
    );
    finish(result, detail)
}
macro_rules! spectrum {
    ($doc:literal, $name:ident, $f32:ident, $core:path) => {
        spectrum!(@one $doc, $name, $core, f64);
        spectrum!(@one $doc, $f32, $core, f32);
    };
    (@one $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc] #[doc = "# Safety\n g must be readable for one graph. out must be writable for `out_len` values and count for one usize, aligned and nonnull. Output regions must not overlap. detail is null, or aligned and valid for a write of one struct, and it does not overlap another argument. The library does not check overlap. A thread or task uses its own struct for each call in progress."]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(g: *const RmGraphinvGraph, out: *mut $ty, out_len: usize, count: *mut usize, detail: *mut RmGraphinvErrorDetail) -> i32 {
            if g.is_null() { return finish(Err(null_fault(259, "g")), detail); }
            if out.is_null() { return finish(Err(null_fault(515, "out")), detail); }
            if count.is_null() { return finish(Err(null_fault(1027, "count")), detail); }
            let result = boundary(&["g", "out", "out_len", "count"], || {
                // SAFETY: caller supplies a readable graph, checked nonnull.
                let input = unsafe { g.read() };
                let graph = build(&input)?;
                let mut values = [0.0; 32];
                let n = $core(&graph, values.get_mut(..out_len.min(32)).unwrap_or(&mut []))?;
                Ok((values, n))
            }, |(values, n)| {
                // SAFETY: caller supplies room for `out_len` values; n <= out_len, no overlap with local values.
                unsafe { core::ptr::copy_nonoverlapping(values.as_ptr(), out, n); }
                // SAFETY: caller supplies a writable, separate count, checked nonnull.
                unsafe { count.write(n); }
            });
            finish(result, detail)
        }
    };
}
spectrum! { "Writes the adjacency spectrum.", rm_graphinv_adjacency_spectrum, rm_graphinv_adjacency_spectrum_f32, ricemath_graph_invariants::spectrum::adjacency_spectrum }
spectrum! { "Writes the Laplacian spectrum.", rm_graphinv_laplacian_spectrum, rm_graphinv_laplacian_spectrum_f32, ricemath_graph_invariants::spectrum::laplacian_spectrum }
spectrum! { "Writes the signless Laplacian spectrum.", rm_graphinv_signless_laplacian_spectrum, rm_graphinv_signless_laplacian_spectrum_f32, ricemath_graph_invariants::spectrum::signless_laplacian_spectrum }
spectrum! { "Writes the normalized Laplacian spectrum.", rm_graphinv_normalized_laplacian_spectrum, rm_graphinv_normalized_laplacian_spectrum_f32, ricemath_graph_invariants::spectrum::normalized_laplacian_spectrum }
macro_rules! exact {
    ($doc:literal, $name:ident, $arg:ident: *const RmGraphinvGraph, $ty:ty, $conv:expr, $wrap:path, $call:path) => {
        #[doc = $doc] #[doc = "# Safety\n g must be readable for one graph. out must be aligned and writable for one output value. Both must be nonnull and not overlap. detail is null, or aligned and valid for a write of one struct, and it does not overlap another argument. The library does not check overlap. A thread or task uses its own struct for each call in progress."]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($arg: *const RmGraphinvGraph, out: *mut $ty, detail: *mut RmGraphinvErrorDetail) -> i32 {
            if $arg.is_null() { return finish(Err(null_fault(259, "g")), detail); }
            if out.is_null() { return finish(Err(null_fault(515, "out")), detail); }
            let result = boundary(&["g", "out"], || {
                // SAFETY: caller supplies a readable graph, checked nonnull.
                let input = unsafe { $arg.read() };
                $wrap($call(&build(&input)?))
            }, |v| {
                // SAFETY: caller supplies a writable output, checked nonnull.
                unsafe { out.write($conv(v)); }
            });
            finish(result, detail)
        }
    };
    ($doc:literal, $name:ident, $arg:ident: usize, $ty:ty, $conv:expr, $wrap:path, $call:path) => {
        #[doc = $doc] #[doc = "# Safety\n out must be aligned, writable for one output value and nonnull. detail is null, or aligned and valid for a write of one struct, and it does not overlap another argument. The library does not check overlap. A thread or task uses its own struct for each call in progress."]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($arg: usize, out: *mut $ty, detail: *mut RmGraphinvErrorDetail) -> i32 {
            if out.is_null() { return finish(Err(null_fault(515, "out")), detail); }
            let result = boundary(&["n", "out"], || $wrap($call($arg)), |v| {
                // SAFETY: caller supplies a writable output, checked nonnull.
                unsafe { out.write($conv(v)); }
            });
            finish(result, detail)
        }
    };
}
use ricemath_graph_invariants as core_fns;
exact! { "Characteristic polynomial of the adjacency matrix.", rm_graphinv_characteristic_polynomial, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), core::convert::identity, core_fns::charpoly::characteristic_polynomial }
exact! { "Characteristic polynomial of the Laplacian matrix.", rm_graphinv_laplacian_characteristic_polynomial, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), core::convert::identity, core_fns::charpoly::laplacian_characteristic_polynomial }
exact! { "Chromatic polynomial.", rm_graphinv_chromatic_polynomial, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), Ok, core_fns::chromatic::chromatic_polynomial }
exact! { "Matching polynomial.", rm_graphinv_matching_polynomial, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), Ok, core_fns::matching::matching_polynomial }
exact! { "Independence polynomial.", rm_graphinv_independence_polynomial, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), Ok, core_fns::independence::independence_polynomial }
exact! { "Clique polynomial.", rm_graphinv_clique_polynomial, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), Ok, core_fns::independence::clique_polynomial }
exact! { "Tutte polynomial.", rm_graphinv_tutte_polynomial, g: *const RmGraphinvGraph, RmGraphinvTutte, |v| tutte_of(&v), core::convert::identity, core_fns::tutte::tutte_polynomial }
exact! { "Chromatic number.", rm_graphinv_chromatic_number, g: *const RmGraphinvGraph, usize, core::convert::identity, Ok, core_fns::chromatic::chromatic_number }
exact! { "Independence number.", rm_graphinv_independence_number, g: *const RmGraphinvGraph, usize, core::convert::identity, Ok, core_fns::independence::independence_number }
exact! { "Clique number.", rm_graphinv_clique_number, g: *const RmGraphinvGraph, usize, core::convert::identity, Ok, core_fns::independence::clique_number }
exact! { "Number of connected components.", rm_graphinv_component_count, g: *const RmGraphinvGraph, usize, core::convert::identity, Ok, core_fns::metric::component_count }
exact! { "Diameter.", rm_graphinv_diameter, g: *const RmGraphinvGraph, usize, core::convert::identity, core::convert::identity, core_fns::metric::diameter }
exact! { "Radius.", rm_graphinv_radius, g: *const RmGraphinvGraph, usize, core::convert::identity, core::convert::identity, core_fns::metric::radius }
exact! { "Girth.", rm_graphinv_girth, g: *const RmGraphinvGraph, usize, core::convert::identity, core::convert::identity, core_fns::metric::girth }
exact! { "Triangle count.", rm_graphinv_triangle_count, g: *const RmGraphinvGraph, u64, core::convert::identity, Ok, core_fns::metric::triangle_count }
exact! { "Wiener index.", rm_graphinv_wiener_index, g: *const RmGraphinvGraph, u64, core::convert::identity, core::convert::identity, core_fns::metric::wiener_index }
exact! { "Perfect matching count.", rm_graphinv_perfect_matching_count, g: *const RmGraphinvGraph, RmGraphinvU128, u128_of, Ok, core_fns::matching::perfect_matching_count }
exact! { "Spanning tree count.", rm_graphinv_spanning_tree_count, g: *const RmGraphinvGraph, RmGraphinvU128, u128_of, core::convert::identity, core_fns::trees::spanning_tree_count }
exact! { "Number of labeled graphs on n vertices.", rm_graphinv_labeled_graph_count, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::labeled_graph_count }
exact! { "Number of connected labeled graphs on n vertices.", rm_graphinv_connected_labeled_graph_count, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::connected_labeled_graph_count }
exact! { "Number of labeled trees on n vertices.", rm_graphinv_labeled_tree_count, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::labeled_tree_count }
exact! { "Number of unlabeled graphs on n vertices.", rm_graphinv_unlabeled_graph_count, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::unlabeled_graph_count }
exact! { "Number of unlabeled trees on n vertices.", rm_graphinv_unlabeled_tree_count, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::unlabeled_tree_count }
exact! { "Characteristic polynomial of the signless Laplacian.", rm_graphinv_signless_laplacian_characteristic_polynomial, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), core::convert::identity, core_fns::charpoly::signless_laplacian_characteristic_polynomial }
exact! { "Characteristic polynomial of the distance matrix.", rm_graphinv_distance_characteristic_polynomial, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), core::convert::identity, core_fns::charpoly::distance_characteristic_polynomial }
exact! { "Characteristic polynomial of the Seidel matrix.", rm_graphinv_seidel_characteristic_polynomial, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), core::convert::identity, core_fns::charpoly::seidel_characteristic_polynomial }
exact! { "Returns line graph. Exact for both ABI names.", rm_graphinv_line_graph, g: *const RmGraphinvGraph, RmGraphinvGraph, |g| graph_of(&g), core::convert::identity, core_fns::chromatic::line_graph }
exact! { "Returns line graph. Exact for both ABI names.", rm_graphinv_line_graph_f32, g: *const RmGraphinvGraph, RmGraphinvGraph, |g| graph_of(&g), core::convert::identity, core_fns::chromatic::line_graph }
exact! { "Returns chromatic index. Exact for both ABI names.", rm_graphinv_chromatic_index, g: *const RmGraphinvGraph, usize, core::convert::identity, core::convert::identity, core_fns::chromatic::chromatic_index }
exact! { "Returns chromatic index. Exact for both ABI names.", rm_graphinv_chromatic_index_f32, g: *const RmGraphinvGraph, usize, core::convert::identity, core::convert::identity, core_fns::chromatic::chromatic_index }
exact! { "Returns acyclic orientation count. Exact for both ABI names.", rm_graphinv_acyclic_orientation_count, g: *const RmGraphinvGraph, RmGraphinvU128, u128_of, core::convert::identity, core_fns::chromatic::acyclic_orientation_count }
exact! { "Returns acyclic orientation count. Exact for both ABI names.", rm_graphinv_acyclic_orientation_count_f32, g: *const RmGraphinvGraph, RmGraphinvU128, u128_of, core::convert::identity, core_fns::chromatic::acyclic_orientation_count }
exact! { "Returns labeled rooted tree count. Exact for both ABI names.", rm_graphinv_labeled_rooted_tree_count, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::labeled_rooted_tree_count }
exact! { "Returns labeled rooted tree count. Exact for both ABI names.", rm_graphinv_labeled_rooted_tree_count_f32, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::labeled_rooted_tree_count }
exact! { "Returns labeled forest count. Exact for both ABI names.", rm_graphinv_labeled_forest_count, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::labeled_forest_count }
exact! { "Returns labeled forest count. Exact for both ABI names.", rm_graphinv_labeled_forest_count_f32, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::labeled_forest_count }
exact! { "Returns unlabeled rooted tree count. Exact for both ABI names.", rm_graphinv_unlabeled_rooted_tree_count, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::unlabeled_rooted_tree_count }
exact! { "Returns unlabeled rooted tree count. Exact for both ABI names.", rm_graphinv_unlabeled_rooted_tree_count_f32, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::unlabeled_rooted_tree_count }
exact! { "Returns unlabeled connected graph count. Exact for both ABI names.", rm_graphinv_unlabeled_connected_graph_count, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::unlabeled_connected_graph_count }
exact! { "Returns unlabeled connected graph count. Exact for both ABI names.", rm_graphinv_unlabeled_connected_graph_count_f32, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::unlabeled_connected_graph_count }
exact! { "Returns unlabeled forest count. Exact for both ABI names.", rm_graphinv_unlabeled_forest_count, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::unlabeled_forest_count }
exact! { "Returns unlabeled forest count. Exact for both ABI names.", rm_graphinv_unlabeled_forest_count_f32, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::unlabeled_forest_count }
exact! { "Returns labeled even graph count. Exact for both ABI names.", rm_graphinv_labeled_even_graph_count, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::labeled_even_graph_count }
exact! { "Returns labeled even graph count. Exact for both ABI names.", rm_graphinv_labeled_even_graph_count_f32, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::labeled_even_graph_count }
exact! { "Returns labeled bicoloured graph count. Exact for both ABI names.", rm_graphinv_labeled_bicoloured_graph_count, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::labeled_bicoloured_graph_count }
exact! { "Returns labeled bicoloured graph count. Exact for both ABI names.", rm_graphinv_labeled_bicoloured_graph_count_f32, n: usize, RmGraphinvU128, u128_of, core::convert::identity, core_fns::families::labeled_bicoloured_graph_count }
exact! { "Returns domination polynomial. Exact for both ABI names.", rm_graphinv_domination_polynomial, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), core::convert::identity, core_fns::independence::domination_polynomial }
exact! { "Returns domination polynomial. Exact for both ABI names.", rm_graphinv_domination_polynomial_f32, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), core::convert::identity, core_fns::independence::domination_polynomial }
exact! { "Returns domination number. Exact for both ABI names.", rm_graphinv_domination_number, g: *const RmGraphinvGraph, usize, core::convert::identity, core::convert::identity, core_fns::independence::domination_number }
exact! { "Returns domination number. Exact for both ABI names.", rm_graphinv_domination_number_f32, g: *const RmGraphinvGraph, usize, core::convert::identity, core::convert::identity, core_fns::independence::domination_number }
exact! { "Returns independent domination number. Exact for both ABI names.", rm_graphinv_independent_domination_number, g: *const RmGraphinvGraph, usize, core::convert::identity, Ok, core_fns::independence::independent_domination_number }
exact! { "Returns independent domination number. Exact for both ABI names.", rm_graphinv_independent_domination_number_f32, g: *const RmGraphinvGraph, usize, core::convert::identity, Ok, core_fns::independence::independent_domination_number }
exact! { "Returns vertex cover number. Exact for both ABI names.", rm_graphinv_vertex_cover_number, g: *const RmGraphinvGraph, usize, core::convert::identity, Ok, core_fns::independence::vertex_cover_number }
exact! { "Returns vertex cover number. Exact for both ABI names.", rm_graphinv_vertex_cover_number_f32, g: *const RmGraphinvGraph, usize, core::convert::identity, Ok, core_fns::independence::vertex_cover_number }
exact! { "Returns matching number. Exact for both ABI names.", rm_graphinv_matching_number, g: *const RmGraphinvGraph, usize, core::convert::identity, Ok, core_fns::matching::matching_number }
exact! { "Returns matching number. Exact for both ABI names.", rm_graphinv_matching_number_f32, g: *const RmGraphinvGraph, usize, core::convert::identity, Ok, core_fns::matching::matching_number }
exact! { "Returns hosoya index. Exact for both ABI names.", rm_graphinv_hosoya_index, g: *const RmGraphinvGraph, RmGraphinvU128, u128_of, Ok, core_fns::matching::hosoya_index }
exact! { "Returns hosoya index. Exact for both ABI names.", rm_graphinv_hosoya_index_f32, g: *const RmGraphinvGraph, RmGraphinvU128, u128_of, Ok, core_fns::matching::hosoya_index }
exact! { "Returns edge cover number. Exact for both ABI names.", rm_graphinv_edge_cover_number, g: *const RmGraphinvGraph, usize, core::convert::identity, core::convert::identity, core_fns::matching::edge_cover_number }
exact! { "Returns edge cover number. Exact for both ABI names.", rm_graphinv_edge_cover_number_f32, g: *const RmGraphinvGraph, usize, core::convert::identity, core::convert::identity, core_fns::matching::edge_cover_number }
exact! { "Returns center. Exact for both ABI names.", rm_graphinv_center, g: *const RmGraphinvGraph, u32, core::convert::identity, core::convert::identity, core_fns::metric::center }
exact! { "Returns center. Exact for both ABI names.", rm_graphinv_center_f32, g: *const RmGraphinvGraph, u32, core::convert::identity, core::convert::identity, core_fns::metric::center }
exact! { "Returns periphery. Exact for both ABI names.", rm_graphinv_periphery, g: *const RmGraphinvGraph, u32, core::convert::identity, core::convert::identity, core_fns::metric::periphery }
exact! { "Returns periphery. Exact for both ABI names.", rm_graphinv_periphery_f32, g: *const RmGraphinvGraph, u32, core::convert::identity, core::convert::identity, core_fns::metric::periphery }
exact! { "Returns is bipartite. Exact for both ABI names.", rm_graphinv_is_bipartite, g: *const RmGraphinvGraph, i32, i32::from, Ok, core_fns::metric::is_bipartite }
exact! { "Returns is bipartite. Exact for both ABI names.", rm_graphinv_is_bipartite_f32, g: *const RmGraphinvGraph, i32, i32::from, Ok, core_fns::metric::is_bipartite }
exact! { "Returns odd girth. Exact for both ABI names.", rm_graphinv_odd_girth, g: *const RmGraphinvGraph, usize, core::convert::identity, core::convert::identity, core_fns::metric::odd_girth }
exact! { "Returns odd girth. Exact for both ABI names.", rm_graphinv_odd_girth_f32, g: *const RmGraphinvGraph, usize, core::convert::identity, core::convert::identity, core_fns::metric::odd_girth }
exact! { "Returns hyper wiener index. Exact for both ABI names.", rm_graphinv_hyper_wiener_index, g: *const RmGraphinvGraph, u64, core::convert::identity, core::convert::identity, core_fns::metric::hyper_wiener_index }
exact! { "Returns hyper wiener index. Exact for both ABI names.", rm_graphinv_hyper_wiener_index_f32, g: *const RmGraphinvGraph, u64, core::convert::identity, core::convert::identity, core_fns::metric::hyper_wiener_index }
exact! { "Returns degree distance. Exact for both ABI names.", rm_graphinv_degree_distance, g: *const RmGraphinvGraph, u64, core::convert::identity, core::convert::identity, core_fns::metric::degree_distance }
exact! { "Returns degree distance. Exact for both ABI names.", rm_graphinv_degree_distance_f32, g: *const RmGraphinvGraph, u64, core::convert::identity, core::convert::identity, core_fns::metric::degree_distance }
exact! { "Returns gutman index. Exact for both ABI names.", rm_graphinv_gutman_index, g: *const RmGraphinvGraph, u64, core::convert::identity, core::convert::identity, core_fns::metric::gutman_index }
exact! { "Returns gutman index. Exact for both ABI names.", rm_graphinv_gutman_index_f32, g: *const RmGraphinvGraph, u64, core::convert::identity, core::convert::identity, core_fns::metric::gutman_index }
exact! { "Returns flow polynomial. Exact for both ABI names.", rm_graphinv_flow_polynomial, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), core::convert::identity, core_fns::tutte::flow_polynomial }
exact! { "Returns flow polynomial. Exact for both ABI names.", rm_graphinv_flow_polynomial_f32, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), core::convert::identity, core_fns::tutte::flow_polynomial }
exact! { "Returns reliability polynomial. Exact for both ABI names.", rm_graphinv_reliability_polynomial, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), core::convert::identity, core_fns::tutte::reliability_polynomial }
exact! { "Returns reliability polynomial. Exact for both ABI names.", rm_graphinv_reliability_polynomial_f32, g: *const RmGraphinvGraph, RmGraphinvPoly, |v| poly_of(&v), core::convert::identity, core_fns::tutte::reliability_polynomial }
/// Returns vertex eccentricity; exact for both ABI names.
/// # Safety
/// g and out are nonnull, aligned and valid for one read and write respectively.
/// detail is null or writable for one detail. All regions are separate.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_graphinv_eccentricity(
    g: *const RmGraphinvGraph,
    v: usize,
    out: *mut usize,
    detail: *mut RmGraphinvErrorDetail,
) -> i32 {
    if g.is_null() {
        return finish(Err(null_fault(259, "g")), detail);
    }
    if out.is_null() {
        return finish(Err(null_fault(771, "out")), detail);
    }
    let result = boundary(
        &["g", "v", "out"],
        || {
            // SAFETY: the caller supplies a readable graph, checked nonnull.
            let input = unsafe { g.read() };
            core_fns::metric::eccentricity(&build(&input)?, v)
        },
        |value| {
            // SAFETY: the caller supplies a separate writable output, checked nonnull.
            unsafe {
                out.write(value);
            }
        },
    );
    finish(result, detail)
}
/// Writes maximum matching pairs as consecutive endpoints; `out_len` is capacity in pairs.
/// # Safety
/// g is readable; out holds `2 * out_len` writable usize values; count holds one usize.
/// These pointers are nonnull and aligned. detail is null or writable for one detail.
/// All regions are separate. Only the count returned pairs are written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_graphinv_maximum_matching(
    g: *const RmGraphinvGraph,
    out: *mut usize,
    out_len: usize,
    count: *mut usize,
    detail: *mut RmGraphinvErrorDetail,
) -> i32 {
    if g.is_null() {
        return finish(Err(null_fault(259, "g")), detail);
    }
    if out.is_null() {
        return finish(Err(null_fault(515, "out")), detail);
    }
    if count.is_null() {
        return finish(Err(null_fault(1027, "count")), detail);
    }
    let result = boundary(
        &["g", "out", "out_len", "count"],
        || {
            // SAFETY: the caller supplies a readable graph, checked nonnull.
            let input = unsafe { g.read() };
            let graph = build(&input)?;
            let mut pairs = [[0; 2]; 16];
            let n = core_fns::matching::maximum_matching(
                &graph,
                pairs.get_mut(..out_len.min(16)).unwrap_or(&mut []),
            )?;
            Ok((pairs, n))
        },
        |(pairs, n)| {
            // SAFETY: arrays are contiguous; n <= out_len pairs fit in the separate output.
            unsafe {
                core::ptr::copy_nonoverlapping(pairs.as_ptr().cast::<usize>(), out, 2 * n);
            }
            // SAFETY: count is separate, writable and checked nonnull.
            unsafe {
                count.write(n);
            }
        },
    );
    finish(result, detail)
}
/// Returns vertex eccentricity; exact for both ABI names.
/// # Safety
/// g and out are nonnull, aligned and valid for one read and write respectively.
/// detail is null or writable for one detail. All regions are separate.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_graphinv_eccentricity_f32(
    g: *const RmGraphinvGraph,
    v: usize,
    out: *mut usize,
    detail: *mut RmGraphinvErrorDetail,
) -> i32 {
    // SAFETY: the caller meets the identical requirements of the unsuffixed export.
    unsafe { rm_graphinv_eccentricity(g, v, out, detail) }
}
/// Writes maximum matching pairs as consecutive endpoints; `out_len` is capacity in pairs.
/// # Safety
/// g is readable; out holds `2 * out_len` writable usize values; count holds one usize.
/// These pointers are nonnull and aligned. detail is null or writable for one detail.
/// All regions are separate. Only the count returned pairs are written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_graphinv_maximum_matching_f32(
    g: *const RmGraphinvGraph,
    out: *mut usize,
    out_len: usize,
    count: *mut usize,
    detail: *mut RmGraphinvErrorDetail,
) -> i32 {
    // SAFETY: the caller meets the identical requirements of the unsuffixed export.
    unsafe { rm_graphinv_maximum_matching(g, out, out_len, count, detail) }
}
/// Returns the proper colouring count with k labelled colours.
/// # Safety
/// g is aligned and readable for one graph; out is aligned and writable for one value.
/// Both are nonnull. detail is null or aligned and writable for one complete detail.
/// All regions are separate; each call in progress uses its own detail.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_graphinv_proper_colouring_count(
    g: *const RmGraphinvGraph,
    k: u32,
    out: *mut RmGraphinvU128,
    detail: *mut RmGraphinvErrorDetail,
) -> i32 {
    if g.is_null() {
        return finish(Err(null_fault(259, "g")), detail);
    }
    if out.is_null() {
        return finish(Err(null_fault(771, "out")), detail);
    }
    let result = boundary(
        &["g", "k", "out"],
        || {
            // SAFETY: the caller supplies an aligned readable graph, checked nonnull.
            let input = unsafe { g.read() };
            core_fns::chromatic::proper_colouring_count(&build(&input)?, k)
        },
        |v| {
            // SAFETY: the caller supplies a separate aligned writable output, checked nonnull.
            unsafe {
                out.write(u128_of(v));
            }
        },
    );
    finish(result, detail)
}
/// Returns the exact proper colouring count; identical to the unsuffixed export.
/// # Safety
/// g is aligned and readable; out is aligned and writable. Both are nonnull.
/// detail is null or aligned and writable. All regions are separate.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_graphinv_proper_colouring_count_f32(
    g: *const RmGraphinvGraph,
    k: u32,
    out: *mut RmGraphinvU128,
    detail: *mut RmGraphinvErrorDetail,
) -> i32 {
    // SAFETY: the caller meets the same pointer requirements as the unsuffixed export.
    unsafe { rm_graphinv_proper_colouring_count(g, k, out, detail) }
}
/// Returns the walk count of length k (at most 128).
/// # Safety
/// g is aligned and readable for one graph; out is aligned and writable for one value.
/// Both are nonnull. detail is null or aligned and writable for one complete detail.
/// All regions are separate; each call in progress uses its own detail.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_graphinv_walk_count(
    g: *const RmGraphinvGraph,
    k: u32,
    out: *mut RmGraphinvU128,
    detail: *mut RmGraphinvErrorDetail,
) -> i32 {
    if g.is_null() {
        return finish(Err(null_fault(259, "g")), detail);
    }
    if out.is_null() {
        return finish(Err(null_fault(771, "out")), detail);
    }
    let result = boundary(
        &["g", "k", "out"],
        || {
            // SAFETY: the caller supplies an aligned readable graph, checked nonnull.
            let input = unsafe { g.read() };
            core_fns::charpoly::walk_count(&build(&input)?, k)
        },
        |v| {
            // SAFETY: the caller supplies a separate aligned writable output, checked nonnull.
            unsafe {
                out.write(u128_of(v));
            }
        },
    );
    finish(result, detail)
}
/// Returns the closed walk count of length k (at most 128).
/// # Safety
/// g is aligned and readable for one graph; out is aligned and writable for one value.
/// Both are nonnull. detail is null or aligned and writable for one complete detail.
/// All regions are separate; each call in progress uses its own detail.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_graphinv_closed_walk_count(
    g: *const RmGraphinvGraph,
    k: u32,
    out: *mut RmGraphinvU128,
    detail: *mut RmGraphinvErrorDetail,
) -> i32 {
    if g.is_null() {
        return finish(Err(null_fault(259, "g")), detail);
    }
    if out.is_null() {
        return finish(Err(null_fault(771, "out")), detail);
    }
    let result = boundary(
        &["g", "k", "out"],
        || {
            // SAFETY: the caller supplies an aligned readable graph, checked nonnull.
            let input = unsafe { g.read() };
            core_fns::charpoly::closed_walk_count(&build(&input)?, k)
        },
        |v| {
            // SAFETY: the caller supplies a separate aligned writable output, checked nonnull.
            unsafe {
                out.write(u128_of(v));
            }
        },
    );
    finish(result, detail)
}
include!("generated_forms.rs");
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copy_text_cuts_at_a_character_boundary() {
        let mut dst = [1; 2];
        copy_text(&mut dst, "\u{e9}");
        assert_eq!(dst, [0, 0]);
        let mut dst = [1; 3];
        copy_text(&mut dst, "a\u{e9}");
        assert_eq!(dst, [97, 0, 0]);
    }
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    use ricemath_graph_invariants::spectrum::*;
    type Export<T> = unsafe extern "C" fn(
        *const RmGraphinvGraph,
        *mut T,
        usize,
        *mut usize,
        *mut RmGraphinvErrorDetail,
    ) -> i32;
    type Spectrum<T> = fn(&Graph, &mut [T]) -> Result<usize, Error>;
    macro_rules! spectra {
        ($name:ident, $ty:ty, $($export:ident => $core:ident),*) => {
            fn $name(g: &Graph) {
                let input = graph_of(g); let cases: [(Export<$ty>, Spectrum<$ty>); 4] = [$(($export, $core)),*];
                for (export, core) in cases {
                    let mut actual = [<$ty>::from(17_u8); 32]; let mut expected = actual; let mut count = 99;
                    let n = core(g, &mut expected).unwrap();
                    // SAFETY: separate live buffers provide sufficient capacity.
                    let code = unsafe { export(&raw const input, actual.as_mut_ptr(), 32, &raw mut count, ptr::null_mut()) };
                    assert_eq!((code, count), (0, n)); assert_eq!(actual.map(<$ty>::to_bits), expected.map(<$ty>::to_bits));
                    actual.fill(<$ty>::from(17_u8)); count = 99; let expected = actual;
                    // SAFETY: live output buffers remain valid with a shorter declared length.
                    let code = unsafe { export(&raw const input, actual.as_mut_ptr(), n.saturating_sub(1).min(3), &raw mut count, ptr::null_mut()) };
                    assert_eq!(code, if n == 0 { 0 } else { 513 }); assert_eq!(count, if n == 0 { 0 } else { 99 });
                    assert_eq!(actual.map(<$ty>::to_bits), expected.map(<$ty>::to_bits));
                }
            }
        };
    }
    spectra! { spectra64, f64, rm_graphinv_adjacency_spectrum => adjacency_spectrum, rm_graphinv_laplacian_spectrum => laplacian_spectrum, rm_graphinv_signless_laplacian_spectrum => signless_laplacian_spectrum, rm_graphinv_normalized_laplacian_spectrum => normalized_laplacian_spectrum }
    spectra! { spectra32, f32, rm_graphinv_adjacency_spectrum_f32 => adjacency_spectrum, rm_graphinv_laplacian_spectrum_f32 => laplacian_spectrum, rm_graphinv_signless_laplacian_spectrum_f32 => signless_laplacian_spectrum, rm_graphinv_normalized_laplacian_spectrum_f32 => normalized_laplacian_spectrum }
    macro_rules! case {
        ($test:ident, $export:ident, $expected:expr $(, $arg:expr)*) => {
            #[test] fn $test() {
                let before = graph_of(&Graph::empty(0).unwrap()); let mut out = before;
                // SAFETY: output is writable; input arrays are live or rejected before reading.
                let code = unsafe { $export($($arg,)* &raw mut out, ptr::null_mut()) };
                match $expected {
                    Ok(g) => {
                        assert_eq!((code, out), (0, graph_of(&g))); assert_eq!(build(&out), Ok(g)); spectra64(&g); spectra32(&g);
                    }
                    Err(expected) => { assert_eq!(code, expected); assert_eq!(out, before); }
                }
            }
        };
    }
    case! { zero_vertices, rm_graphinv_graph_empty, Ok(Graph::empty(0).unwrap()), 0 }
    case! { empty, rm_graphinv_graph_empty, Ok(Graph::empty(3).unwrap()), 3 }
    case! { path, rm_graphinv_graph_path, Ok(Graph::path(5).unwrap()), 5 }
    case! { cycle, rm_graphinv_graph_cycle, Ok(Graph::cycle(5).unwrap()), 5 }
    case! { complete, rm_graphinv_graph_complete, Ok(Graph::complete(6).unwrap()), 6 }
    case! { star, rm_graphinv_graph_star, Ok(Graph::star(6).unwrap()), 6 }
    case! { wheel, rm_graphinv_graph_wheel, Ok(Graph::wheel(6).unwrap()), 6 }
    case! { hypercube, rm_graphinv_graph_hypercube, Ok(Graph::hypercube(3).unwrap()), 3 }
    case! { bipartite, rm_graphinv_graph_complete_bipartite, Ok(Graph::complete_bipartite(3, 3).unwrap()), 3, 3 }
    case! { grid, rm_graphinv_graph_grid, Ok(Graph::grid(3, 4).unwrap()), 3, 4 }
    case! { petersen, rm_graphinv_graph_petersen, Ok(Graph::petersen()) }
    case! { edges, rm_graphinv_graph_from_edges, Ok(Graph::path(4).unwrap()), 4, [0, 1, 1, 2, 2, 3].as_ptr(), 3 }
    case! { edges_n, rm_graphinv_graph_from_edges, Err(257), 33, [0, 1].as_ptr(), 1 }
    case! { repeat, rm_graphinv_graph_from_edges, Err(513), 3, [0, 1, 1, 0].as_ptr(), 2 }
    case! { loop_edge, rm_graphinv_graph_from_edges, Err(513), 3, [0, 0].as_ptr(), 1 }
    case! { null_edges, rm_graphinv_graph_from_edges, Err(515), 0, ptr::null(), 0 }
    case! { many_edges, rm_graphinv_graph_from_edges, Err(513), 3, [0, 1].as_ptr(), 497 }
    case! { short_cycle, rm_graphinv_graph_cycle, Err(257), 2 }
    case! { large_bipartite, rm_graphinv_graph_complete_bipartite, Err(257), 20, 20 }
    case! { large_grid, rm_graphinv_graph_grid, Err(257), 5, 7 }
    case! { large_cube, rm_graphinv_graph_hypercube, Err(257), 6 }
    macro_rules! test_case {
        ($name:ident $body:block) => { #[test] fn $name() $body };
    }
    test_case! { spectrum_errors {
        let mut out = [17.0_f64; 32]; let mut count = 99; let mut g = graph_of(&Graph::petersen());
        macro_rules! check {
            ($g:expr, $out:expr, $len:expr, $count:expr, $code:expr) => {{
                // SAFETY: all pointers are null or refer to separate live buffers.
                let code = unsafe { rm_graphinv_adjacency_spectrum($g, $out, $len, $count, ptr::null_mut()) };
                assert_eq!(code, $code);
            }};
        }
        check!(&raw const g, out.as_mut_ptr(), 3, &raw mut count, 513); check!(ptr::null(), out.as_mut_ptr(), 32, &raw mut count, 259);
        check!(&raw const g, ptr::null_mut(), 0, &raw mut count, 515); check!(&raw const g, out.as_mut_ptr(), 32, ptr::null_mut(), 1027);
        g.n = 33; check!(&raw const g, out.as_mut_ptr(), 32, &raw mut count, 257);
        for adjacency in [[2, 0, 0], [8, 0, 0], [1, 0, 0], [0, 0, 1]] {
            g = graph_of(&Graph::empty(2).unwrap()); g.adjacency[..3].copy_from_slice(&adjacency);
            check!(&raw const g, out.as_mut_ptr(), 32, &raw mut count, 257);
        }
        assert_eq!(out.map(f64::to_bits), [17.0_f64.to_bits(); 32]); assert_eq!(count, 99);
    } }
    test_case! { conversions_codes_and_layouts {
        assert_eq!(i128_of(-1), RmGraphinvI128 { lo: u64::MAX, hi: -1 }); assert_eq!(u128_of(1 << 64), RmGraphinvU128 { lo: 0, hi: 1 });
        let p = poly_of(&IntPoly::from_coefficients(&[0, -1, 1]).unwrap()); assert_eq!(p.degree, 2); assert_eq!(p.coefficients[1], i128_of(-1));
        assert!(p.coefficients[3..].iter().all(|v| *v == i128_of(0)));
        let t = tutte_of(&TuttePoly::from_coefficients(2, 1, &[0, 1, 1, 0, 1, 0]).unwrap()); assert_eq!((t.x_degree, t.y_degree), (2, 1));
        for (i, v) in t.coefficients.iter().enumerate() { assert_eq!(*v, u64::from([1, 25, 50].contains(&i))); }
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        let e = Error::InvalidInput { name: "x", reason: "r" }; assert_eq!(error_code(&e, &["a", "x"]), 513); assert_eq!(error_code(&e, &["a"]), 1);
        for (code, name) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"null_pointer"), (4, c"panic"), (5, c"unknown_error"), (257, c"invalid_input"), (99, c"unknown")] {
            // SAFETY: the export returns a static nul-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_graphinv_error_kind_name(code)) }, name); assert_eq!(rm_graphinv_error_kind(code), code & 255);
        }
        // SAFETY: the export returns a static nul-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_graphinv_version()) }.to_str().unwrap(), ricemath_graph_invariants::VERSION); assert_eq!((size_of::<RmGraphinvGraph>(), offset_of!(RmGraphinvGraph, adjacency)), (132, 4));
        assert_eq!((size_of::<RmGraphinvI128>(), offset_of!(RmGraphinvI128, hi)), (16, 8)); assert_eq!((size_of::<RmGraphinvU128>(), offset_of!(RmGraphinvU128, hi)), (16, 8));
        assert_eq!((size_of::<RmGraphinvPoly>(), offset_of!(RmGraphinvPoly, coefficients)), (536, 8)); assert_eq!((size_of::<RmGraphinvTutte>(), offset_of!(RmGraphinvTutte, y_degree), offset_of!(RmGraphinvTutte, coefficients)), (5008, 4, 8));
        assert_eq!((size_of::<RmRatio>(), offset_of!(RmRatio, num), offset_of!(RmRatio, den)), (16, 0, 8));
        let above_f64 = (1_i64 << 53) + 1;
        assert_eq!(i64_to_f64(1_i64 << 53, "x").map(f64::to_bits), Ok(9_007_199_254_740_992.0_f64.to_bits()));
        assert_eq!(error_code(&i64_to_f64(above_f64, "x").unwrap_err(), &["x"]), 257);
        assert_eq!(error_code(&ratio_to_f64(RmRatio { num: above_f64, den: 1 }, "x").unwrap_err(), &["x"]), 257);
        assert_eq!(error_code(&ratio_to_f64(RmRatio { num: 1, den: 0 }, "x").unwrap_err(), &["x"]), 257);
        assert_eq!(error_code(&ratio_to_fraction(RmRatio { num: 1, den: 0 }, "x").unwrap_err(), &["x"]), 257);
        assert_eq!(ratio_to_f64(RmRatio { num: 1, den: 2 }, "x").map(f64::to_bits), Ok(0.5_f64.to_bits()));
        assert_eq!(ratio_of(i64_to_fraction(above_f64)), Ok(RmRatio { num: above_f64, den: 1 }));
        let huge = ricemath_graph_invariants::Fraction::from_int(i128::from(i64::MAX) + 1);
        assert_eq!(error_code(&ratio_of(huge).unwrap_err(), &[]), 2);
        assert_eq!(f64_to_f32(0.5).map(f32::to_bits), Ok(0.5_f32.to_bits()));
        assert_eq!(error_code(&f64_to_f32(1e39).unwrap_err(), &[]), 2);
    } }
    fn dirty_detail() -> RmGraphinvErrorDetail {
        RmGraphinvErrorDetail {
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
    fn check_detail(d: &RmGraphinvErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(
            (d.code, d.set, d.expected, d.found, d.index),
            (code, 0, 0, 0, 0)
        );
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
        for (text, buffer) in [(field, d.field.as_slice()), (reason, d.reason.as_slice())] {
            let mut bytes = text.bytes().chain(core::iter::repeat(0));
            assert!(
                buffer
                    .iter()
                    .all(|b| *b == c_char::from_ne_bytes([bytes.next().unwrap_or(0)]))
            );
        }
    }
    test_case! { detail_layout {
        assert_eq!(size_of::<RmGraphinvErrorDetail>(), 208);
        assert_eq!([offset_of!(RmGraphinvErrorDetail, code), offset_of!(RmGraphinvErrorDetail, set),
            offset_of!(RmGraphinvErrorDetail, expected), offset_of!(RmGraphinvErrorDetail, found),
            offset_of!(RmGraphinvErrorDetail, index), offset_of!(RmGraphinvErrorDetail, expected_value),
            offset_of!(RmGraphinvErrorDetail, found_value), offset_of!(RmGraphinvErrorDetail, field),
            offset_of!(RmGraphinvErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        assert_eq!([RM_GRAPHINV_DETAIL_EXPECTED, RM_GRAPHINV_DETAIL_FOUND, RM_GRAPHINV_DETAIL_INDEX,
            RM_GRAPHINV_DETAIL_EXPECTED_VALUE, RM_GRAPHINV_DETAIL_FOUND_VALUE], [1, 2, 4, 8, 16]);
    } }
    test_case! { core_fault_details_and_text {
        let e = Error::NoValue { reason: "the Jacobi method did not converge" };
        check_detail(&fault_of(&e, &[]).detail(), 2, "", "the Jacobi method did not converge");
        let e = Error::InvalidInput { name: "edges", reason: "an edge is repeated" };
        check_detail(&fault_of(&e, &["n", "edges", "edge_count", "out"]).detail(), 513, "edges", "an edge is repeated");
        check_detail(&fault_of(&e, &["g"]).detail(), 1, "edges", "an edge is repeated");
        for (text, clipped) in [("1234567890123456789012345678901", "1234567890123456789012345678901"),
            ("12345678901234567890123456789012", "1234567890123456789012345678901"),
            ("1234567890123456789012345678901234567890", "1234567890123456789012345678901"),
            ("123456789012345678901234567890é", "123456789012345678901234567890")] {
            let d = Fault { code: 1, field: text, reason: text }.detail();
            check_detail(&d, 1, clipped, text);
            let bytes = d.field.map(|b| b.to_ne_bytes()[0]);
            assert!(core::str::from_utf8(&bytes).is_ok());
        }
        let long = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxé";
        let mut buffer = [0; 128]; copy_text(&mut buffer, long);
        assert!(buffer.iter().take(126).all(|b| *b == c_char::from_ne_bytes(*b"x")));
        assert!(buffer.iter().skip(126).all(|b| *b == 0));
    } }
    macro_rules! detail_spectrum_test {
        ($test:ident, $ty:ty, $adj:ident, $lap:ident) => {
            test_case! { $test {
                for with_detail in [true, false] {
                    for case in 0..3 {
                        let mut d = dirty_detail(); let mut out = [<$ty>::from(17_u8); 32]; let mut count = 99;
                        let mut g = graph_of(&Graph::petersen());
                        if case == 1 { g.n = 33; }
                        let detail = if with_detail { &raw mut d } else { ptr::null_mut() };
                        let code = if case == 2 {
                            // SAFETY: separate live buffers; null count is checked before use.
                            unsafe { $lap(&raw const g, out.as_mut_ptr(), 32, ptr::null_mut(), detail) }
                        } else {
                            // SAFETY: pointers address separate live values of sufficient capacity.
                            unsafe { $adj(&raw const g, out.as_mut_ptr(), if case == 0 { 3 } else { 32 }, &raw mut count, detail) }
                        };
                        let (expected, field, reason) = match case {
                            0 => (513, "out", "must hold at least one value per vertex"),
                            1 => (257, "g", "n must be at most 32"),
                            _ => (1027, "count", "the pointer is null"),
                        };
                        assert_eq!((code, count), (expected, 99));
                        assert_eq!(out.map(<$ty>::to_bits), [<$ty>::from(17_u8).to_bits(); 32]);
                        if with_detail {
                            check_detail(&d, expected, field, reason);
                            g = graph_of(&Graph::petersen());
                            // SAFETY: separate live buffers have sufficient capacity.
                            assert_eq!(unsafe { $adj(&raw const g, out.as_mut_ptr(), 32, &raw mut count, &raw mut d) }, 0);
                            check_detail(&d, 0, "", "");
                        } else { assert_eq!(d, dirty_detail()); }
                    }
                }
            } }
        };
    }
    detail_spectrum_test!(
        detail_spectrum64,
        f64,
        rm_graphinv_adjacency_spectrum,
        rm_graphinv_laplacian_spectrum
    );
    detail_spectrum_test!(
        detail_spectrum32,
        f32,
        rm_graphinv_adjacency_spectrum_f32,
        rm_graphinv_laplacian_spectrum_f32
    );
    test_case! { detail_constructors {
        for with_detail in [true, false] {
            for case in 0..4 {
                let mut d = dirty_detail(); let before = graph_of(&Graph::petersen()); let mut out = before;
                let detail = if with_detail { &raw mut d } else { ptr::null_mut() };
                let code = match case {
                    // SAFETY: output and detail are separate live values.
                    0 => unsafe { rm_graphinv_graph_cycle(2, &raw mut out, detail) },
                    // SAFETY: the edge array, output and detail are separate live values.
                    1 => unsafe { rm_graphinv_graph_from_edges(3, [0, 1, 1, 0].as_ptr(), 2, &raw mut out, detail) },
                    // SAFETY: oversized edge count is rejected before reading the array.
                    2 => unsafe { rm_graphinv_graph_from_edges(3, [0, 1].as_ptr(), 497, &raw mut out, detail) },
                    // SAFETY: null edges are rejected before reading; outputs are separate live values.
                    _ => unsafe { rm_graphinv_graph_from_edges(3, ptr::null(), 0, &raw mut out, detail) },
                };
                let (expected, field, reason) = match case {
                    0 => (257, "n", "a cycle needs at least 3 vertices"),
                    1 => (513, "edges", "an edge is repeated"),
                    2 => (513, "edges", "at most 496 pairs"),
                    _ => (515, "edges", "the pointer is null"),
                };
                assert_eq!((code, out), (expected, before));
                if with_detail {
                    check_detail(&d, expected, field, reason);
                    // SAFETY: output and detail are separate live values.
                    assert_eq!(unsafe { rm_graphinv_graph_cycle(3, &raw mut out, &raw mut d) }, 0);
                    check_detail(&d, 0, "", "");
                } else { assert_eq!(d, dirty_detail()); }
            }
        }
    } }
    #[cfg(feature = "std")]
    test_case! { detail_panic_and_threads {
        let mut d = dirty_detail();
        let result = boundary::<()>(&[], || panic!("test panic"), |()| {});
        assert_eq!(finish(result, &raw mut d), 4);
        check_detail(&d, 4, "", "the library had an internal error");
        std::thread::scope(|scope| {
            let handles = core::array::from_fn::<_, 4, _>(|case| scope.spawn(move || {
                let mut d = dirty_detail(); let mut out = graph_of(&Graph::petersen());
                let mut values = [17.0; 32]; let mut count = 99;
                let code = match case {
                    // SAFETY: each thread owns separate live output and detail.
                    0 => unsafe { rm_graphinv_graph_cycle(2, &raw mut out, &raw mut d) },
                    // SAFETY: each thread owns separate live output and detail.
                    1 => unsafe { rm_graphinv_graph_hypercube(6, &raw mut out, &raw mut d) },
                    // SAFETY: each thread owns separate live output and detail.
                    2 => unsafe { rm_graphinv_graph_grid(5, 7, &raw mut out, &raw mut d) },
                    _ => {
                        let mut narrow = [17.0_f32; 32];
                        // SAFETY: each thread owns separate live graph, values, count and detail.
                        let code = unsafe { rm_graphinv_adjacency_spectrum_f32(&raw const out, narrow.as_mut_ptr(), 3, &raw mut count, &raw mut d) };
                        assert_eq!(code, 513);
                        check_detail(&d, code, "out", "must hold at least one value per vertex");
                        d = dirty_detail();
                        // SAFETY: each thread owns separate live graph, values, count and detail.
                        unsafe { rm_graphinv_adjacency_spectrum(&raw const out, values.as_mut_ptr(), 3, &raw mut count, &raw mut d) }
                    }
                };
                let (expected, field, reason) = match case {
                    0 => (257, "n", "a cycle needs at least 3 vertices"),
                    1 => (257, "d", "must be at most 5"),
                    2 => (257, "r", "r * c must be at most MAX_VERTICES"),
                    _ => (513, "out", "must hold at least one value per vertex"),
                };
                assert_eq!(code, expected); check_detail(&d, code, field, reason);
            }));
            for handle in handles { handle.join().unwrap(); }
        });
    } }
    type GraphExport<T> =
        unsafe extern "C" fn(*const RmGraphinvGraph, *mut T, *mut RmGraphinvErrorDetail) -> i32;
    type Core = fn(usize) -> Result<u128, Error>;
    type Family =
        unsafe extern "C" fn(usize, *mut RmGraphinvU128, *mut RmGraphinvErrorDetail) -> i32;
    fn call<T>(
        export: GraphExport<T>,
        g: *const RmGraphinvGraph,
        out: *mut T,
        d: *mut RmGraphinvErrorDetail,
    ) -> i32 {
        // SAFETY: each caller passes null or pointers to separate live values.
        unsafe { export(g, out, d) }
    }
    fn call_family(
        export: Family,
        n: usize,
        out: *mut RmGraphinvU128,
        d: *mut RmGraphinvErrorDetail,
    ) -> i32 {
        // SAFETY: each caller passes null or pointers to separate live values.
        unsafe { export(n, out, d) }
    }
    fn same<T: Copy + core::fmt::Debug + PartialEq>(
        export: GraphExport<T>,
        g: &Graph,
        marker: T,
        expected: Result<T, Error>,
    ) {
        let input = graph_of(g);
        let mut out = marker;
        let code = call(export, &raw const input, &raw mut out, ptr::null_mut());
        match expected {
            Ok(v) => assert_eq!((code, out), (0, v)),
            Err(e) => assert_eq!((code, out), (error_code(&e, &["g", "out"]), marker)),
        }
    }
    fn poly_marker() -> RmGraphinvPoly {
        RmGraphinvPoly {
            degree: 99,
            ..poly_of(&IntPoly::from_coefficients(&[0]).unwrap())
        }
    }
    fn zero_tutte() -> TuttePoly {
        TuttePoly::from_coefficients(0, 0, &[0]).unwrap()
    }
    fn tutte_marker() -> RmGraphinvTutte {
        RmGraphinvTutte {
            x_degree: 99,
            ..tutte_of(&zero_tutte())
        }
    }
    fn polys(g: &Graph) {
        use ricemath_graph_invariants::{charpoly, chromatic, independence, matching};
        let m = poly_marker();
        let p = |r: IntPoly| Ok(poly_of(&r));
        same(
            rm_graphinv_characteristic_polynomial,
            g,
            m,
            charpoly::characteristic_polynomial(g).and_then(p),
        );
        same(
            rm_graphinv_laplacian_characteristic_polynomial,
            g,
            m,
            charpoly::laplacian_characteristic_polynomial(g).and_then(p),
        );
        same(
            rm_graphinv_chromatic_polynomial,
            g,
            m,
            p(chromatic::chromatic_polynomial(g)),
        );
        same(
            rm_graphinv_matching_polynomial,
            g,
            m,
            p(matching::matching_polynomial(g)),
        );
        same(
            rm_graphinv_independence_polynomial,
            g,
            m,
            p(independence::independence_polynomial(g)),
        );
        same(
            rm_graphinv_clique_polynomial,
            g,
            m,
            p(independence::clique_polynomial(g)),
        );
        same(
            rm_graphinv_tutte_polynomial,
            g,
            tutte_marker(),
            ricemath_graph_invariants::tutte::tutte_polynomial(g).map(|t| tutte_of(&t)),
        );
    }
    fn integers(g: &Graph) {
        use ricemath_graph_invariants::{chromatic, independence, matching, metric, trees};
        let ok = |v: usize| Ok::<usize, Error>(v);
        same(
            rm_graphinv_chromatic_number,
            g,
            99,
            ok(chromatic::chromatic_number(g)),
        );
        same(
            rm_graphinv_independence_number,
            g,
            99,
            ok(independence::independence_number(g)),
        );
        same(
            rm_graphinv_clique_number,
            g,
            99,
            ok(independence::clique_number(g)),
        );
        same(
            rm_graphinv_component_count,
            g,
            99,
            ok(metric::component_count(g)),
        );
        same(rm_graphinv_diameter, g, 99, metric::diameter(g));
        same(rm_graphinv_radius, g, 99, metric::radius(g));
        same(rm_graphinv_girth, g, 99, metric::girth(g));
        same(
            rm_graphinv_triangle_count,
            g,
            99,
            Ok(metric::triangle_count(g)),
        );
        same(rm_graphinv_wiener_index, g, 99, metric::wiener_index(g));
        same(
            rm_graphinv_perfect_matching_count,
            g,
            u128_of(99),
            Ok(u128_of(matching::perfect_matching_count(g))),
        );
        same(
            rm_graphinv_spanning_tree_count,
            g,
            u128_of(99),
            trees::spanning_tree_count(g).map(u128_of),
        );
    }
    test_case! { exact_graph_functions {
        let graphs = [Graph::path(4).unwrap(), Graph::cycle(5).unwrap(), Graph::complete(4).unwrap(), Graph::petersen(),
            Graph::complete_bipartite(3, 3).unwrap(), Graph::empty(3).unwrap(), Graph::empty(0).unwrap()];
        for g in &graphs { polys(g); integers(g); }
    } }
    test_case! { exact_family_counts {
        use ricemath_graph_invariants::families::*;
        let cases: [(Family, Core, usize); 5] = [
            (rm_graphinv_labeled_graph_count, labeled_graph_count, 17), (rm_graphinv_connected_labeled_graph_count, connected_labeled_graph_count, 17),
            (rm_graphinv_labeled_tree_count, labeled_tree_count, 29), (rm_graphinv_unlabeled_graph_count, unlabeled_graph_count, 17),
            (rm_graphinv_unlabeled_tree_count, unlabeled_tree_count, 85)];
        for (export, core, limit) in cases {
            for n in (0..=16).chain([limit - 1, limit]) {
                let marker = u128_of(7); let mut out = marker;
                let code = call_family(export, n, &raw mut out, ptr::null_mut());
                match core(n) { Ok(v) => assert_eq!((code, out), (0, u128_of(v))), Err(_) => assert_eq!((code, out), (257, marker)) }
            }
            assert_eq!(call_family(export, 3, ptr::null_mut(), ptr::null_mut()), 515);
        }
    } }
    test_case! { exact_special_cases_and_nulls {
        let (empty, k8, k32) = (graph_of(&Graph::empty(0).unwrap()), graph_of(&Graph::complete(8).unwrap()), graph_of(&Graph::complete(32).unwrap()));
        let (k3, c3) = (graph_of(&Graph::complete(3).unwrap()), graph_of(&Graph::cycle(3).unwrap()));
        let (mut p, mut t, mut k, mut w, mut u) = (poly_marker(), tutte_marker(), 99usize, 99u64, u128_of(99));
        let n = ptr::null_mut();
        assert_eq!(call(rm_graphinv_diameter, &raw const empty, &raw mut k, n), 2);
        assert_eq!(call(rm_graphinv_radius, &raw const empty, &raw mut k, n), 2);
        assert_eq!(call(rm_graphinv_girth, &raw const empty, &raw mut k, n), 2);
        assert_eq!(call(rm_graphinv_wiener_index, &raw const empty, &raw mut w, n), 2);
        assert_eq!(call(rm_graphinv_tutte_polynomial, &raw const k8, &raw mut t, n), 257);
        assert_eq!(call(rm_graphinv_spanning_tree_count, &raw const k32, &raw mut u, n), 2);
        assert_eq!(call(rm_graphinv_laplacian_characteristic_polynomial, &raw const k32, &raw mut p, n), 2);
        assert_eq!((k, w, u, p, t), (99, 99, u128_of(99), poly_marker(), tutte_marker()));
        assert_eq!(call(rm_graphinv_chromatic_polynomial, &raw const k3, &raw mut p, n), 0);
        assert_eq!(p.degree, 3); assert_eq!(p.coefficients[..4], [i128_of(0), i128_of(2), i128_of(-3), i128_of(1)]);
        assert_eq!(p.coefficients[2].hi, -1);
        assert_eq!(call(rm_graphinv_tutte_polynomial, &raw const c3, &raw mut t, n), 0);
        for (i, v) in t.coefficients.iter().enumerate() { assert_eq!(*v, u64::from([1, 25, 50].contains(&i))); }
        assert_eq!(call(rm_graphinv_chromatic_number, ptr::null(), &raw mut k, n), 259);
        assert_eq!(call(rm_graphinv_chromatic_number, &raw const k3, ptr::null_mut(), n), 515);
        assert_eq!(call(rm_graphinv_triangle_count, ptr::null(), &raw mut w, n), 259);
        assert_eq!(call(rm_graphinv_spanning_tree_count, &raw const k3, ptr::null_mut(), n), 515);
        assert_eq!(call(rm_graphinv_matching_polynomial, ptr::null(), &raw mut p, n), 259);
        assert_eq!(call(rm_graphinv_tutte_polynomial, &raw const k3, ptr::null_mut(), n), 515);
    } }
    test_case! { exact_details {
        let (empty, k8, k3) = (graph_of(&Graph::empty(0).unwrap()), graph_of(&Graph::complete(8).unwrap()), graph_of(&Graph::complete(3).unwrap()));
        for with_detail in [true, false] {
            let mut d = dirty_detail(); let detail = if with_detail { &raw mut d } else { ptr::null_mut() };
            let (mut u, mut t, mut k) = (u128_of(5), tutte_marker(), 5usize);
            let codes = [call_family(rm_graphinv_labeled_graph_count, 17, &raw mut u, detail),
                call(rm_graphinv_tutte_polynomial, &raw const k8, &raw mut t, detail),
                call(rm_graphinv_diameter, &raw const empty, &raw mut k, detail),
                call(rm_graphinv_chromatic_number, &raw const k3, ptr::null_mut(), detail)];
            assert_eq!(codes, [257, 257, 2, 515]); assert_eq!((u, t, k), (u128_of(5), tutte_marker(), 5));
            if !with_detail { assert_eq!(d, dirty_detail()); }
        }
        let expected = [(257, "n", "n is above the largest value of this function"), (257, "g", "must have at most MAX_TUTTE_EDGES edges"),
            (2, "", "the graph has no vertices"), (515, "out", "the pointer is null")];
        let (mut u, mut t, mut k) = (u128_of(5), tutte_marker(), 5usize); let mut d = dirty_detail();
        for (case, (code, field, reason)) in expected.into_iter().enumerate() {
            let actual = match case {
                0 => call_family(rm_graphinv_labeled_graph_count, 17, &raw mut u, &raw mut d),
                1 => call(rm_graphinv_tutte_polynomial, &raw const k8, &raw mut t, &raw mut d),
                2 => call(rm_graphinv_diameter, &raw const empty, &raw mut k, &raw mut d),
                _ => call(rm_graphinv_chromatic_number, &raw const k3, ptr::null_mut(), &raw mut d),
            };
            assert_eq!(actual, code); check_detail(&d, code, field, reason); d = dirty_detail();
        }
    } }
    #[test]
    fn copy_text_cuts_at_a_char_boundary_with_final_nul() {
        // "aé" is 3 bytes; a buffer of 3 leaves room for 2 bytes, which cuts inside "é".
        let a = c_char::from_ne_bytes(*b"a");
        let b = c_char::from_ne_bytes(*b"b");
        let mut buf = [c_char::MAX; 3];
        copy_text(&mut buf, "a\u{e9}");
        assert_eq!(buf, [a, 0, 0]);
        let mut buf = [c_char::MAX; 4];
        copy_text(&mut buf, "a\u{e9}");
        assert_eq!(buf[3], 0);
        assert_eq!(buf[0], a);
        let mut buf = [c_char::MAX; 2];
        copy_text(&mut buf, "\u{e9}");
        assert_eq!(buf, [0, 0]);
        let mut buf = [c_char::MAX; 3];
        copy_text(&mut buf, "abc");
        assert_eq!(buf, [a, b, 0]);
    }
    // Given valid core inputs, C exports preserve exact bits for both ABI names.
    // When calls fail or out is null, details identify the full code and field.
    macro_rules! new_export_test {
        ($test:ident, $name:ident, $twin:ident, $ty:ty, $good:expr, $bad:expr, $want:expr, $code:expr, $field:literal, $marker:expr) => {
            test_case! { $test {
                for export in [$name, $twin] {
                    let mut out: $ty = $marker; let mut d = dirty_detail();
                    // SAFETY: input, output and detail are separate live values.
                    assert_eq!(unsafe { export($good, &raw mut out, &raw mut d) }, 0);
                    assert_eq!(out, $want); check_detail(&d, 0, "", ""); let before = out;
                    // SAFETY: invalid input is rejected; output and detail are writable.
                    assert_eq!(unsafe { export($bad, &raw mut out, &raw mut d) }, $code);
                    assert_eq!(out, before); assert_eq!(d.code, $code);
                    assert_eq!(d.field, Fault { code: $code, field: $field, reason: "" }.detail().field);
                    // SAFETY: null output is rejected before access.
                    assert_eq!(unsafe { export($good, ptr::null_mut(), &raw mut d) }, 515);
                    check_detail(&d, 515, "out", "the pointer is null");
                }
            } }
        };
    }
    new_export_test! { line_graph_exports, rm_graphinv_line_graph, rm_graphinv_line_graph_f32, RmGraphinvGraph, &graph_of(&Graph::path(5).unwrap()), &graph_of(&Graph::complete(9).unwrap()), graph_of(&core_fns::chromatic::line_graph(&Graph::path(5).unwrap()).unwrap()), 257, "g", graph_of(&Graph::empty(32).unwrap()) }
    new_export_test! { chromatic_index_exports, rm_graphinv_chromatic_index, rm_graphinv_chromatic_index_f32, usize, &graph_of(&Graph::cycle(5).unwrap()), &graph_of(&Graph::complete(9).unwrap()), core_fns::chromatic::chromatic_index(&Graph::cycle(5).unwrap()).unwrap(), 257, "g", usize::MAX }
    new_export_test! { acyclic_orientation_exports, rm_graphinv_acyclic_orientation_count, rm_graphinv_acyclic_orientation_count_f32, RmGraphinvU128, &graph_of(&Graph::complete(3).unwrap()), &RmGraphinvGraph { n: 33, adjacency: [0; 32] }, u128_of( core_fns::chromatic::acyclic_orientation_count(&Graph::complete(3).unwrap()).unwrap() ), 257, "g", u128_of(99) }
    new_export_test! { labeled_rooted_tree_count_exports, rm_graphinv_labeled_rooted_tree_count, rm_graphinv_labeled_rooted_tree_count_f32, RmGraphinvU128, 3, 28, u128_of(core_fns::families::labeled_rooted_tree_count(3).unwrap()), 257, "n", u128_of(99) }
    new_export_test! { labeled_forest_count_exports, rm_graphinv_labeled_forest_count, rm_graphinv_labeled_forest_count_f32, RmGraphinvU128, 3, 29, u128_of(core_fns::families::labeled_forest_count(3).unwrap()), 257, "n", u128_of(99) }
    new_export_test! { unlabeled_rooted_tree_count_exports, rm_graphinv_unlabeled_rooted_tree_count, rm_graphinv_unlabeled_rooted_tree_count_f32, RmGraphinvU128, 3, 85, u128_of(core_fns::families::unlabeled_rooted_tree_count(3).unwrap()), 257, "n", u128_of(99) }
    new_export_test! { unlabeled_connected_graph_count_exports, rm_graphinv_unlabeled_connected_graph_count, rm_graphinv_unlabeled_connected_graph_count_f32, RmGraphinvU128, 3, 17, u128_of(core_fns::families::unlabeled_connected_graph_count(3).unwrap()), 257, "n", u128_of(99) }
    new_export_test! { unlabeled_forest_count_exports, rm_graphinv_unlabeled_forest_count, rm_graphinv_unlabeled_forest_count_f32, RmGraphinvU128, 3, 85, u128_of(core_fns::families::unlabeled_forest_count(3).unwrap()), 257, "n", u128_of(99) }
    new_export_test! { labeled_even_graph_count_exports, rm_graphinv_labeled_even_graph_count, rm_graphinv_labeled_even_graph_count_f32, RmGraphinvU128, 3, 18, u128_of(core_fns::families::labeled_even_graph_count(3).unwrap()), 257, "n", u128_of(99) }
    test_case! { proper_colouring_exports {
        let graph = Graph::path(3).unwrap(); let g = graph_of(&graph);
        for export in [rm_graphinv_proper_colouring_count, rm_graphinv_proper_colouring_count_f32] {
            let mut out = u128_of(99); let mut d = dirty_detail();
            // SAFETY: graph, output and detail are separate live values.
            assert_eq!(unsafe { export(&raw const g, 3, &raw mut out, &raw mut d) }, 0);
            assert_eq!(out, u128_of(core_fns::chromatic::proper_colouring_count(&graph, 3).unwrap()));
            check_detail(&d, 0, "", ""); let before = out;
            let large = graph_of(&Graph::empty(32).unwrap());
            // SAFETY: graph, output and detail are separate live values.
            assert_eq!(unsafe { export(&raw const large, u32::MAX, &raw mut out, &raw mut d) }, 2);
            assert_eq!(out, before); assert_eq!(d.code, 2); assert_eq!(d.field, [0; 32]);
            // SAFETY: null output is rejected before access.
            assert_eq!(unsafe { export(&raw const g, 3, ptr::null_mut(), &raw mut d) }, 771);
            check_detail(&d, 771, "out", "the pointer is null");
            // SAFETY: null graph is rejected before access.
            assert_eq!(unsafe { export(ptr::null(), 3, &raw mut out, &raw mut d) }, 259);
            check_detail(&d, 259, "g", "the pointer is null"); assert_eq!(out, before);
        }
    } }
    new_export_test! { labeled_bicoloured_graph_count_exports, rm_graphinv_labeled_bicoloured_graph_count, rm_graphinv_labeled_bicoloured_graph_count_f32, RmGraphinvU128, 3, 21, u128_of(core_fns::families::labeled_bicoloured_graph_count(3).unwrap()), 257, "n", u128_of(99) }
    new_export_test! { domination_polynomial_exports, rm_graphinv_domination_polynomial, rm_graphinv_domination_polynomial_f32, RmGraphinvPoly, &graph_of(&Graph::path(4).unwrap()), &graph_of(&Graph::empty(32).unwrap()), poly_of(&core_fns::independence::domination_polynomial(&Graph::path(4).unwrap()).unwrap()), 257, "g", poly_of(&core_fns::independence::independence_polynomial(&Graph::empty(0).unwrap())) }
    new_export_test! { domination_number_exports, rm_graphinv_domination_number, rm_graphinv_domination_number_f32, usize, &graph_of(&Graph::path(4).unwrap()), &graph_of(&Graph::empty(32).unwrap()), core_fns::independence::domination_number(&Graph::path(4).unwrap()).unwrap(), 257, "g", 99 }
    new_export_test! { independent_domination_number_exports, rm_graphinv_independent_domination_number, rm_graphinv_independent_domination_number_f32, usize, &graph_of(&Graph::path(4).unwrap()), &RmGraphinvGraph { n: 33, adjacency: [0; 32] }, core_fns::independence::independent_domination_number(&Graph::path(4).unwrap()), 257, "g", 99 }
    new_export_test! { vertex_cover_number_exports, rm_graphinv_vertex_cover_number, rm_graphinv_vertex_cover_number_f32, usize, &graph_of(&Graph::path(4).unwrap()), &RmGraphinvGraph { n: 33, adjacency: [0; 32] }, core_fns::independence::vertex_cover_number(&Graph::path(4).unwrap()), 257, "g", 99 }
    new_export_test! { matching_number_exports, rm_graphinv_matching_number, rm_graphinv_matching_number_f32, usize, &graph_of(&Graph::path(4).unwrap()), &RmGraphinvGraph { n: 33, adjacency: [0; 32] }, core_fns::matching::matching_number(&Graph::path(4).unwrap()), 257, "g", 99 }
    new_export_test! { hosoya_index_exports, rm_graphinv_hosoya_index, rm_graphinv_hosoya_index_f32, RmGraphinvU128, &graph_of(&Graph::path(4).unwrap()), &RmGraphinvGraph { n: 33, adjacency: [0; 32] }, u128_of(core_fns::matching::hosoya_index(&Graph::path(4).unwrap())), 257, "g", u128_of(99) }
    new_export_test! { edge_cover_number_exports, rm_graphinv_edge_cover_number, rm_graphinv_edge_cover_number_f32, usize, &graph_of(&Graph::path(4).unwrap()), &graph_of(&Graph::empty(1).unwrap()), core_fns::matching::edge_cover_number(&Graph::path(4).unwrap()).unwrap(), 2, "", 99 }
    // Given metric and Tutte inputs, both ABI names preserve exact values and error outputs.
    new_export_test! { center_exports, rm_graphinv_center, rm_graphinv_center_f32, u32, &graph_of(&Graph::path(4).unwrap()), &graph_of(&Graph::empty(0).unwrap()), core_fns::metric::center(&Graph::path(4).unwrap()).unwrap(), 2, "", 99 }
    new_export_test! { periphery_exports, rm_graphinv_periphery, rm_graphinv_periphery_f32, u32, &graph_of(&Graph::path(4).unwrap()), &graph_of(&Graph::empty(2).unwrap()), core_fns::metric::periphery(&Graph::path(4).unwrap()).unwrap(), 2, "", 99 }
    new_export_test! { is_bipartite_exports, rm_graphinv_is_bipartite, rm_graphinv_is_bipartite_f32, i32, &graph_of(&Graph::path(4).unwrap()), &RmGraphinvGraph { n: 33, adjacency: [0; 32] }, i32::from(core_fns::metric::is_bipartite(&Graph::path(4).unwrap())), 257, "g", 99 }
    new_export_test! { odd_girth_exports, rm_graphinv_odd_girth, rm_graphinv_odd_girth_f32, usize, &graph_of(&Graph::cycle(5).unwrap()), &graph_of(&Graph::path(4).unwrap()), core_fns::metric::odd_girth(&Graph::cycle(5).unwrap()).unwrap(), 2, "", 99 }
    new_export_test! { hyper_wiener_index_exports, rm_graphinv_hyper_wiener_index, rm_graphinv_hyper_wiener_index_f32, u64, &graph_of(&Graph::path(3).unwrap()), &graph_of(&Graph::empty(0).unwrap()), core_fns::metric::hyper_wiener_index(&Graph::path(3).unwrap()).unwrap(), 2, "", 99 }
    new_export_test! { degree_distance_exports, rm_graphinv_degree_distance, rm_graphinv_degree_distance_f32, u64, &graph_of(&Graph::path(3).unwrap()), &graph_of(&Graph::empty(2).unwrap()), core_fns::metric::degree_distance(&Graph::path(3).unwrap()).unwrap(), 2, "", 99 }
    new_export_test! { gutman_index_exports, rm_graphinv_gutman_index, rm_graphinv_gutman_index_f32, u64, &graph_of(&Graph::path(3).unwrap()), &graph_of(&Graph::empty(2).unwrap()), core_fns::metric::gutman_index(&Graph::path(3).unwrap()).unwrap(), 2, "", 99 }
    new_export_test! { flow_polynomial_exports, rm_graphinv_flow_polynomial, rm_graphinv_flow_polynomial_f32, RmGraphinvPoly, &graph_of(&Graph::cycle(5).unwrap()), &graph_of(&Graph::complete(8).unwrap()), poly_of(&core_fns::tutte::flow_polynomial(&Graph::cycle(5).unwrap()).unwrap()), 257, "g", poly_of(&IntPoly::from_coefficients(&[99]).unwrap()) }
    new_export_test! { reliability_polynomial_exports, rm_graphinv_reliability_polynomial, rm_graphinv_reliability_polynomial_f32, RmGraphinvPoly, &graph_of(&Graph::path(4).unwrap()), &graph_of(&Graph::complete(8).unwrap()), poly_of(&core_fns::tutte::reliability_polynomial(&Graph::path(4).unwrap()).unwrap()), 257, "g", poly_of(&IntPoly::from_coefficients(&[99]).unwrap()) }
    test_case! { eccentricity_exports {
        let graph = Graph::path(4).unwrap(); let g = graph_of(&graph);
        for export in [rm_graphinv_eccentricity, rm_graphinv_eccentricity_f32] {
            let mut out = 99; let mut d = dirty_detail();
            // SAFETY: all arguments are separate live values.
            assert_eq!(unsafe { export(&raw const g, 0, &raw mut out, &raw mut d) }, 0);
            assert_eq!(out, core_fns::metric::eccentricity(&graph, 0).unwrap());
            for (input, v, code, field) in [(&g, 4, 513, "v"), (&graph_of(&Graph::empty(2).unwrap()), 0, 2, "")] {
                let before = out;
                // SAFETY: invalid inputs are rejected before output is written.
                assert_eq!(unsafe { export(input, v, &raw mut out, &raw mut d) }, code);
                assert_eq!(out, before); assert_eq!(d.code, code);
                assert_eq!(d.field, Fault { code, field, reason: "" }.detail().field);
            }
            // SAFETY: null output is rejected before use.
            assert_eq!(unsafe { export(&raw const g, 0, ptr::null_mut(), &raw mut d) }, 771);
            check_detail(&d, 771, "out", "the pointer is null");
        }
    } }
    test_case! { maximum_matching_exports {
        for export in [rm_graphinv_maximum_matching, rm_graphinv_maximum_matching_f32] {
            for graph in [Graph::path(4).unwrap(), Graph::empty(0).unwrap(), Graph::empty(4).unwrap(), Graph::path(32).unwrap()] {
                let g = graph_of(&graph); let mut out = [[99; 2]; 17]; let mut count = 99;
                let mut expected = out; let n = core_fns::matching::maximum_matching(&graph, &mut expected).unwrap();
                let mut d = dirty_detail();
                // SAFETY: buffer holds 17 pairs; graph, count and detail are separate.
                assert_eq!(unsafe { export(&raw const g, out.as_mut_ptr().cast(), 17, &raw mut count, &raw mut d) }, 0);
                assert_eq!(count, n); assert_eq!(out, expected);
                if graph.order() >= 2 {
                    let before = out; let old_count = count;
                    // SAFETY: short buffer is rejected before writes.
                    assert_eq!(unsafe { export(&raw const g, out.as_mut_ptr().cast(), 0, &raw mut count, &raw mut d) }, 513);
                    assert_eq!(out, before); assert_eq!(count, old_count);
                    check_detail(&d, 513, "out", "must hold at least order / 2 pairs");
                }
                // SAFETY: null buffer is rejected even for an empty graph.
                assert_eq!(unsafe { export(&raw const g, ptr::null_mut(), 0, &raw mut count, &raw mut d) }, 515);
                check_detail(&d, 515, "out", "the pointer is null");
                // SAFETY: null count is rejected before writes.
                assert_eq!(unsafe { export(&raw const g, out.as_mut_ptr().cast(), 17, ptr::null_mut(), &raw mut d) }, 1027);
                check_detail(&d, 1027, "count", "the pointer is null");
            }
        }
    } }
    #[test]
    fn copy_text_handles_zero_capacity_and_four_byte_utf8_boundaries() {
        // Given each capacity, when copying UTF-8, then only complete characters fit.
        for (capacity, expected) in [
            (0, ""),
            (1, ""),
            (2, "a"),
            (3, "a"),
            (4, "a"),
            (5, "a"),
            (6, "a💡"),
            (7, "a💡z"),
            (8, "a💡z"),
        ] {
            let mut storage = [c_char::MAX; 8];
            let buffer = storage.get_mut(..capacity).unwrap();
            copy_text(buffer, "a💡z");
            for (actual, expected) in buffer
                .iter()
                .zip(expected.bytes().chain(core::iter::repeat(0)))
            {
                assert_eq!(actual.to_ne_bytes(), [expected]);
            }
            if let Some(last) = buffer.last() {
                assert_eq!(*last, 0);
            }
            assert!(storage.iter().skip(capacity).all(|&v| v == c_char::MAX));
        }
    }
}
