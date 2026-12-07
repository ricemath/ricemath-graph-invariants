//! Replays the characteristic and walk extension rows through the exported C functions and compares
//! the C result directly with the oracle column `o` and the error column of the generated data.
#[cfg(test)]
mod replay_oracle {
    use ricemath_graph_invariants_capi::*;

    const MORE: &str = include_str!("../../tests/data/charpoly_more.tsv");
    const SEIDEL: &str = include_str!("../../tests/data/charpoly_seidel.tsv");

    struct Row<'a> {
        function: &'a str,
        case: &'a str,
        graph: &'a str,
        ints: &'a str,
        error: &'a str,
        o: &'a str,
    }

    fn rows(text: &str) -> Vec<Row<'_>> {
        text.lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .map(|l| {
                let v: Vec<&str> = l.split('\t').collect();
                assert!(v.len() >= 6, "short row {l}");
                Row {
                    function: v[0],
                    case: v[1],
                    graph: v[2],
                    ints: v[3],
                    error: v[4],
                    o: v[5],
                }
            })
            .collect()
    }

    fn zero_detail() -> RmGraphinvErrorDetail {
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

    fn dirty() -> RmGraphinvErrorDetail {
        RmGraphinvErrorDetail {
            code: -7,
            set: 21,
            expected: 7,
            found: 14,
            index: 21,
            expected_value: 3.5,
            found_value: 2.0,
            field: [65; 32],
            reason: [66; 128],
        }
    }

    /// Builds the C graph of a row through the exported edge-list builder.
    fn c_graph(row: &Row<'_>) -> RmGraphinvGraph {
        let (n, list) = row.graph.split_once(':').expect("graph column");
        let n: usize = n.parse().expect("n");
        let edges: Vec<usize> = list
            .split(',')
            .filter(|s| !s.is_empty() && *s != "-")
            .flat_map(|s| s.split('-').map(|x| x.parse::<usize>().expect("vertex")))
            .collect();
        let mut out = RmGraphinvGraph {
            n: 0,
            adjacency: [0; 32],
        };
        let mut detail = dirty();
        // SAFETY: edges, out and detail are live, aligned and separate.
        let rc = unsafe {
            rm_graphinv_graph_from_edges(
                n,
                edges.as_ptr().cast(),
                edges.len() / 2,
                &raw mut out,
                &raw mut detail,
            )
        };
        assert_eq!(rc, 0, "{} {}", row.function, row.case);
        out
    }

    /// The code that the error column documents for the named inputs of the function.
    fn oracle_code(row: &Row<'_>, names: &[&str]) -> i32 {
        if row.error == "-" {
            return 0;
        }
        if let Some(name) = row.error.strip_prefix("InvalidInput:") {
            let k = names.iter().position(|n| *n == name).expect("input name");
            return 1 + 256 * (i32::try_from(k).expect("index") + 1);
        }
        if row.error == "NoValue" {
            return 2;
        }
        5
    }

    fn oracle_poly(o: &str) -> RmGraphinvPoly {
        let c: Vec<i128> = o
            .split(',')
            .map(|x| x.parse().expect("coefficient"))
            .collect();
        let degree = u32::try_from(c.len() - 1).expect("degree");
        RmGraphinvPoly {
            degree,
            coefficients: core::array::from_fn(|k| i128_of(c.get(k).copied().unwrap_or(0))),
        }
    }

    type PolyExport = unsafe extern "C" fn(
        *const RmGraphinvGraph,
        *mut RmGraphinvPoly,
        *mut RmGraphinvErrorDetail,
    ) -> i32;
    type WalkExport = unsafe extern "C" fn(
        *const RmGraphinvGraph,
        u32,
        *mut RmGraphinvU128,
        *mut RmGraphinvErrorDetail,
    ) -> i32;

    fn poly_export(name: &str) -> Option<PolyExport> {
        match name {
            "signless_laplacian_characteristic_polynomial" => {
                Some(rm_graphinv_signless_laplacian_characteristic_polynomial)
            }
            "distance_characteristic_polynomial" => {
                Some(rm_graphinv_distance_characteristic_polynomial)
            }
            "seidel_characteristic_polynomial" => {
                Some(rm_graphinv_seidel_characteristic_polynomial)
            }
            _ => None,
        }
    }

    fn walk_export(name: &str) -> Option<WalkExport> {
        match name {
            "walk_count" => Some(rm_graphinv_walk_count),
            "closed_walk_count" => Some(rm_graphinv_closed_walk_count),
            _ => None,
        }
    }

    /// Checks one call: the value on success, the code and an untouched output on error.
    fn check<T: Copy + PartialEq + core::fmt::Debug>(
        row: &Row<'_>,
        want_code: i32,
        want: Option<T>,
        marker: T,
        call: &dyn Fn(*mut T, *mut RmGraphinvErrorDetail) -> i32,
        diffs: &mut Vec<String>,
    ) {
        let mut out = marker;
        let mut detail = dirty();
        let rc = call(&raw mut out, &raw mut detail);
        let tag = format!("{} {}", row.function, row.case);
        if rc != want_code {
            diffs.push(format!("{tag}: code {rc} vs oracle {want_code}"));
        }
        if let Some(v) = want {
            if out != v {
                diffs.push(format!("{tag}: value differs from o column"));
            }
            if detail != zero_detail() {
                diffs.push(format!("{tag}: detail not zero"));
            }
        } else {
            if out != marker {
                diffs.push(format!("{tag}: output changed on error"));
            }
            if detail.code != want_code {
                diffs.push(format!("{tag}: detail code {} vs {want_code}", detail.code));
            }
            let mut fresh = marker;
            if call(&raw mut fresh, core::ptr::null_mut()) != want_code || fresh != marker {
                diffs.push(format!("{tag}: null detail call differs"));
            }
        }
    }

    // Given the generated characteristic/walk rows, when the C exports run,
    // then each value equals the oracle column and each error the error column.
    #[test]
    fn characteristic_and_walk_match_oracle() {
        let mut diffs = Vec::new();
        let mut seen: Vec<&str> = Vec::new();
        let (mut rows_done, mut errors) = (0, 0);
        let poly_marker = RmGraphinvPoly {
            degree: 77,
            coefficients: [i128_of(-5); 33],
        };
        let walk_marker = u128_of(0x1234_5678_9abc_def0_1234);
        for text in [MORE, SEIDEL] {
            for row in rows(text) {
                let g = c_graph(&row);
                if let Some(export) = poly_export(row.function) {
                    let code = oracle_code(&row, &["g", "out"]);
                    let want = (code == 0).then(|| oracle_poly(row.o));
                    // SAFETY: graph, output and detail are separate live objects.
                    let call = |o, d| unsafe { export(&raw const g, o, d) };
                    check(&row, code, want, poly_marker, &call, &mut diffs);
                } else if let Some(export) = walk_export(row.function) {
                    let k = u32::try_from(row.ints.parse::<u64>().expect("k")).expect("k fits");
                    let code = oracle_code(&row, &["g", "k", "out"]);
                    let want = (code == 0).then(|| u128_of(row.o.parse::<u128>().expect("count")));
                    // SAFETY: graph, output and detail are separate live objects.
                    let call = |o, d| unsafe { export(&raw const g, k, o, d) };
                    check(&row, code, want, walk_marker, &call, &mut diffs);
                } else {
                    panic!("unexpected function {}", row.function);
                }
                rows_done += 1;
                if row.error != "-" {
                    errors += 1;
                }
                if !seen.contains(&row.function) {
                    seen.push(row.function);
                }
            }
        }
        assert!(diffs.is_empty(), "{diffs:#?}");
        assert_eq!(seen.len(), 5, "{seen:?}");
        assert!(errors > 0);
        println!(
            "C oracle replay: {rows_done} rows, {errors} error rows, {} functions",
            seen.len()
        );
    }

    // Given a null graph or a null output, when each of the five exports runs,
    // then kind 3 is returned with the input position (259 for g, 515 or 771 for out).
    #[test]
    fn characteristic_and_walk_null_pointers() {
        let good = RmGraphinvGraph {
            n: 0,
            adjacency: [0; 32],
        };
        for name in [
            "signless_laplacian_characteristic_polynomial",
            "distance_characteristic_polynomial",
            "seidel_characteristic_polynomial",
        ] {
            let export = poly_export(name).expect("export");
            let mut out = RmGraphinvPoly {
                degree: 77,
                coefficients: [i128_of(-5); 33],
            };
            let mut detail = dirty();
            // SAFETY: a null graph is rejected before use.
            let rc = unsafe { export(core::ptr::null(), &raw mut out, &raw mut detail) };
            assert_eq!((rc, detail.code), (259, 259), "{name}");
            // SAFETY: a null output is rejected before use.
            let rc = unsafe { export(&raw const good, core::ptr::null_mut(), &raw mut detail) };
            assert_eq!((rc, detail.code), (515, 515), "{name}");
        }
        for name in ["walk_count", "closed_walk_count"] {
            let export = walk_export(name).expect("export");
            let mut out = u128_of(9);
            let mut detail = dirty();
            // SAFETY: a null graph is rejected before use.
            let rc = unsafe { export(core::ptr::null(), 1, &raw mut out, &raw mut detail) };
            assert_eq!((rc, detail.code), (259, 259), "{name}");
            // SAFETY: a null output is rejected before use.
            let rc = unsafe { export(&raw const good, 1, core::ptr::null_mut(), &raw mut detail) };
            assert_eq!((rc, detail.code), (771, 771), "{name}");
        }
    }
}
