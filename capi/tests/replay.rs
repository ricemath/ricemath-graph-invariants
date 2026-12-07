//! Replays every fixture row of the exact and spectrum functions through the exported C functions
//! and compares the result and the code with the Rust core.
#[cfg(test)]
mod replay {
    use core::fmt::Debug;
    use ricemath_graph_invariants as core_fns;
    use ricemath_graph_invariants::{Error, Graph, IntPoly, TuttePoly};
    use ricemath_graph_invariants_capi::*;
    const EXACT: &str = include_str!("../../tests/fixtures/exact.tsv");
    const VALUES: &str = include_str!("../../tests/fixtures/values.tsv");
    const VALUES_F32: &str = include_str!("../../tests/fixtures/values_f32.tsv");
    struct Row<'a> {
        function: &'a str,
        case: &'a str,
        graph: &'a str,
        ints: Vec<usize>,
        error: &'a str,
    }
    #[rustfmt::skip]
    fn rows(text: &str) -> Vec<Row<'_>> {
        let mut lines = text.lines().filter(|l| !l.starts_with('#') && !l.is_empty());
        let head: Vec<&str> = lines.next().expect("header").split('\t').collect();
        let col = |name: &str| head.iter().position(|h| *h == name).expect("column");
        let (f, c, g, i, e) = (col("function"), col("case"), col("graph"), col("ints"), col("error"));
        lines.map(|l| {
            let v: Vec<&str> = l.split('\t').collect();
            let ints = if v[i] == "-" { vec![] } else { v[i].split(';').map(|x| x.parse().expect("int")).collect() };
            Row { function: v[f], case: v[c], graph: v[g], ints, error: v[e] }
        }).collect()
    }
    /// Builds the core graph and the C graph of a row; checks the conversion.
    fn graphs(row: &Row<'_>) -> (Graph, RmGraphinvGraph) {
        let (n, edges): (usize, Vec<usize>) = match row.graph.split_once(':') {
            None => (0, vec![]),
            Some((n, e)) => (
                n.parse().expect("n"),
                e.split(',')
                    .filter(|s| !s.is_empty() && *s != "-")
                    .flat_map(|s| {
                        s.split('-')
                            .map(|x| x.parse::<usize>().expect("vertex"))
                            .collect::<Vec<_>>()
                    })
                    .collect(),
            ),
        };
        let pairs: Vec<[usize; 2]> = edges.chunks(2).map(|p| [p[0], p[1]]).collect();
        let core = Graph::from_edges(n, &pairs).expect("core graph");
        let mut out = graph_of(&Graph::empty(0).expect("empty"));
        let mut detail = dirty();
        // SAFETY: edges, out and detail are live, aligned and separate.
        let rc = unsafe {
            rm_graphinv_graph_from_edges(
                n,
                edges.as_ptr().cast(),
                pairs.len(),
                &raw mut out,
                &raw mut detail,
            )
        };
        assert_eq!(rc, 0, "{}", row.case);
        assert_eq!(detail, zero_detail(), "{}", row.case);
        assert_eq!(graph_of(&core), out, "{}", row.case);
        (core, out)
    }
    #[rustfmt::skip]
    fn detail_of(dirty: bool) -> RmGraphinvErrorDetail {
        let (n, f, r) = if dirty { (7, 65, 66) } else { (0, 0, 0) };
        RmGraphinvErrorDetail { code: -i32::from(dirty) * 7, set: n * 3, expected: u64::from(n), found: u64::from(n) * 2, index: u64::from(n) * 3, expected_value: f64::from(n) / 2.0, found_value: f64::from(n) / 3.0, field: [f; 32], reason: [r; 128] }
    }
    fn dirty() -> RmGraphinvErrorDetail {
        detail_of(true)
    }
    fn zero_detail() -> RmGraphinvErrorDetail {
        detail_of(false)
    }
    /// A marker value that a C function must leave in place on error.
    trait Marker: Copy + PartialEq + Debug {
        fn marker() -> Self;
    }
    macro_rules! marker {
        ($($t:ty => $v:expr),*) => { $(impl Marker for $t { fn marker() -> Self { $v } })* };
    }
    marker!(u32 => 987_654_321, i32 => -987_654_321, usize => 987_654_321, u64 => 987_654_321, RmGraphinvU128 => u128_of(0x1234_5678_9abc_def0_1234),
        RmGraphinvPoly => RmGraphinvPoly { degree: 77, coefficients: [i128_of(-5); 33] },
        RmGraphinvTutte => RmGraphinvTutte { x_degree: 77, y_degree: 78, coefficients: [9; 625] });
    /// Makes a plain core value or a core result into a result.
    trait Lift<V> {
        fn lift(self) -> Result<V, Error>;
    }
    impl<V> Lift<V> for Result<V, Error> {
        fn lift(self) -> Result<V, Error> {
            self
        }
    }
    macro_rules! lift_plain {
        ($($t:ty),*) => { $(impl Lift<$t> for $t { fn lift(self) -> Result<$t, Error> { Ok(self) } })* };
    }
    lift_plain!(bool, usize, u64, u128, IntPoly);
    fn expected_code(
        row: &Row<'_>,
        e: &Error,
        names: &[&str],
        diffs: &mut Vec<String>,
        file: &str,
    ) -> i32 {
        let rc = error_code(e, names);
        let want = match row.error.strip_prefix("InvalidInput:") {
            Some(name) => {
                1 + 256
                    * (names
                        .iter()
                        .position(|n| *n == name)
                        .map_or(0, |k| i32::try_from(k).unwrap_or(0))
                        + 1)
            }
            None if row.error == "NoValue" => 2,
            None => -1,
        };
        if want != rc {
            note(
                diffs,
                file,
                row,
                &format!("error column {} vs code {rc}", row.error),
            );
        }
        rc
    }

    type Diffs = Vec<String>;

    fn note(diffs: &mut Diffs, file: &str, row: &Row<'_>, msg: &str) {
        diffs.push(format!("{file} {} {}: {msg}", row.function, row.case));
    }

    /// Compares one exact C call against the core result.
    fn compare<T: Marker, V>(
        file: &str,
        row: &Row<'_>,
        names: &[&str],
        diffs: &mut Diffs,
        core: Result<V, Error>,
        conv: fn(V) -> T,
        call: &dyn Fn(*mut T, *mut RmGraphinvErrorDetail) -> i32,
    ) -> bool {
        let mut out = T::marker();
        let mut detail = dirty();
        let rc = call(&raw mut out, &raw mut detail);
        let mut bad = |what: &str| note(diffs, file, row, what);
        let is_err = core.is_err();
        match core {
            Ok(v) => {
                if rc != 0 || out != conv(v) {
                    bad("value or code differs");
                }
                if detail != zero_detail() {
                    bad("detail not zero");
                }
            }
            Err(e) => {
                let want = expected_code(row, &e, names, diffs, file);
                if rc != want || out != T::marker() {
                    note(
                        diffs,
                        file,
                        row,
                        &format!("code {rc} vs {want}, or output changed"),
                    );
                }
                if detail != fault_of(&e, names).detail() {
                    note(diffs, file, row, "detail differs");
                }
                let mut fresh = T::marker();
                if call(&raw mut fresh, core::ptr::null_mut()) != want || fresh != T::marker() {
                    note(diffs, file, row, "null detail call differs");
                }
            }
        }
        is_err
    }

    #[derive(Default)]
    struct Tally {
        rows: usize,
        errors: usize,
        seen: Vec<String>,
    }

    /// One table for the core path, the C name and the converter of each exact function.
    macro_rules! exact_table {
        (graph: [$(($name:literal, $core:path, $c:ident, $conv:expr)),* $(,)?], family: [$(($fname:literal, $fcore:path, $fc:ident, $fconv:expr)),* $(,)?]) => {
            fn exact_row(row: &Row<'_>, diffs: &mut Diffs) -> bool {
                match row.function {
                    $($name => {
                        let (core, c) = graphs(row);
                        // SAFETY: c, out and detail are live, aligned and separate.
                        let call = |o, d| unsafe { $c(&raw const c, o, d) };
                        compare("exact.tsv", row, &["g", "out"], diffs, Lift::lift($core(&core)), $conv, &call)
                    })*
                    $($fname => {
                        let n = row.ints[0];
                        // SAFETY: out and detail are live, aligned and separate.
                        let call = |o, d| unsafe { $fc(n, o, d) };
                        compare("exact.tsv", row, &["n", "out"], diffs, Lift::lift($fcore(n)), $fconv, &call)
                    })*
                    other => panic!("unknown function {other}"),
                }
            }
            #[test]
            fn exact_input_checks() {
                let good = graph_of(&Graph::petersen());
                $(for g in bad_graphs() {
                    let expected = graph_fault(&g);
                    // SAFETY: separate live graph, marker output and detail.
                    check_call(257, expected, Marker::marker(), |o, d| unsafe { $c(&raw const g, o, d) });
                }
                for (g, null_out, code, field) in [(core::ptr::null(), false, 259, "g"), (&raw const good, true, 515, "out")] {
                    // SAFETY: null pointers are rejected; other arguments are separate live objects.
                    check_call( code, null_detail(code, field), Marker::marker(), |o, d| unsafe { $c(g, if null_out { core::ptr::null_mut() } else { o }, d) });
                })*
                $(// SAFETY: null output is rejected before use; detail is writable or null.
                check_call::<RmGraphinvU128>(515, null_detail(515, "out"), Marker::marker(), |_, d| unsafe { $fc(0, core::ptr::null_mut(), d) });)*
                println!("exact input checks: {} calls", 18 * 12 + 5 * 2);
            }
            const EXACT_NAMES: &[&str] = &[$($name,)* $($fname),*];
        };
    }
    exact_table! {
        graph: [
            ("characteristic_polynomial", core_fns::charpoly::characteristic_polynomial, rm_graphinv_characteristic_polynomial, |v: IntPoly| poly_of(&v)),
            ("laplacian_characteristic_polynomial", core_fns::charpoly::laplacian_characteristic_polynomial, rm_graphinv_laplacian_characteristic_polynomial, |v: IntPoly| poly_of(&v)),
            ("chromatic_polynomial", core_fns::chromatic::chromatic_polynomial, rm_graphinv_chromatic_polynomial, |v: IntPoly| poly_of(&v)),
            ("matching_polynomial", core_fns::matching::matching_polynomial, rm_graphinv_matching_polynomial, |v: IntPoly| poly_of(&v)),
            ("independence_polynomial", core_fns::independence::independence_polynomial, rm_graphinv_independence_polynomial, |v: IntPoly| poly_of(&v)),
            ("clique_polynomial", core_fns::independence::clique_polynomial, rm_graphinv_clique_polynomial, |v: IntPoly| poly_of(&v)),
            ("tutte_polynomial", core_fns::tutte::tutte_polynomial, rm_graphinv_tutte_polynomial, |v: TuttePoly| tutte_of(&v)),
            ("chromatic_number", core_fns::chromatic::chromatic_number, rm_graphinv_chromatic_number, |v: usize| v),
            ("independence_number", core_fns::independence::independence_number, rm_graphinv_independence_number, |v: usize| v),
            ("clique_number", core_fns::independence::clique_number, rm_graphinv_clique_number, |v: usize| v),
            ("component_count", core_fns::metric::component_count, rm_graphinv_component_count, |v: usize| v),
            ("diameter", core_fns::metric::diameter, rm_graphinv_diameter, |v: usize| v),
            ("radius", core_fns::metric::radius, rm_graphinv_radius, |v: usize| v),
            ("girth", core_fns::metric::girth, rm_graphinv_girth, |v: usize| v),
            ("triangle_count", core_fns::metric::triangle_count, rm_graphinv_triangle_count, |v: u64| v),
            ("wiener_index", core_fns::metric::wiener_index, rm_graphinv_wiener_index, |v: u64| v),
            ("perfect_matching_count", core_fns::matching::perfect_matching_count, rm_graphinv_perfect_matching_count, u128_of),
            ("spanning_tree_count", core_fns::trees::spanning_tree_count, rm_graphinv_spanning_tree_count, u128_of),
        ],
        family: [
            ("labeled_graph_count", core_fns::families::labeled_graph_count, rm_graphinv_labeled_graph_count, u128_of),
            ("connected_labeled_graph_count", core_fns::families::connected_labeled_graph_count, rm_graphinv_connected_labeled_graph_count, u128_of),
            ("labeled_tree_count", core_fns::families::labeled_tree_count, rm_graphinv_labeled_tree_count, u128_of),
            ("unlabeled_graph_count", core_fns::families::unlabeled_graph_count, rm_graphinv_unlabeled_graph_count, u128_of),
            ("unlabeled_tree_count", core_fns::families::unlabeled_tree_count, rm_graphinv_unlabeled_tree_count, u128_of),
        ]
    }

    // Given generated rows, when either ABI name runs, then exact outputs and details match core.
    macro_rules! more_table {
        (graph: [$(($name:literal, $core:path, $c:ident, $twin:ident, $conv:expr)),*],
         family: [$(($fname:literal, $fcore:path, $fc:ident, $ftwin:ident)),*]) => {
            fn more_row(row: &Row<'_>, diffs: &mut Diffs) -> bool {
                match row.function {
                    $($name => {
                        let (g, c) = graphs(row);
                        for export in [$c, $twin] {
                            // SAFETY: graph, output and detail are separate live objects.
                            let call = |o, d| unsafe { export(&raw const c, o, d) };
                            compare("additional", row, &["g", "out"], diffs, Lift::lift($core(&g)), $conv, &call);
                        }
                    })*
                    $($fname => {
                        let n = row.ints[0];
                        for export in [$fc, $ftwin] {
                            // SAFETY: output and detail are separate live objects.
                            let call = |o, d| unsafe { export(n, o, d) };
                            compare("additional", row, &["n", "out"], diffs, $fcore(n), u128_of, &call);
                        }
                    })*
                    "proper_colouring_count" => {
                        let (g, c) = graphs(row); let k = u32::try_from(row.ints[0]).expect("k");
                        for export in [rm_graphinv_proper_colouring_count, rm_graphinv_proper_colouring_count_f32] {
                            // SAFETY: graph, output and detail are separate live objects.
                            let call = |o, d| unsafe { export(&raw const c, k, o, d) };
                            compare("additional", row, &["g", "k", "out"], diffs, core_fns::chromatic::proper_colouring_count(&g, k), u128_of, &call);
                        }
                    }
                    "eccentricity" => {
                        let (g, c) = graphs(row); let v = row.ints[0];
                        for export in [rm_graphinv_eccentricity, rm_graphinv_eccentricity_f32] {
                            // SAFETY: graph, output and detail are separate live objects.
                            let call = |o, d| unsafe { export(&raw const c, v, o, d) };
                            compare("additional", row, &["g", "v", "out"], diffs, core_fns::metric::eccentricity(&g, v), core::convert::identity, &call);
                        }
                    }
                    "maximum_matching" => {
                        let (g, c) = graphs(row);
                        for export in [rm_graphinv_maximum_matching, rm_graphinv_maximum_matching_f32] {
                            let mut pairs = [[99; 2]; 16]; let mut expected = pairs;
                            let result = core_fns::matching::maximum_matching(&g, &mut expected);
                            let mut count = 99; let mut detail = dirty();
                            // SAFETY: pairs holds 16 pairs; all arguments are separate live objects.
                            let code = unsafe { export(&raw const c, pairs.as_mut_ptr().cast(), 16, &raw mut count, &raw mut detail) };
                            assert_eq!(code, 0, "{}", row.case); assert_eq!(detail, zero_detail());
                            assert_eq!(count, result.unwrap()); assert_eq!(pairs, expected);
                        }
                    }
                    _ => return false,
                }
                true
            }
        };
    }
    more_table! {
        graph: [
            ("center", core_fns::metric::center, rm_graphinv_center, rm_graphinv_center_f32, core::convert::identity),
            ("periphery", core_fns::metric::periphery, rm_graphinv_periphery, rm_graphinv_periphery_f32, core::convert::identity),
            ("is_bipartite", core_fns::metric::is_bipartite, rm_graphinv_is_bipartite, rm_graphinv_is_bipartite_f32, i32::from),
            ("odd_girth", core_fns::metric::odd_girth, rm_graphinv_odd_girth, rm_graphinv_odd_girth_f32, core::convert::identity),
            ("hyper_wiener_index", core_fns::metric::hyper_wiener_index, rm_graphinv_hyper_wiener_index, rm_graphinv_hyper_wiener_index_f32, core::convert::identity),
            ("degree_distance", core_fns::metric::degree_distance, rm_graphinv_degree_distance, rm_graphinv_degree_distance_f32, core::convert::identity),
            ("gutman_index", core_fns::metric::gutman_index, rm_graphinv_gutman_index, rm_graphinv_gutman_index_f32, core::convert::identity),
            ("flow_polynomial", core_fns::tutte::flow_polynomial, rm_graphinv_flow_polynomial, rm_graphinv_flow_polynomial_f32, |p: IntPoly| poly_of(&p)),
            ("reliability_polynomial", core_fns::tutte::reliability_polynomial, rm_graphinv_reliability_polynomial, rm_graphinv_reliability_polynomial_f32, |p: IntPoly| poly_of(&p)),
            ("edge_cover_number", core_fns::matching::edge_cover_number, rm_graphinv_edge_cover_number, rm_graphinv_edge_cover_number_f32, core::convert::identity),
            ("hosoya_index", core_fns::matching::hosoya_index, rm_graphinv_hosoya_index, rm_graphinv_hosoya_index_f32, u128_of),
            ("matching_number", core_fns::matching::matching_number, rm_graphinv_matching_number, rm_graphinv_matching_number_f32, core::convert::identity),
            ("vertex_cover_number", core_fns::independence::vertex_cover_number, rm_graphinv_vertex_cover_number, rm_graphinv_vertex_cover_number_f32, core::convert::identity),
            ("independent_domination_number", core_fns::independence::independent_domination_number, rm_graphinv_independent_domination_number, rm_graphinv_independent_domination_number_f32, core::convert::identity),
            ("domination_number", core_fns::independence::domination_number, rm_graphinv_domination_number, rm_graphinv_domination_number_f32, core::convert::identity),
            ("domination_polynomial", core_fns::independence::domination_polynomial, rm_graphinv_domination_polynomial, rm_graphinv_domination_polynomial_f32, |p: IntPoly| poly_of(&p)),
            ("line_graph", core_fns::chromatic::line_graph, rm_graphinv_line_graph, rm_graphinv_line_graph_f32, |g: Graph| graph_of(&g)),
            ("chromatic_index", core_fns::chromatic::chromatic_index, rm_graphinv_chromatic_index, rm_graphinv_chromatic_index_f32, core::convert::identity),
            ("acyclic_orientation_count", core_fns::chromatic::acyclic_orientation_count, rm_graphinv_acyclic_orientation_count, rm_graphinv_acyclic_orientation_count_f32, u128_of)
        ],
        family: [
            ("labeled_bicoloured_graph_count", core_fns::families::labeled_bicoloured_graph_count, rm_graphinv_labeled_bicoloured_graph_count, rm_graphinv_labeled_bicoloured_graph_count_f32),
            ("labeled_rooted_tree_count", core_fns::families::labeled_rooted_tree_count, rm_graphinv_labeled_rooted_tree_count, rm_graphinv_labeled_rooted_tree_count_f32),
            ("labeled_forest_count", core_fns::families::labeled_forest_count, rm_graphinv_labeled_forest_count, rm_graphinv_labeled_forest_count_f32),
            ("unlabeled_rooted_tree_count", core_fns::families::unlabeled_rooted_tree_count, rm_graphinv_unlabeled_rooted_tree_count, rm_graphinv_unlabeled_rooted_tree_count_f32),
            ("unlabeled_connected_graph_count", core_fns::families::unlabeled_connected_graph_count, rm_graphinv_unlabeled_connected_graph_count, rm_graphinv_unlabeled_connected_graph_count_f32),
            ("unlabeled_forest_count", core_fns::families::unlabeled_forest_count, rm_graphinv_unlabeled_forest_count, rm_graphinv_unlabeled_forest_count_f32),
            ("labeled_even_graph_count", core_fns::families::labeled_even_graph_count, rm_graphinv_labeled_even_graph_count, rm_graphinv_labeled_even_graph_count_f32)
        ]
    }
    #[test]
    fn replay_additional_exports() {
        let mut diffs = Diffs::new();
        let mut seen = Vec::new();
        let mut skipped = 0;
        for text in [
            include_str!("../../tests/data/domination.tsv"),
            include_str!("../../tests/data/matching_more.tsv"),
            include_str!("../../tests/data/metric_more.tsv"),
            include_str!("../../tests/data/tutte_more.tsv"),
            include_str!("../../tests/data/chromatic_more.tsv"),
            include_str!("../../tests/data/families_more.tsv"),
            include_str!("../../tests/data/families_euler.tsv"),
        ] {
            let text = format!("function\tcase\tgraph\tints\terror\to\tx\n{text}");
            for row in rows(&text) {
                if more_row(&row, &mut diffs) {
                    if !seen.iter().any(|n| n == row.function) {
                        seen.push(row.function.to_owned());
                    }
                } else {
                    skipped += 1;
                }
            }
        }
        assert_eq!(seen.len(), 29);
        assert!(diffs.is_empty(), "{diffs:?}");
        println!(
            "additional C functions: {}, skipped rows: {skipped}",
            seen.len()
        );
    }

    type Export<T> = unsafe extern "C" fn(
        *const RmGraphinvGraph,
        *mut T,
        usize,
        *mut usize,
        *mut RmGraphinvErrorDetail,
    ) -> i32;

    macro_rules! spectrum_fn {
        ($fname:ident, $checks:ident, $ty:ty, $file:literal, [$(($name:literal, $core:path, $c:ident)),*]) => {
            #[test]
            fn $checks() {
                let good = graph_of(&Graph::petersen());
                let exports: [Export<$ty>; 4] = [$($c),*];
                for export in exports {
                    let mut reference = [<$ty>::from(17_u8); 40];
                    for g in bad_graphs().iter().map(|g| (*g, true)).chain([(good, false)]) {
                        let (graph, bad) = g;
                        for (null_g, null_out, null_count, len) in if bad { vec![(false, false, false, 10)] } else {
                            let mut cases = vec![(true, false, false, 10), (false, true, false, 10), (false, true, false, 0), (false, false, true, 10)];
                            cases.extend((0..10).chain([10, 40]).map(|n| (false, false, false, n))); cases
                        } {
                            let code = if null_g { 259 } else if null_out { 515 } else if null_count { 1027 } else if bad { 257 } else if len < 10 { 513 } else { 0 };
                            let expected = if null_g || null_out || null_count {
                                null_detail(code, if null_g { "g" } else if null_out { "out" } else { "count" })
                            } else if bad { graph_fault(&graph) }
                            else if len < 10 {
                                let error = core_fns::laplacian_spectrum(&Graph::petersen(), &mut vec![<$ty>::from(0_u8); len]).unwrap_err();
                                fault_of(&error, &["g", "out", "out_len", "count"]).detail()
                            } else { zero_detail() };
                            for null_detail in [false, true] {
                                let mut out = [<$ty>::from(17_u8); 40]; let mut count = 99; let mut detail = dirty();
                                // SAFETY: nonnull pointers refer to separate live storage of sufficient capacity; nulls are rejected.
                                let rc = unsafe { export(if null_g { core::ptr::null() } else { &raw const graph }, if null_out { core::ptr::null_mut() } else { out.as_mut_ptr() }, len, if null_count { core::ptr::null_mut() } else { &raw mut count }, if null_detail { core::ptr::null_mut() } else { &raw mut detail }) };
                                assert_eq!(rc, code); assert_eq!(count, if code == 0 { 10 } else { 99 });
                                if !null_detail { assert_eq!(detail, expected); }
                                if code != 0 { assert_eq!(out.map(<$ty>::to_bits), [<$ty>::from(17_u8); 40].map(<$ty>::to_bits)); }
                                else if len == 10 { reference = out; }
                                else { assert_eq!(out.map(<$ty>::to_bits), reference.map(<$ty>::to_bits)); }
                            }
                        }
                    }
                }
                println!("spectrum input checks: 160 calls");
            }
            fn $fname(row: &Row<'_>, diffs: &mut Diffs) -> bool {
                let (core, c) = graphs(row);
                let len = row.ints[0];
                let (export, core_fn): (Export<$ty>, fn(&Graph, &mut [$ty]) -> Result<usize, Error>) = match row.function {
                    $($name => ($c, $core),)*
                    other => panic!("unknown function {other}"),
                };
                let names = ["g", "out", "out_len", "count"];
                let mut want = [<$ty>::from(17_u8); 32];
                let result = core_fn(&core, &mut want[..len]);
                let mut buf = [<$ty>::from(17_u8); 32];
                let mut count = 99_usize;
                let mut detail = dirty();
                // SAFETY: c, buf, count and detail are live, aligned and separate; buf holds 32 values.
                let rc = unsafe { export(&raw const c, buf.as_mut_ptr(), len, &raw mut count, &raw mut detail) };
                let tag = format!("{} {}", row.function, row.case);
                let bits = |a: &[$ty]| a.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
                let is_err = result.is_err();
                match result {
                    Ok(n) => {
                        if rc != 0 || count != n || bits(&buf[..32]) != bits(&want[..32]) { diffs.push(format!("{} {tag}: values differ", $file)); }
                        if detail != zero_detail() { diffs.push(format!("{} {tag}: detail not zero", $file)); }
                    }
                    Err(e) => {
                        let w = expected_code(row, &e, &names, diffs, $file);
                        if rc != w || count != 99 || bits(&buf) != bits(&[<$ty>::from(17_u8); 32]) { diffs.push(format!("{} {tag}: code {rc} vs {w}, or output written", $file)); }
                        if detail != fault_of(&e, &names).detail() { diffs.push(format!("{} {tag}: detail differs", $file)); }
                        let mut c2 = 99_usize;
                        // SAFETY: as above, with a null detail.
                        let again = unsafe { export(&raw const c, buf.as_mut_ptr(), len, &raw mut c2, core::ptr::null_mut()) };
                        if again != w { diffs.push(format!("{} {tag}: null detail call differs", $file)); }
                    }
                }
                is_err
            }
        };
    }
    spectrum_fn!(
        spectrum64,
        spectrum64_input_checks,
        f64,
        "values.tsv",
        [
            (
                "adjacency_spectrum",
                core_fns::spectrum::adjacency_spectrum,
                rm_graphinv_adjacency_spectrum
            ),
            (
                "laplacian_spectrum",
                core_fns::spectrum::laplacian_spectrum,
                rm_graphinv_laplacian_spectrum
            ),
            (
                "signless_laplacian_spectrum",
                core_fns::spectrum::signless_laplacian_spectrum,
                rm_graphinv_signless_laplacian_spectrum
            ),
            (
                "normalized_laplacian_spectrum",
                core_fns::spectrum::normalized_laplacian_spectrum,
                rm_graphinv_normalized_laplacian_spectrum
            )
        ]
    );
    spectrum_fn!(
        spectrum32,
        spectrum32_input_checks,
        f32,
        "values_f32.tsv",
        [
            (
                "adjacency_spectrum",
                core_fns::spectrum::adjacency_spectrum,
                rm_graphinv_adjacency_spectrum_f32
            ),
            (
                "laplacian_spectrum",
                core_fns::spectrum::laplacian_spectrum,
                rm_graphinv_laplacian_spectrum_f32
            ),
            (
                "signless_laplacian_spectrum",
                core_fns::spectrum::signless_laplacian_spectrum,
                rm_graphinv_signless_laplacian_spectrum_f32
            ),
            (
                "normalized_laplacian_spectrum",
                core_fns::spectrum::normalized_laplacian_spectrum,
                rm_graphinv_normalized_laplacian_spectrum_f32
            )
        ]
    );

    #[rustfmt::skip]
    fn bad_graphs() -> [RmGraphinvGraph; 4] {
        let mut bad = [graph_of(&Graph::petersen()); 4];
        bad[0].n = 33; bad[1].adjacency[0] |= 1;
        bad[2].adjacency[0] |= 1 << 3; bad[2].adjacency[3] &= !1;
        bad[3].adjacency[1] |= 1 << 12; bad[3].adjacency[12] |= 1 << 1;
        bad
    }
    #[rustfmt::skip]
    fn graph_fault(g: &RmGraphinvGraph) -> RmGraphinvErrorDetail {
        let reason = if g.n > 32 { "n must be at most 32" }
            else { "adjacency must be symmetric, without loops and without bits at or above n" };
        fault_of(&Error::InvalidInput { name: "g", reason }, &["g", "out"]).detail()
    }
    #[rustfmt::skip]
    fn null_detail(code: i32, field: &'static str) -> RmGraphinvErrorDetail {
        let mut detail = fault_of(&Error::InvalidInput { name: field, reason: "the pointer is null" }, &[]).detail();
        detail.code = code; detail
    }
    #[rustfmt::skip]
    fn check_call<T: Marker>(code: i32, expected: RmGraphinvErrorDetail, value: T, call: impl Fn(*mut T, *mut RmGraphinvErrorDetail) -> i32) {
        for null in [false, true] {
            let mut out = T::marker(); let mut detail = dirty();
            assert_eq!(call(&raw mut out, if null { core::ptr::null_mut() } else { &raw mut detail }), code);
            assert_eq!(out, value);
            if !null { assert_eq!(detail, expected); }
        }
    }
    #[rustfmt::skip]
    impl Marker for RmGraphinvGraph {
        fn marker() -> Self { Self { n: 77, adjacency: [123; 32] } }
    }
    #[test]
    #[rustfmt::skip]
    fn builder_input_checks() {
        macro_rules! builder_check {
            ($c:ident, $core:ident, [$($name:literal),*], [$($bad:expr),*], [$($good:expr),*]) => {{
                let error = Graph::$core($($bad),*).unwrap_err();
                let expected = fault_of(&error, &[$($name,)* "out"]).detail();
                // SAFETY: marker output and detail are separate live objects.
                check_call(257, expected, Marker::marker(), |o, d| unsafe { $c($($bad,)* o, d) });
                // SAFETY: output and detail are separate live objects.
                check_call(0, zero_detail(), graph_of(&Graph::$core($($good),*).unwrap()), |o, d| unsafe { $c($($good,)* o, d) });
                let code = 3 + 256 * (1 + i32::try_from([$($name),*].len()).expect("argument count"));
                // SAFETY: null output is rejected; detail is writable or null.
                check_call::<RmGraphinvGraph>(code, null_detail(code, "out"), Marker::marker(), |_, d| unsafe { $c($($good,)* core::ptr::null_mut(), d) });
            }};
        }
        builder_check!(rm_graphinv_graph_cycle, cycle, ["n"], [2], [3]);
        builder_check!(rm_graphinv_graph_star, star, ["n"], [0], [1]);
        builder_check!(rm_graphinv_graph_wheel, wheel, ["n"], [3], [4]);
        builder_check!(rm_graphinv_graph_hypercube, hypercube, ["d"], [6], [5]);
        builder_check!(rm_graphinv_graph_path, path, ["n"], [33], [32]);
        builder_check!(rm_graphinv_graph_complete, complete, ["n"], [33], [32]);
        builder_check!(rm_graphinv_graph_empty, empty, ["n"], [33], [32]);
        builder_check!(rm_graphinv_graph_complete_bipartite, complete_bipartite, ["a", "b"], [16, 17], [16, 16]);
        builder_check!(rm_graphinv_graph_grid, grid, ["r", "c"], [4, 9], [4, 8]);
        // SAFETY: null output is rejected; detail is writable or null.
        check_call::<RmGraphinvGraph>(259, null_detail(259, "out"), Marker::marker(), |_, d| unsafe { rm_graphinv_graph_petersen(core::ptr::null_mut(), d) });
        for n in 0..=33 {
            let (code, detail, out) = match Graph::empty(n) {
                Ok(g) => (0, zero_detail(), graph_of(&g)),
                Err(e) => (257, fault_of(&e, &["n", "edges", "edge_count", "out"]).detail(), Marker::marker()),
            };
            // SAFETY: even an empty edge list has a nonnull aligned pointer; outputs are separate.
            check_call(code, detail, out, |o, d| unsafe { rm_graphinv_graph_from_edges(n, [].as_ptr(), 0, o, d) });
        }
        for edges in [vec![[0, 3]], vec![[1, 1]], vec![[0, 1], [0, 1]], vec![[0, 1], [1, 0]], vec![[0, 1]; 497]] {
            let error = if edges.len() > 496 { Error::InvalidInput { name: "edges", reason: "at most 496 pairs" } }
                else { Graph::from_edges(3, &edges).unwrap_err() };
            let detail = fault_of(&error, &["n", "edges", "edge_count", "out"]).detail();
            // SAFETY: live edge pairs are contiguous; outputs are separate and writable.
            check_call(513, detail, Marker::marker(), |o, d| unsafe { rm_graphinv_graph_from_edges(3, edges.as_ptr().cast(), edges.len(), o, d) });
        }
        // SAFETY: null edges are rejected even for zero pairs; outputs are valid.
        check_call(515, null_detail(515, "edges"), Marker::marker(), |o, d| unsafe { rm_graphinv_graph_from_edges(0, core::ptr::null(), 0, o, d) });
        // SAFETY: null output is rejected; the empty edge list is nonnull.
        check_call::<RmGraphinvGraph>(1027, null_detail(1027, "out"), Marker::marker(), |_, d| unsafe { rm_graphinv_graph_from_edges(0, [].as_ptr(), 0, core::ptr::null_mut(), d) });
        println!("builder and edge input checks: 138 calls");
    }

    fn replay(
        text: &str,
        run: &mut dyn FnMut(&Row<'_>, &mut Diffs) -> bool,
        diffs: &mut Diffs,
    ) -> Tally {
        let mut t = Tally::default();
        for row in rows(text) {
            t.rows += 1;
            if run(&row, diffs) {
                t.errors += 1;
            }
            if !t.seen.iter().any(|s| s == row.function) {
                t.seen.push(row.function.to_string());
            }
        }
        t
    }

    #[test]
    fn replay_exact_and_spectra() {
        let start = std::time::Instant::now();
        let mut diffs = Diffs::new();
        let e = replay(EXACT, &mut |r, d| exact_row(r, d), &mut diffs);
        let v = replay(VALUES, &mut |r, d| spectrum64(r, d), &mut diffs);
        let f = replay(VALUES_F32, &mut |r, d| spectrum32(r, d), &mut diffs);
        println!("exact.tsv: {} rows, {} errors", e.rows, e.errors);
        println!("values.tsv: {} rows, {} errors", v.rows, v.errors);
        println!("values_f32.tsv: {} rows, {} errors", f.rows, f.errors);
        println!("seconds: {:.2}", start.elapsed().as_secs_f64());
        if diffs.len() > 20 {
            println!("... {} more", diffs.len() - 20);
        }
        assert!(
            diffs.is_empty(),
            "differences:\n{}",
            diffs
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
        assert_eq!((e.rows, e.errors), (903, 47));
        assert_eq!((v.rows, v.errors), (212, 8));
        assert_eq!((f.rows, f.errors), (212, 8));
        assert_eq!(EXACT_NAMES.len(), 23);
        for n in EXACT_NAMES {
            assert!(e.seen.iter().any(|s| s == n), "no row for {n}");
        }
        assert_eq!(v.seen.len(), 4);
        assert_eq!(f.seen.len(), 4);
    }
}
