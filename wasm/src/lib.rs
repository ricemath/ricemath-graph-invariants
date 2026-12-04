//! Numbered WebAssembly calls over the C library. One instance per thread; a panic is a trap.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_graph_invariants_capi::{
    self as capi, RmGraphinvErrorDetail, RmGraphinvGraph, RmGraphinvI128, RmGraphinvPoly,
    RmGraphinvTutte, RmGraphinvU128,
};
/// Malformed numbered call, before entering the C library.
pub const RM_GRAPHINV_WASM_BAD_CALL: i32 = 100;
fn clear_detail() -> RmGraphinvErrorDetail {
    let mut d = capi::fault_of(
        &ricemath_graph_invariants::Error::NoValue { reason: "" },
        &[],
    )
    .detail();
    d.code = 0;
    d
}
trait Words {
    fn zero() -> Self;
    fn words(&self, out: &mut Vec<u64>);
}
macro_rules! output {
    ($ty:ty, $zero:expr, $v:ident, $out:ident, $body:block) => {
        impl Words for $ty {
            fn zero() -> Self { $zero }
            fn words(&$v, $out: &mut Vec<u64>) $body
        }
    };
}
output! { RmGraphinvGraph, RmGraphinvGraph { n: 0, adjacency: [0; 32] }, self, out, {
    out.push(u64::from(self.n)); out.extend(self.adjacency.map(u64::from));
} }
output! { RmGraphinvPoly, RmGraphinvPoly { degree: 0, coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33] }, self, out, {
    out.push(u64::from(self.degree));
    for c in self.coefficients.iter().take(self.degree as usize + 1) { out.extend([c.lo, u64::from_ne_bytes(c.hi.to_ne_bytes())]); }
} }
output! { RmGraphinvTutte, RmGraphinvTutte { x_degree: 0, y_degree: 0, coefficients: [0; 625] }, self, out, {
    out.extend([u64::from(self.x_degree), u64::from(self.y_degree)]);
    for row in self.coefficients.chunks(25).take(self.x_degree as usize + 1) { out.extend(row.iter().take(self.y_degree as usize + 1)); }
} }
output! { RmGraphinvU128, RmGraphinvU128 { lo: 0, hi: 0 }, self, out, { out.extend([self.lo, self.hi]); } }
output! { usize, 0, self, out, { out.push(u64::try_from(*self).unwrap_or(0)); } }
output! { u64, 0, self, out, { out.push(*self); } }
fn run<T: Words>(
    out: &mut Vec<u64>,
    detail: &mut RmGraphinvErrorDetail,
    action: impl FnOnce(*mut T, *mut RmGraphinvErrorDetail) -> i32,
) -> i32 {
    let mut value = T::zero();
    let code = action(&raw mut value, detail);
    if code == 0 {
        value.words(out);
    }
    code
}
fn word(args: &[u32], i: usize) -> usize {
    args.get(i).copied().unwrap_or(0) as usize
}
fn graph(args: &[u32]) -> RmGraphinvGraph {
    RmGraphinvGraph {
        n: args.first().copied().unwrap_or(0),
        adjacency: core::array::from_fn(|i| args.get(i + 1).copied().unwrap_or(0)),
    }
}
macro_rules! invoke {
    (plain, $c:ident, ($($arg:expr),*), $s:ident, $o:ident, $d:ident) => {
        // SAFETY: arguments are live and validated; run supplies separate aligned output/detail values.
        run($o, $d, |v, d| unsafe { capi::$c($($arg,)* v, d) })
    };
    (spectrum, $c:ident, ($a:expr), $s:ident, $o:ident, $d:ident, $f:ident) => {{
        let g = graph($a); let mut count = 0;
        if $s {
            let mut values = [0.0_f32; 32];
            // SAFETY: separate live buffers hold all at most 32 returned values; C caps out_len at 32.
            let code = unsafe { capi::$f(&raw const g, values.as_mut_ptr(), word($a, 33), &raw mut count, $d) };
            if code == 0 { $o.extend(values.iter().take(count).map(|v| f64::from(*v).to_bits())); } code
        } else {
            let mut values = [0.0_f64; 32];
            // SAFETY: separate live buffers hold all at most 32 returned values; C caps out_len at 32.
            let code = unsafe { capi::$c(&raw const g, values.as_mut_ptr(), word($a, 33), &raw mut count, $d) };
            if code == 0 { $o.extend(values.iter().take(count).map(|v| v.to_bits())); } code
        }
    }};
}
macro_rules! functions {
    ($a:ident, $g:ident, $pairs:ident; $($id:literal $name:literal $kind:ident $c:ident ($($arg:expr),*) $( $f:ident)?;)*) => {
        /// C function names without the prefix, in header order.
        pub const FUNCTION_NAMES: [&CStr; 72] = [$($name),*, c"signless_laplacian_characteristic_polynomial", c"distance_characteristic_polynomial", c"seidel_characteristic_polynomial", c"walk_count", c"closed_walk_count", c"line_graph", c"chromatic_index", c"acyclic_orientation_count", c"proper_colouring_count", c"labeled_rooted_tree_count", c"labeled_forest_count", c"unlabeled_rooted_tree_count", c"unlabeled_connected_graph_count", c"unlabeled_forest_count", c"labeled_even_graph_count", c"labeled_bicoloured_graph_count", c"domination_polynomial", c"domination_number", c"independent_domination_number", c"vertex_cover_number", c"matching_number", c"maximum_matching", c"hosoya_index", c"edge_cover_number", c"eccentricity", c"center", c"periphery", c"is_bipartite", c"odd_girth", c"hyper_wiener_index", c"degree_distance", c"gutman_index", c"flow_polynomial", c"reliability_polynomial"];
        /// Calls a numbered C export, packing success as u64 words and forwarding C error details.
        /// Malformed arguments return 100, with empty results and the fault text in detail.
        pub fn call(function: u32, single: bool, $a: &[u32], out: &mut Vec<u64>, detail: &mut RmGraphinvErrorDetail) -> i32 {
            out.clear();
            if function >= 38 { return extended(function, single, $a, out, detail); }
            let expected = match function {
                0..=6 | 33..=37 => 1, 7 | 8 => 2, 9 => 0, 10 => 2 + 2 * word($a, 1).min(497),
                11..=14 => 34, 15..=32 => 33, _ => usize::MAX,
            };
            let reason = match function {
                38.. => "unknown function number", 10 if word($a, 1) > 496 => "at most 496 edge pairs",
                _ if single && !(11..=14).contains(&function) => "single precision requires a spectrum",
                _ if $a.len() != expected => "wrong argument count", _ => "",
            };
            if !reason.is_empty() {
                *detail = clear_detail(); detail.code = RM_GRAPHINV_WASM_BAD_CALL;
                for (slot, byte) in detail.reason.iter_mut().zip(reason.bytes()) { *slot = c_char::from_ne_bytes([byte]); }
                return RM_GRAPHINV_WASM_BAD_CALL;
            }
            let $g = graph($a);
            let $pairs: Vec<usize> = if function == 10 { $a.iter().skip(2).map(|v| *v as usize).collect() } else { Vec::new() };
            match function { $($id => invoke!($kind, $c, ($($arg),*), single, out, detail $(, $f)?),)* _ => RM_GRAPHINV_WASM_BAD_CALL }
        }
    };
}
functions! { args, g, pairs;
    0 c"graph_empty" plain rm_graphinv_graph_empty (word(args, 0));
    1 c"graph_path" plain rm_graphinv_graph_path (word(args, 0));
    2 c"graph_cycle" plain rm_graphinv_graph_cycle (word(args, 0));
    3 c"graph_complete" plain rm_graphinv_graph_complete (word(args, 0));
    4 c"graph_star" plain rm_graphinv_graph_star (word(args, 0));
    5 c"graph_wheel" plain rm_graphinv_graph_wheel (word(args, 0));
    6 c"graph_hypercube" plain rm_graphinv_graph_hypercube (word(args, 0));
    7 c"graph_complete_bipartite" plain rm_graphinv_graph_complete_bipartite (word(args, 0), word(args, 1));
    8 c"graph_grid" plain rm_graphinv_graph_grid (word(args, 0), word(args, 1));
    9 c"graph_petersen" plain rm_graphinv_graph_petersen ();
    10 c"graph_from_edges" plain rm_graphinv_graph_from_edges (word(args, 0), pairs.as_ptr(), word(args, 1));
    11 c"adjacency_spectrum" spectrum rm_graphinv_adjacency_spectrum (args) rm_graphinv_adjacency_spectrum_f32;
    12 c"laplacian_spectrum" spectrum rm_graphinv_laplacian_spectrum (args) rm_graphinv_laplacian_spectrum_f32;
    13 c"signless_laplacian_spectrum" spectrum rm_graphinv_signless_laplacian_spectrum (args) rm_graphinv_signless_laplacian_spectrum_f32;
    14 c"normalized_laplacian_spectrum" spectrum rm_graphinv_normalized_laplacian_spectrum (args) rm_graphinv_normalized_laplacian_spectrum_f32;
    15 c"characteristic_polynomial" plain rm_graphinv_characteristic_polynomial (&raw const g);
    16 c"laplacian_characteristic_polynomial" plain rm_graphinv_laplacian_characteristic_polynomial (&raw const g);
    17 c"chromatic_polynomial" plain rm_graphinv_chromatic_polynomial (&raw const g);
    18 c"matching_polynomial" plain rm_graphinv_matching_polynomial (&raw const g);
    19 c"independence_polynomial" plain rm_graphinv_independence_polynomial (&raw const g);
    20 c"clique_polynomial" plain rm_graphinv_clique_polynomial (&raw const g);
    21 c"tutte_polynomial" plain rm_graphinv_tutte_polynomial (&raw const g);
    22 c"chromatic_number" plain rm_graphinv_chromatic_number (&raw const g);
    23 c"independence_number" plain rm_graphinv_independence_number (&raw const g);
    24 c"clique_number" plain rm_graphinv_clique_number (&raw const g);
    25 c"component_count" plain rm_graphinv_component_count (&raw const g);
    26 c"diameter" plain rm_graphinv_diameter (&raw const g);
    27 c"radius" plain rm_graphinv_radius (&raw const g);
    28 c"girth" plain rm_graphinv_girth (&raw const g);
    29 c"triangle_count" plain rm_graphinv_triangle_count (&raw const g);
    30 c"wiener_index" plain rm_graphinv_wiener_index (&raw const g);
    31 c"perfect_matching_count" plain rm_graphinv_perfect_matching_count (&raw const g);
    32 c"spanning_tree_count" plain rm_graphinv_spanning_tree_count (&raw const g);
    33 c"labeled_graph_count" plain rm_graphinv_labeled_graph_count (word(args, 0));
    34 c"connected_labeled_graph_count" plain rm_graphinv_connected_labeled_graph_count (word(args, 0));
    35 c"labeled_tree_count" plain rm_graphinv_labeled_tree_count (word(args, 0));
    36 c"unlabeled_graph_count" plain rm_graphinv_unlabeled_graph_count (word(args, 0));
    37 c"unlabeled_tree_count" plain rm_graphinv_unlabeled_tree_count (word(args, 0));
}
trait Packed {
    fn packed(self, out: &mut Vec<u64>) -> Result<(), ricemath_graph_invariants::Error>;
}
impl<T: Packed> Packed for Result<T, ricemath_graph_invariants::Error> {
    fn packed(self, out: &mut Vec<u64>) -> Result<(), ricemath_graph_invariants::Error> {
        self?.packed(out)
    }
}
macro_rules! packed {
    ($ty:ty, $v:ident, $convert:expr) => {
        impl Packed for $ty {
            fn packed(self, out: &mut Vec<u64>) -> Result<(), ricemath_graph_invariants::Error> {
                let $v = self;
                $convert.words(out);
                Ok(())
            }
        }
    };
}
packed!(usize, v, v);
packed!(u32, v, u64::from(v));
packed!(u64, v, v);
packed!(bool, v, u64::from(v));
packed!(u128, v, capi::u128_of(v));
packed!(ricemath_graph_invariants::IntPoly, v, capi::poly_of(&v));
packed!(ricemath_graph_invariants::Graph, v, capi::graph_of(&v));
impl Packed for Vec<[usize; 2]> {
    fn packed(self, out: &mut Vec<u64>) -> Result<(), ricemath_graph_invariants::Error> {
        out.push(u64::try_from(self.len()).unwrap_or(0));
        out.extend(
            self.into_iter()
                .flatten()
                .map(|v| u64::try_from(v).unwrap_or(0)),
        );
        Ok(())
    }
}
fn extended(
    function: u32,
    single: bool,
    args: &[u32],
    out: &mut Vec<u64>,
    detail: &mut RmGraphinvErrorDetail,
) -> i32 {
    use ricemath_graph_invariants::{self as f, Error};
    let expected = match function {
        38 => 33,
        39 => 33,
        40 => 33,
        41 => 34,
        42 => 34,
        43 => 33,
        44 => 33,
        45 => 33,
        46 => 34,
        47 => 1,
        48 => 1,
        49 => 1,
        50 => 1,
        51 => 1,
        52 => 1,
        53 => 1,
        54 => 33,
        55 => 33,
        56 => 33,
        57 => 33,
        58 => 33,
        59 => 33,
        60 => 33,
        61 => 33,
        62 => 34,
        63 => 33,
        64 => 33,
        65 => 33,
        66 => 33,
        67 => 33,
        68 => 33,
        69 => 33,
        70 => 33,
        71 => 33,
        _ => usize::MAX,
    };
    if single || args.len() != expected {
        *detail = clear_detail();
        detail.code = RM_GRAPHINV_WASM_BAD_CALL;
        for (slot, byte) in detail.reason.iter_mut().zip(b"invalid extended call") {
            *slot = c_char::from_ne_bytes([*byte]);
        }
        return RM_GRAPHINV_WASM_BAD_CALL;
    }
    let result = (|| -> Result<(), Error> {
        let g = if args.len() >= 33 {
            capi::build(&graph(args))?
        } else {
            f::Graph::empty(0)?
        };
        match function {
            38 => f::charpoly::signless_laplacian_characteristic_polynomial(&g).packed(out),
            39 => f::charpoly::distance_characteristic_polynomial(&g).packed(out),
            40 => f::charpoly::seidel_characteristic_polynomial(&g).packed(out),
            41 => {
                f::charpoly::walk_count(&g, u32::try_from(word(args, 33)).unwrap_or(0)).packed(out)
            }
            42 => f::charpoly::closed_walk_count(&g, u32::try_from(word(args, 33)).unwrap_or(0))
                .packed(out),
            43 => f::chromatic::line_graph(&g).packed(out),
            44 => f::chromatic::chromatic_index(&g).packed(out),
            45 => f::chromatic::acyclic_orientation_count(&g).packed(out),
            46 => {
                f::chromatic::proper_colouring_count(&g, u32::try_from(word(args, 33)).unwrap_or(0))
                    .packed(out)
            }
            47 => f::families::labeled_rooted_tree_count(word(args, 0)).packed(out),
            48 => f::families::labeled_forest_count(word(args, 0)).packed(out),
            49 => f::families::unlabeled_rooted_tree_count(word(args, 0)).packed(out),
            50 => f::families::unlabeled_connected_graph_count(word(args, 0)).packed(out),
            51 => f::families::unlabeled_forest_count(word(args, 0)).packed(out),
            52 => f::families::labeled_even_graph_count(word(args, 0)).packed(out),
            53 => f::families::labeled_bicoloured_graph_count(word(args, 0)).packed(out),
            54 => f::independence::domination_polynomial(&g).packed(out),
            55 => f::independence::domination_number(&g).packed(out),
            56 => f::independence::independent_domination_number(&g).packed(out),
            57 => f::independence::vertex_cover_number(&g).packed(out),
            58 => f::matching::matching_number(&g).packed(out),
            59 => {
                let mut edges = [[0; 2]; 16];
                let count = f::matching::maximum_matching(&g, &mut edges)?;
                edges.iter().take(count).copied().collect::<Vec<_>>()
            }
            .packed(out),
            60 => f::matching::hosoya_index(&g).packed(out),
            61 => f::matching::edge_cover_number(&g).packed(out),
            62 => f::metric::eccentricity(&g, word(args, 33)).packed(out),
            63 => f::metric::center(&g).packed(out),
            64 => f::metric::periphery(&g).packed(out),
            65 => f::metric::is_bipartite(&g).packed(out),
            66 => f::metric::odd_girth(&g).packed(out),
            67 => f::metric::hyper_wiener_index(&g).packed(out),
            68 => f::metric::degree_distance(&g).packed(out),
            69 => f::metric::gutman_index(&g).packed(out),
            70 => f::tutte::flow_polynomial(&g).packed(out),
            71 => f::tutte::reliability_polynomial(&g).packed(out),
            _ => Err(Error::NoValue {
                reason: "unknown function",
            }),
        }
    })();
    match result {
        Ok(()) => {
            *detail = clear_detail();
            0
        }
        Err(e) => {
            *detail = capi::fault_of(&e, &["g", "k", "v", "n"]).detail();
            out.clear();
            detail.code
        }
    }
}
struct State {
    args: Vec<u32>,
    out: Vec<u64>,
    detail: RmGraphinvErrorDetail,
}
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), out: Vec::new(), detail: clear_detail() }); }
fn state_call(function: u32, single: bool) -> i32 {
    STATE.with_borrow_mut(|s| call(function, single, &s.args, &mut s.out, &mut s.detail))
}
fn address<T>(ptr: *const T) -> u32 {
    u32::try_from(ptr as usize & 0xffff_ffff).unwrap_or(0)
}
fn kind_name(code: i32) -> *const c_char {
    if code == RM_GRAPHINV_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        capi::rm_graphinv_error_kind_name(code)
    }
}
macro_rules! export {
    ($($doc:literal $name:ident ($($arg:ident: $ty:ty),*) -> $ret:ty $body:block)*) => {
        $(#[doc = $doc] #[unsafe(no_mangle)] pub extern "C" fn $name($($arg: $ty),*) -> $ret $body)*
    };
}
export! {
    "Resizes and zeros the u32 arguments; returns their address." rm_graphinv_wasm_args(count: u32) -> u32 {
        STATE.with_borrow_mut(|s| { s.args.resize(count as usize, 0); s.args.fill(0); address(s.args.as_ptr()) })
    }
    "Runs a numbered call in f64 precision." rm_graphinv_wasm_call(function: u32) -> i32 { state_call(function, false) }
    "Runs a numbered spectrum call in f32 precision." rm_graphinv_wasm_call_f32(function: u32) -> i32 { state_call(function, true) }
    "Returns the result address." rm_graphinv_wasm_result_ptr() -> u32 { STATE.with_borrow(|s| address(s.out.as_ptr())) }
    "Returns the result length in u64 words." rm_graphinv_wasm_result_len() -> u32 { STATE.with_borrow(|s| u32::try_from(s.out.len()).unwrap_or(0)) }
    "Returns the last call's error-detail address." rm_graphinv_wasm_detail_ptr() -> u32 { STATE.with_borrow(|s| address(&raw const s.detail)) }
    "Returns the number of callable functions." rm_graphinv_wasm_function_count() -> u32 { 72 }
    "Returns a static C function name, or zero for an unknown number." rm_graphinv_wasm_function_name(function: u32) -> u32 { FUNCTION_NAMES.get(function as usize).map_or(0, |s| address(s.as_ptr())) }
    "Returns a static C error-kind name." rm_graphinv_wasm_kind_name(code: i32) -> u32 { address(kind_name(code)) }
    "Returns the static core version text." rm_graphinv_wasm_version() -> u32 { address(capi::rm_graphinv_version()) }
}
#[cfg(test)]
mod tests {
    use super::*;
    use capi::graph_of;
    macro_rules! case { ($name:ident $body:block) => { #[test] fn $name() $body }; }
    case! { bad_calls_and_exact_high_word {
        let mut out = vec![99]; let mut d = clear_detail();
        for (number, single, args) in [(999, false, vec![]), (15, false, vec![0; 32]), (15, true, vec![0; 33]), (10, false, vec![5, 497])] {
            assert_eq!(call(number, single, &args, &mut out, &mut d), 100);
            assert_eq!(out, []); assert_eq!(d.code, 100); assert!(d.field.iter().all(|b| *b == 0)); assert_ne!(d.reason[0], 0);
        }
        assert_eq!(call(33, false, &[16], &mut out, &mut d), 0);
        assert_eq!(out, [0, 1 << 56]); assert_eq!(d.code, 0);
    }
    }
    case! { c_errors_are_forwarded {
        macro_rules! fault {
            ($number:literal, $args:expr, $expected:literal, $c:ident($($arg:expr),*)) => {{
                let mut value = <_ as Words>::zero(); let mut direct = clear_detail(); let mut d = clear_detail(); let mut out = vec![99];
                // SAFETY: inputs and output/detail are separate live values with the required capacity.
                assert_eq!(unsafe { capi::$c($($arg,)* &raw mut value, &raw mut direct) }, $expected);
                assert_eq!(call($number, false, $args, &mut out, &mut d), $expected); assert_detail(&d, &direct); assert_eq!(out, []);
            }};
        }
        let mut g = RmGraphinvGraph { n: 33, adjacency: [0; 32] };
        let mut args = vec![0; 33]; args[0] = 33;
        fault!(26, &args, 257, rm_graphinv_diameter(&raw const g));
        g.n = 0; args[0] = 0; fault!(26, &args, 2, rm_graphinv_diameter(&raw const g));
        fault!(33, &[17], 257, rm_graphinv_labeled_graph_count(17));
        let g = graph_of(&ricemath_graph_invariants::Graph::petersen()); let mut values = [0.0; 32];
        let mut args = vec![g.n]; args.extend(g.adjacency); args.push(9);
        fault!(11, &args, 513, rm_graphinv_adjacency_spectrum(&raw const g, values.as_mut_ptr(), 9));
    } }
    macro_rules! check {
        ($id:literal, $args:expr, $c:ident($($arg:expr),*), $ty:ty, $v:ident, $expected:expr) => {{
            let mut $v = <$ty as Words>::zero(); let mut d = clear_detail(); let mut out = vec![99];
            // SAFETY: arguments and separate live output/detail values have the C types and capacity.
            assert_eq!(unsafe { capi::$c($($arg,)* &raw mut $v, &raw mut d) }, 0);
            assert_eq!(call($id, false, $args, &mut out, &mut d), 0);
            assert_eq!(out, $expected); assert_detail(&d, &clear_detail());
            assert_eq!(FUNCTION_NAMES[$id].to_bytes(), stringify!($c).strip_prefix("rm_graphinv_").unwrap().as_bytes());
        }};
    }
    case! { every_number_matches_direct_c {
        let g = graph_of(&ricemath_graph_invariants::Graph::petersen());
        let args: Vec<u32> = core::iter::once(g.n).chain(g.adjacency).collect();
        check!(0, &[5], rm_graphinv_graph_empty(5), RmGraphinvGraph, v, core::iter::once(u64::from(v.n)).chain(v.adjacency.map(u64::from)).collect::<Vec<_>>());
        check!(1, &[5], rm_graphinv_graph_path(5), RmGraphinvGraph, v, core::iter::once(u64::from(v.n)).chain(v.adjacency.map(u64::from)).collect::<Vec<_>>());
        check!(2, &[5], rm_graphinv_graph_cycle(5), RmGraphinvGraph, v, core::iter::once(u64::from(v.n)).chain(v.adjacency.map(u64::from)).collect::<Vec<_>>());
        check!(3, &[5], rm_graphinv_graph_complete(5), RmGraphinvGraph, v, core::iter::once(u64::from(v.n)).chain(v.adjacency.map(u64::from)).collect::<Vec<_>>());
        check!(4, &[5], rm_graphinv_graph_star(5), RmGraphinvGraph, v, core::iter::once(u64::from(v.n)).chain(v.adjacency.map(u64::from)).collect::<Vec<_>>());
        check!(5, &[5], rm_graphinv_graph_wheel(5), RmGraphinvGraph, v, core::iter::once(u64::from(v.n)).chain(v.adjacency.map(u64::from)).collect::<Vec<_>>());
        check!(6, &[3], rm_graphinv_graph_hypercube(3), RmGraphinvGraph, v, core::iter::once(u64::from(v.n)).chain(v.adjacency.map(u64::from)).collect::<Vec<_>>());
        check!(7, &[3, 4], rm_graphinv_graph_complete_bipartite(3, 4), RmGraphinvGraph, v, core::iter::once(u64::from(v.n)).chain(v.adjacency.map(u64::from)).collect::<Vec<_>>());
        check!(8, &[3, 4], rm_graphinv_graph_grid(3, 4), RmGraphinvGraph, v, core::iter::once(u64::from(v.n)).chain(v.adjacency.map(u64::from)).collect::<Vec<_>>());
        check!(9, &[], rm_graphinv_graph_petersen(), RmGraphinvGraph, v, core::iter::once(u64::from(v.n)).chain(v.adjacency.map(u64::from)).collect::<Vec<_>>());
        check!(10, &[5, 5, 0, 1, 1, 2, 2, 3, 3, 4, 4, 0], rm_graphinv_graph_from_edges(5, [0, 1, 1, 2, 2, 3, 3, 4, 4, 0].as_ptr(), 5), RmGraphinvGraph, v, core::iter::once(u64::from(v.n)).chain(v.adjacency.map(u64::from)).collect::<Vec<_>>());
        check!(15, &args, rm_graphinv_characteristic_polynomial(&raw const g), RmGraphinvPoly, v, core::iter::once(u64::from(v.degree)).chain(v.coefficients[..=v.degree as usize].iter().flat_map(|c| [c.lo, u64::from_ne_bytes(c.hi.to_ne_bytes())])).collect::<Vec<_>>());
        check!(16, &args, rm_graphinv_laplacian_characteristic_polynomial(&raw const g), RmGraphinvPoly, v, core::iter::once(u64::from(v.degree)).chain(v.coefficients[..=v.degree as usize].iter().flat_map(|c| [c.lo, u64::from_ne_bytes(c.hi.to_ne_bytes())])).collect::<Vec<_>>());
        check!(17, &args, rm_graphinv_chromatic_polynomial(&raw const g), RmGraphinvPoly, v, core::iter::once(u64::from(v.degree)).chain(v.coefficients[..=v.degree as usize].iter().flat_map(|c| [c.lo, u64::from_ne_bytes(c.hi.to_ne_bytes())])).collect::<Vec<_>>());
        check!(18, &args, rm_graphinv_matching_polynomial(&raw const g), RmGraphinvPoly, v, core::iter::once(u64::from(v.degree)).chain(v.coefficients[..=v.degree as usize].iter().flat_map(|c| [c.lo, u64::from_ne_bytes(c.hi.to_ne_bytes())])).collect::<Vec<_>>());
        check!(19, &args, rm_graphinv_independence_polynomial(&raw const g), RmGraphinvPoly, v, core::iter::once(u64::from(v.degree)).chain(v.coefficients[..=v.degree as usize].iter().flat_map(|c| [c.lo, u64::from_ne_bytes(c.hi.to_ne_bytes())])).collect::<Vec<_>>());
        check!(20, &args, rm_graphinv_clique_polynomial(&raw const g), RmGraphinvPoly, v, core::iter::once(u64::from(v.degree)).chain(v.coefficients[..=v.degree as usize].iter().flat_map(|c| [c.lo, u64::from_ne_bytes(c.hi.to_ne_bytes())])).collect::<Vec<_>>());
        check!(21, &args, rm_graphinv_tutte_polynomial(&raw const g), RmGraphinvTutte, v, core::iter::once(u64::from(v.x_degree)).chain([u64::from(v.y_degree)]).chain((0..=v.x_degree as usize).flat_map(|x| (0..=v.y_degree as usize).map(move |y| v.coefficients[x * 25 + y]))).collect::<Vec<_>>());
        check!(22, &args, rm_graphinv_chromatic_number(&raw const g), usize, v, [u64::try_from(v).unwrap()]);
        check!(23, &args, rm_graphinv_independence_number(&raw const g), usize, v, [u64::try_from(v).unwrap()]);
        check!(24, &args, rm_graphinv_clique_number(&raw const g), usize, v, [u64::try_from(v).unwrap()]);
        check!(25, &args, rm_graphinv_component_count(&raw const g), usize, v, [u64::try_from(v).unwrap()]);
        check!(26, &args, rm_graphinv_diameter(&raw const g), usize, v, [u64::try_from(v).unwrap()]);
        check!(27, &args, rm_graphinv_radius(&raw const g), usize, v, [u64::try_from(v).unwrap()]);
        check!(28, &args, rm_graphinv_girth(&raw const g), usize, v, [u64::try_from(v).unwrap()]);
        check!(29, &args, rm_graphinv_triangle_count(&raw const g), u64, v, [v]);
        check!(30, &args, rm_graphinv_wiener_index(&raw const g), u64, v, [v]);
        check!(31, &args, rm_graphinv_perfect_matching_count(&raw const g), RmGraphinvU128, v, [v.lo, v.hi]);
        check!(32, &args, rm_graphinv_spanning_tree_count(&raw const g), RmGraphinvU128, v, [v.lo, v.hi]);
        check!(33, &[5], rm_graphinv_labeled_graph_count(5), RmGraphinvU128, v, [v.lo, v.hi]);
        check!(34, &[5], rm_graphinv_connected_labeled_graph_count(5), RmGraphinvU128, v, [v.lo, v.hi]);
        check!(35, &[5], rm_graphinv_labeled_tree_count(5), RmGraphinvU128, v, [v.lo, v.hi]);
        check!(36, &[5], rm_graphinv_unlabeled_graph_count(5), RmGraphinvU128, v, [v.lo, v.hi]);
        check!(37, &[5], rm_graphinv_unlabeled_tree_count(5), RmGraphinvU128, v, [v.lo, v.hi]);
    } }
    case! { spectra_both_precisions {
        macro_rules! spectra_check {
            ($id:literal, $c:ident, $ty:ty, $single:literal) => {{
                let g = graph_of(&ricemath_graph_invariants::Graph::petersen()); let mut v = [<$ty>::from(0_u8); 32]; let mut count = 0;
                let mut d = clear_detail(); let mut out = vec![];
                let mut args: Vec<u32> = core::iter::once(g.n).chain(g.adjacency).collect(); args.push(32);
                // SAFETY: separate live buffers hold the declared 32 values.
                let code = unsafe { capi::$c(&raw const g, v.as_mut_ptr(), 32, &raw mut count, &raw mut d) };
                assert_eq!(code, 0); assert_eq!(call($id, $single, &args, &mut out, &mut d), 0);
                assert_eq!(out, v[..count].iter().map(|x| f64::from(*x).to_bits()).collect::<Vec<_>>());
            }};
        }
        spectra_check!(11, rm_graphinv_adjacency_spectrum, f64, false);
        spectra_check!(11, rm_graphinv_adjacency_spectrum_f32, f32, true);
        spectra_check!(12, rm_graphinv_laplacian_spectrum, f64, false);
        spectra_check!(12, rm_graphinv_laplacian_spectrum_f32, f32, true);
        spectra_check!(13, rm_graphinv_signless_laplacian_spectrum, f64, false);
        spectra_check!(13, rm_graphinv_signless_laplacian_spectrum_f32, f32, true);
        spectra_check!(14, rm_graphinv_normalized_laplacian_spectrum, f64, false);
        spectra_check!(14, rm_graphinv_normalized_laplacian_spectrum_f32, f32, true);
    } }
    case! { state_and_metadata {
        assert_eq!(rm_graphinv_wasm_function_count(), 72); assert_eq!(rm_graphinv_wasm_function_name(72), 0);
        // SAFETY: the C library and kind_name return live static nul-terminated strings.
        assert_eq!(unsafe { CStr::from_ptr(kind_name(100)) }, c"bad_call");
        // SAFETY: the C library returns a live static nul-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(kind_name(257)) }, c"invalid_input");
        // SAFETY: the C library returns a live static nul-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(capi::rm_graphinv_version()) }.to_str().unwrap(), ricemath_graph_invariants::VERSION);
        rm_graphinv_wasm_args(1); STATE.with_borrow_mut(|s| s.args[0] = 16);
        assert_eq!(rm_graphinv_wasm_call(33), 0); assert_eq!(rm_graphinv_wasm_result_len(), 2);
        STATE.with_borrow(|s| { assert_eq!(s.out, [0, 1 << 56]); assert_detail(&s.detail, &clear_detail()); });
        assert_eq!(rm_graphinv_wasm_call_f32(33), 100); assert_eq!(rm_graphinv_wasm_result_len(), 0);
        rm_graphinv_wasm_args(1); STATE.with_borrow(|s| assert_eq!(s.args, [0]));
        std::thread::spawn(|| { rm_graphinv_wasm_args(2); STATE.with_borrow(|s| assert_eq!(s.args, [0, 0])); }).join().unwrap();
        STATE.with_borrow(|s| assert_eq!(s.args, [0]));
    } }
    fn assert_detail(a: &RmGraphinvErrorDetail, b: &RmGraphinvErrorDetail) {
        assert_eq!(a, b);
    }
}
