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

    fn rows(text: &str) -> Vec<Row<'_>> {
        let mut lines = text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty());
        let head: Vec<&str> = lines.next().expect("header").split('\t').collect();
        let col = |name: &str| head.iter().position(|h| *h == name).expect("column");
        let (f, c, g, i, e) = (
            col("function"),
            col("case"),
            col("graph"),
            col("ints"),
            col("error"),
        );
        lines
            .map(|l| {
                let v: Vec<&str> = l.split('\t').collect();
                Row {
                    function: v[f],
                    case: v[c],
                    graph: v[g],
                    ints: if v[i] == "-" {
                        vec![]
                    } else {
                        v[i].split(';').map(|x| x.parse().expect("int")).collect()
                    },
                    error: v[e],
                }
            })
            .collect()
    }

    /// Builds the core graph and the C graph of a row; checks the conversion.
    fn graphs(row: &Row<'_>) -> (Graph, RmGraphinvGraph) {
        let (n, edges): (usize, Vec<usize>) = match row.graph.split_once(':') {
            None => (0, vec![]),
            Some((n, e)) => (
                n.parse().expect("n"),
                e.split(',')
                    .filter(|s| !s.is_empty())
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

    fn zero_detail() -> RmGraphinvErrorDetail {
        let mut d = dirty();
        d.code = 0;
        d.set = 0;
        d.expected = 0;
        d.found = 0;
        d.index = 0;
        d.expected_value = 0.0;
        d.found_value = 0.0;
        d.field = [0; 32];
        d.reason = [0; 128];
        d
    }

    fn dirty() -> RmGraphinvErrorDetail {
        RmGraphinvErrorDetail {
            code: -7,
            set: 0xff,
            expected: 11,
            found: 12,
            index: 13,
            expected_value: 1.5,
            found_value: 2.5,
            field: [65; 32],
            reason: [66; 128],
        }
    }

    /// A marker value that a C function must leave in place on error.
    trait Marker: Copy + PartialEq + Debug {
        fn marker() -> Self;
    }
    impl Marker for usize {
        fn marker() -> Self {
            987_654_321
        }
    }
    impl Marker for u64 {
        fn marker() -> Self {
            987_654_321
        }
    }
    impl Marker for RmGraphinvU128 {
        fn marker() -> Self {
            u128_of(0x1234_5678_9abc_def0_1234)
        }
    }
    impl Marker for RmGraphinvPoly {
        fn marker() -> Self {
            RmGraphinvPoly {
                degree: 77,
                coefficients: [i128_of(-5); 33],
            }
        }
    }
    impl Marker for RmGraphinvTutte {
        fn marker() -> Self {
            RmGraphinvTutte {
                x_degree: 77,
                y_degree: 78,
                coefficients: [9; 625],
            }
        }
    }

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
    lift_plain!(usize, u64, u128, IntPoly);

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
            diffs.push(format!(
                "{file} {} {}: error column {} vs code {rc}",
                row.function, row.case, row.error
            ));
        }
        rc
    }

    type Diffs = Vec<String>;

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
        let mut bad =
            |what: &str| diffs.push(format!("{file} {} {}: {what}", row.function, row.case));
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
                    diffs.push(format!(
                        "{file} {} {}: code {rc} vs {want}, or output changed",
                        row.function, row.case
                    ));
                }
                if detail != fault_of(&e, names).detail() {
                    diffs.push(format!(
                        "{file} {} {}: detail differs",
                        row.function, row.case
                    ));
                }
                let mut fresh = T::marker();
                if call(&raw mut fresh, core::ptr::null_mut()) != want || fresh != T::marker() {
                    diffs.push(format!(
                        "{file} {} {}: null detail call differs",
                        row.function, row.case
                    ));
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

    type Export<T> = unsafe extern "C" fn(
        *const RmGraphinvGraph,
        *mut T,
        usize,
        *mut usize,
        *mut RmGraphinvErrorDetail,
    ) -> i32;

    macro_rules! spectrum_fn {
        ($fname:ident, $ty:ty, $file:literal, [$(($name:literal, $core:path, $c:ident)),*]) => {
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
