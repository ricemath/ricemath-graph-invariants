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
    RmGraphinvErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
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
output!(
    RmGraphinvGraph,
    RmGraphinvGraph {
        n: 0,
        adjacency: [0; 32]
    },
    self,
    out,
    {
        out.push(u64::from(self.n));
        out.extend(self.adjacency.map(u64::from));
    }
);
output!(
    RmGraphinvPoly,
    RmGraphinvPoly {
        degree: 0,
        coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33]
    },
    self,
    out,
    {
        out.push(u64::from(self.degree));
        for c in self.coefficients.iter().take(self.degree as usize + 1) {
            out.extend([c.lo, u64::from_ne_bytes(c.hi.to_ne_bytes())]);
        }
    }
);
output!(
    RmGraphinvTutte,
    RmGraphinvTutte {
        x_degree: 0,
        y_degree: 0,
        coefficients: [0; 625]
    },
    self,
    out,
    {
        out.extend([u64::from(self.x_degree), u64::from(self.y_degree)]);
        for row in self
            .coefficients
            .chunks(25)
            .take(self.x_degree as usize + 1)
        {
            out.extend(row.iter().take(self.y_degree as usize + 1));
        }
    }
);
output!(
    RmGraphinvU128,
    RmGraphinvU128 { lo: 0, hi: 0 },
    self,
    out,
    {
        out.extend([self.lo, self.hi]);
    }
);
output!(usize, 0, self, out, {
    out.push(u64::try_from(*self).unwrap_or(0));
});
output!(u64, 0, self, out, {
    out.push(*self);
});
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
    (one, $c:ident, $a:ident, $s:ident, $o:ident, $d:ident) => {
        // SAFETY: run supplies separate aligned live output and detail values.
        run($o, $d, |v, d| unsafe { capi::$c(word($a, 0), v, d) })
    };
    (two, $c:ident, $a:ident, $s:ident, $o:ident, $d:ident) => {
        // SAFETY: run supplies separate aligned live output and detail values.
        run($o, $d, |v, d| unsafe { capi::$c(word($a, 0), word($a, 1), v, d) })
    };
    (none, $c:ident, $a:ident, $s:ident, $o:ident, $d:ident) => {
        // SAFETY: run supplies separate aligned live output and detail values.
        run($o, $d, |v, d| unsafe { capi::$c(v, d) })
    };
    (graph, $c:ident, $a:ident, $s:ident, $o:ident, $d:ident) => {
        // SAFETY: input is a live graph; run supplies separate output and detail.
        run($o, $d, |v, d| unsafe { capi::$c(&graph($a), v, d) })
    };
    (edges, $c:ident, $a:ident, $s:ident, $o:ident, $d:ident) => {{
        let pairs: Vec<usize> = $a.iter().skip(2).map(|v| *v as usize).collect();
        // SAFETY: argument validation checked the complete edge array; run supplies separate outputs.
        run($o, $d, |v, d| unsafe { capi::$c(word($a, 0), pairs.as_ptr(), word($a, 1), v, d) })
    }};
    (spectrum, $c:ident, $a:ident, $s:ident, $o:ident, $d:ident, $f:ident) => {{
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
    ($($id:literal $name:literal $kind:ident $c:ident $( $f:ident)?;)*) => {
        /// C function names without the prefix, in header order.
        pub const FUNCTION_NAMES: [&CStr; 38] = [$($name),*];
        fn dispatch(function: u32, single: bool, args: &[u32], out: &mut Vec<u64>, detail: &mut RmGraphinvErrorDetail) -> i32 {
            match function { $($id => invoke!($kind, $c, args, single, out, detail $(, $f)?),)* _ => RM_GRAPHINV_WASM_BAD_CALL }
        }
    };
}
functions! {
    0 c"graph_empty" one rm_graphinv_graph_empty;
    1 c"graph_path" one rm_graphinv_graph_path;
    2 c"graph_cycle" one rm_graphinv_graph_cycle;
    3 c"graph_complete" one rm_graphinv_graph_complete;
    4 c"graph_star" one rm_graphinv_graph_star;
    5 c"graph_wheel" one rm_graphinv_graph_wheel;
    6 c"graph_hypercube" one rm_graphinv_graph_hypercube;
    7 c"graph_complete_bipartite" two rm_graphinv_graph_complete_bipartite;
    8 c"graph_grid" two rm_graphinv_graph_grid;
    9 c"graph_petersen" none rm_graphinv_graph_petersen;
    10 c"graph_from_edges" edges rm_graphinv_graph_from_edges;
    11 c"adjacency_spectrum" spectrum rm_graphinv_adjacency_spectrum rm_graphinv_adjacency_spectrum_f32;
    12 c"laplacian_spectrum" spectrum rm_graphinv_laplacian_spectrum rm_graphinv_laplacian_spectrum_f32;
    13 c"signless_laplacian_spectrum" spectrum rm_graphinv_signless_laplacian_spectrum rm_graphinv_signless_laplacian_spectrum_f32;
    14 c"normalized_laplacian_spectrum" spectrum rm_graphinv_normalized_laplacian_spectrum rm_graphinv_normalized_laplacian_spectrum_f32;
    15 c"characteristic_polynomial" graph rm_graphinv_characteristic_polynomial;
    16 c"laplacian_characteristic_polynomial" graph rm_graphinv_laplacian_characteristic_polynomial;
    17 c"chromatic_polynomial" graph rm_graphinv_chromatic_polynomial;
    18 c"matching_polynomial" graph rm_graphinv_matching_polynomial;
    19 c"independence_polynomial" graph rm_graphinv_independence_polynomial;
    20 c"clique_polynomial" graph rm_graphinv_clique_polynomial;
    21 c"tutte_polynomial" graph rm_graphinv_tutte_polynomial;
    22 c"chromatic_number" graph rm_graphinv_chromatic_number;
    23 c"independence_number" graph rm_graphinv_independence_number;
    24 c"clique_number" graph rm_graphinv_clique_number;
    25 c"component_count" graph rm_graphinv_component_count;
    26 c"diameter" graph rm_graphinv_diameter;
    27 c"radius" graph rm_graphinv_radius;
    28 c"girth" graph rm_graphinv_girth;
    29 c"triangle_count" graph rm_graphinv_triangle_count;
    30 c"wiener_index" graph rm_graphinv_wiener_index;
    31 c"perfect_matching_count" graph rm_graphinv_perfect_matching_count;
    32 c"spanning_tree_count" graph rm_graphinv_spanning_tree_count;
    33 c"labeled_graph_count" one rm_graphinv_labeled_graph_count;
    34 c"connected_labeled_graph_count" one rm_graphinv_connected_labeled_graph_count;
    35 c"labeled_tree_count" one rm_graphinv_labeled_tree_count;
    36 c"unlabeled_graph_count" one rm_graphinv_unlabeled_graph_count;
    37 c"unlabeled_tree_count" one rm_graphinv_unlabeled_tree_count;
}
/// Calls a numbered C export and packs successful results as u64 words.
/// Malformed calls return 100; C errors and their complete details pass through unchanged.
pub fn call(
    function: u32,
    single: bool,
    args: &[u32],
    out: &mut Vec<u64>,
    detail: &mut RmGraphinvErrorDetail,
) -> i32 {
    out.clear();
    let expected = match function {
        0..=6 | 33..=37 => 1,
        7 | 8 => 2,
        9 => 0,
        10 => 2 + 2 * word(args, 1).min(497),
        11..=14 => 34,
        15..=32 => 33,
        _ => usize::MAX,
    };
    let reason = if function > 37 {
        "unknown function number"
    } else if single && !(11..=14).contains(&function) {
        "single precision requires a spectrum"
    } else if function == 10 && word(args, 1) > 496 {
        "at most 496 edge pairs"
    } else if args.len() != expected {
        "wrong argument count"
    } else {
        ""
    };
    if !reason.is_empty() {
        *detail = clear_detail();
        detail.code = RM_GRAPHINV_WASM_BAD_CALL;
        for (slot, byte) in detail.reason.iter_mut().zip(reason.bytes()) {
            *slot = c_char::from_ne_bytes([byte]);
        }
        return RM_GRAPHINV_WASM_BAD_CALL;
    }
    dispatch(function, single, args, out, detail)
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
    "Returns the number of callable functions." rm_graphinv_wasm_function_count() -> u32 { 38 }
    "Returns a static C function name, or zero for an unknown number." rm_graphinv_wasm_function_name(function: u32) -> u32 { FUNCTION_NAMES.get(function as usize).map_or(0, |s| address(s.as_ptr())) }
    "Returns a static C error-kind name." rm_graphinv_wasm_kind_name(code: i32) -> u32 { address(kind_name(code)) }
    "Returns the static core version text." rm_graphinv_wasm_version() -> u32 { address(capi::rm_graphinv_version()) }
}
#[cfg(test)]
mod tests {
    use super::*;
    use capi::{
        graph_of, rm_graphinv_adjacency_spectrum, rm_graphinv_diameter,
        rm_graphinv_labeled_graph_count,
    };
    macro_rules! case { ($name:ident $body:block) => { #[test] fn $name() $body }; }
    case! { bad_calls_and_exact_high_word {
        let mut out = vec![99]; let mut d = clear_detail();
        for (number, single, args) in [(38, false, vec![]), (15, false, vec![0; 32]), (15, true, vec![0; 33]), (10, false, vec![5, 497])] {
            assert_eq!(call(number, single, &args, &mut out, &mut d), 100);
            assert_eq!(out, []); assert_eq!(d.code, 100); assert!(d.field.iter().all(|b| *b == 0)); assert_ne!(d.reason[0], 0);
        }
        assert_eq!(call(33, false, &[16], &mut out, &mut d), 0);
        assert_eq!(out, [0, 1 << 56]); assert_eq!(d.code, 0);
    }
    }
    case! { c_errors_are_forwarded {
        let mut out = vec![99]; let mut d = clear_detail();
        let mut graph = vec![0; 33]; graph[0] = 33;
        let mut g = RmGraphinvGraph { n: 33, adjacency: [0; 32] }; let mut value = 0; let mut direct = clear_detail();
        // SAFETY: graph, output and detail are separate live values.
        assert_eq!(unsafe { rm_graphinv_diameter(&raw const g, &raw mut value, &raw mut direct) }, 257);
        assert_eq!(call(26, false, &graph, &mut out, &mut d), 257); assert_detail(&d, &direct); assert_eq!(out, []);
        g.n = 0; graph[0] = 0;
        // SAFETY: graph, output and detail are separate live values.
        assert_eq!(unsafe { rm_graphinv_diameter(&raw const g, &raw mut value, &raw mut direct) }, 2);
        assert_eq!(call(26, false, &graph, &mut out, &mut d), 2); assert_detail(&d, &direct);
        let mut integer = RmGraphinvU128 { lo: 0, hi: 0 };
        // SAFETY: output and detail are separate live values.
        assert_eq!(unsafe { rm_graphinv_labeled_graph_count(17, &raw mut integer, &raw mut direct) }, 257);
        assert_eq!(call(33, false, &[17], &mut out, &mut d), 257); assert_detail(&d, &direct);
        let g = graph_of(&ricemath_graph_invariants::Graph::petersen()); let mut values = [0.0; 32]; let mut count = 0;
        // SAFETY: separate live buffers hold at least the declared nine values.
        assert_eq!(unsafe { rm_graphinv_adjacency_spectrum(&raw const g, values.as_mut_ptr(), 9, &raw mut count, &raw mut direct) }, 513);
        let mut args = vec![g.n]; args.extend(g.adjacency); args.push(9);
        assert_eq!(call(11, false, &args, &mut out, &mut d), 513); assert_detail(&d, &direct);
    }
    }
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
        check!(0, &[5], rm_graphinv_graph_empty(5), RmGraphinvGraph, v, graph_words(&v));
        check!(1, &[5], rm_graphinv_graph_path(5), RmGraphinvGraph, v, graph_words(&v));
        check!(2, &[5], rm_graphinv_graph_cycle(5), RmGraphinvGraph, v, graph_words(&v));
        check!(3, &[5], rm_graphinv_graph_complete(5), RmGraphinvGraph, v, graph_words(&v));
        check!(4, &[5], rm_graphinv_graph_star(5), RmGraphinvGraph, v, graph_words(&v));
        check!(5, &[5], rm_graphinv_graph_wheel(5), RmGraphinvGraph, v, graph_words(&v));
        check!(6, &[3], rm_graphinv_graph_hypercube(3), RmGraphinvGraph, v, graph_words(&v));
        check!(7, &[3, 4], rm_graphinv_graph_complete_bipartite(3, 4), RmGraphinvGraph, v, graph_words(&v));
        check!(8, &[3, 4], rm_graphinv_graph_grid(3, 4), RmGraphinvGraph, v, graph_words(&v));
        check!(9, &[], rm_graphinv_graph_petersen(), RmGraphinvGraph, v, graph_words(&v));
        check!(10, &[5, 5, 0, 1, 1, 2, 2, 3, 3, 4, 4, 0], rm_graphinv_graph_from_edges(5, [0, 1, 1, 2, 2, 3, 3, 4, 4, 0].as_ptr(), 5), RmGraphinvGraph, v, graph_words(&v));
        check!(15, &args, rm_graphinv_characteristic_polynomial(&raw const g), RmGraphinvPoly, v, poly_words(&v));
        check!(16, &args, rm_graphinv_laplacian_characteristic_polynomial(&raw const g), RmGraphinvPoly, v, poly_words(&v));
        check!(17, &args, rm_graphinv_chromatic_polynomial(&raw const g), RmGraphinvPoly, v, poly_words(&v));
        check!(18, &args, rm_graphinv_matching_polynomial(&raw const g), RmGraphinvPoly, v, poly_words(&v));
        check!(19, &args, rm_graphinv_independence_polynomial(&raw const g), RmGraphinvPoly, v, poly_words(&v));
        check!(20, &args, rm_graphinv_clique_polynomial(&raw const g), RmGraphinvPoly, v, poly_words(&v));
        check!(21, &args, rm_graphinv_tutte_polynomial(&raw const g), RmGraphinvTutte, v, tutte_words(&v));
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
    fn graph_words(v: &RmGraphinvGraph) -> Vec<u64> {
        core::iter::once(u64::from(v.n))
            .chain(v.adjacency.map(u64::from))
            .collect()
    }
    fn poly_words(v: &RmGraphinvPoly) -> Vec<u64> {
        core::iter::once(u64::from(v.degree))
            .chain(
                v.coefficients[..=v.degree as usize]
                    .iter()
                    .flat_map(|c| [c.lo, u64::from_ne_bytes(c.hi.to_ne_bytes())]),
            )
            .collect()
    }
    fn tutte_words(v: &RmGraphinvTutte) -> Vec<u64> {
        core::iter::once(u64::from(v.x_degree))
            .chain([u64::from(v.y_degree)])
            .chain(
                (0..=v.x_degree as usize).flat_map(|x| {
                    (0..=v.y_degree as usize).map(move |y| v.coefficients[x * 25 + y])
                }),
            )
            .collect()
    }
    macro_rules! spectra_check {
        ($id:literal, $c:ident, $ty:ty, $single:literal) => {{
            let g = graph_of(&ricemath_graph_invariants::Graph::petersen());
            let mut v = [<$ty>::from(0_u8); 32];
            let mut count = 0;
            let mut d = clear_detail();
            let mut out = vec![];
            let mut args: Vec<u32> = core::iter::once(g.n).chain(g.adjacency).collect();
            args.push(32);
            // SAFETY: separate live buffers hold the declared 32 values.
            assert_eq!(
                unsafe { capi::$c(&raw const g, v.as_mut_ptr(), 32, &raw mut count, &raw mut d) },
                0
            );
            assert_eq!(call($id, $single, &args, &mut out, &mut d), 0);
            assert_eq!(
                out,
                v[..count]
                    .iter()
                    .map(|x| f64::from(*x).to_bits())
                    .collect::<Vec<_>>()
            );
        }};
    }
    case! { spectra_both_precisions {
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
        assert_eq!(rm_graphinv_wasm_function_count(), 38); assert_eq!(rm_graphinv_wasm_function_name(38), 0);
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
        assert_eq!(
            (
                a.code, a.set, a.expected, a.found, a.index, a.field, a.reason
            ),
            (
                b.code, b.set, b.expected, b.found, b.index, b.field, b.reason
            )
        );
        assert_eq!(
            (a.expected_value.to_bits(), a.found_value.to_bits()),
            (b.expected_value.to_bits(), b.found_value.to_bits())
        );
    }
}
