//! Compares field bytes and floating bits from scoped threads with a serial C replay.
#[cfg(test)]
#[rustfmt::skip]
mod threads {
    use ricemath_graph_invariants::Graph;
    use ricemath_graph_invariants_capi::*;
    #[derive(Debug)]
    struct Row<'a> { function: &'a str, case: &'a str, graph: RmGraphinvGraph, n: usize, f32: bool }
    fn rows(text: &str, f32: bool) -> Vec<Row<'_>> {
        let mut lines = text.lines().filter(|l| !l.starts_with('#') && !l.is_empty());
        let head: Vec<_> = lines.next().expect("header").split('\t').collect();
        let col = |name| head.iter().position(|h| *h == name).expect("column");
        let (f, c, g, i) = (col("function"), col("case"), col("graph"), col("ints"));
        lines.filter_map(|line| {
            let v: Vec<_> = line.split('\t').collect();
            if !["spanning_tree_count", "chromatic_polynomial", "tutte_polynomial", "diameter", "labeled_tree_count", "laplacian_spectrum"].contains(&v[f]) { return None; }
            let graph = if let Some((n, edges)) = v[g].split_once(':') {
                let pairs: Vec<[usize; 2]> = edges.split(',').filter(|s| !s.is_empty()).map(|s| {
                    let (a, b) = s.split_once('-').expect("edge"); [a.parse().expect("vertex"), b.parse().expect("vertex")]
                }).collect();
                Graph::from_edges(n.parse().expect("order"), &pairs).expect("graph")
            } else { Graph::empty(0).expect("empty") };
            Some(Row { function: v[f], case: v[c], graph: graph_of(&graph), n: if v[i] == "-" { 0 } else { v[i].parse().expect("integer") }, f32 })
        }).collect()
    }
    #[derive(Debug, PartialEq, Eq)]
    struct Snapshot { code: i32, output: Vec<u8>, detail: Vec<u8> }
    fn run(row: &Row<'_>) -> Snapshot {
        let mut detail = RmGraphinvErrorDetail { code: -7, set: 31, expected: 7, found: 8, index: 9,
            expected_value: 3.5, found_value: -2.5, field: [65; 32], reason: [66; 128] };
        let mut output = Vec::new();
        macro_rules! bytes { ($($value:expr),* $(,)?) => { $(output.extend_from_slice(&$value.to_le_bytes());)* }; }
        let graph = &raw const row.graph;
        let d = &raw mut detail;
        let code = match row.function {
            "spanning_tree_count" | "labeled_tree_count" => {
                let mut out = u128_of(987_654_321);
                let rc = if row.function == "spanning_tree_count" {
                    // SAFETY: graph, output and detail are separate live aligned objects.
                    unsafe { rm_graphinv_spanning_tree_count(graph, &raw mut out, d) }
                } else {
                    // SAFETY: output and detail are separate live aligned objects.
                    unsafe { rm_graphinv_labeled_tree_count(row.n, &raw mut out, d) }
                };
                bytes!(out.lo, out.hi); rc
            }
            "chromatic_polynomial" => {
                let mut out = RmGraphinvPoly { degree: 77, coefficients: [i128_of(-5); 33] };
                // SAFETY: graph, output and detail are separate live aligned objects.
                let rc = unsafe { rm_graphinv_chromatic_polynomial(graph, &raw mut out, d) };
                bytes!(out.degree); for c in out.coefficients { bytes!(c.lo, c.hi); } rc
            }
            "tutte_polynomial" => {
                let mut out = RmGraphinvTutte { x_degree: 77, y_degree: 78, coefficients: [9; 625] };
                // SAFETY: graph, output and detail are separate live aligned objects.
                let rc = unsafe { rm_graphinv_tutte_polynomial(graph, &raw mut out, d) };
                bytes!(out.x_degree, out.y_degree); for c in out.coefficients { bytes!(c); } rc
            }
            "diameter" => {
                let mut out = 987_654_321_usize;
                // SAFETY: graph, output and detail are separate live aligned objects.
                let rc = unsafe { rm_graphinv_diameter(graph, &raw mut out, d) };
                bytes!(out); rc
            }
            "laplacian_spectrum" => {
                macro_rules! spectrum { ($ty:ty, $c:ident) => {{
                    let mut out = [<$ty>::from(17_u8); 32]; let mut count = 99_usize;
                    // SAFETY: graph, 32-value output, count and detail are separate live objects; fixtures declare at most 32 values.
                    let rc = unsafe { $c(graph, out.as_mut_ptr(), row.n, &raw mut count, d) };
                    bytes!(count); for v in out { bytes!(v.to_bits()); } rc
                }}; }
                if row.f32 { spectrum!(f32, rm_graphinv_laplacian_spectrum_f32) }
                else { spectrum!(f64, rm_graphinv_laplacian_spectrum) }
            }
            other => panic!("unknown function {other}"),
        };
        let result = output; output = Vec::new();
        bytes!(detail.code, detail.set, detail.expected, detail.found, detail.index, detail.expected_value.to_bits(), detail.found_value.to_bits());
        for c in detail.field.iter().chain(detail.reason.iter()) { bytes!(c); }
        Snapshot { code, output: result, detail: output }
    }
    #[test]
    fn scoped_calls_match_serial() {
        let mut rows = rows(include_str!("../../tests/fixtures/exact.tsv"), false);
        rows.extend(self::rows(include_str!("../../tests/fixtures/values.tsv"), false));
        rows.extend(self::rows(include_str!("../../tests/fixtures/values_f32.tsv"), true));
        let mut bad = graph_of(&Graph::petersen()); bad.adjacency[0] |= 1 << 3; bad.adjacency[3] &= !1;
        rows.push(Row { function: "diameter", case: "asymmetric", graph: bad, n: 0, f32: false });
        rows.push(Row { function: "laplacian_spectrum", case: "short", graph: graph_of(&Graph::petersen()), n: 9, f32: false });
        let serial: Vec<_> = rows.iter().map(run).collect();
        for (function, case, code) in [("diameter", "null", 2), ("tutte_polynomial", "k8", 257), ("labeled_tree_count", "limit", 257), ("laplacian_spectrum", "short", 513), ("diameter", "asymmetric", 257)] {
            assert!(rows.iter().zip(&serial).any(|(r, s)| r.function == function && r.case == case && s.code == code), "missing error {function} {case}");
        }
        std::thread::scope(|scope| {
            for thread in 0..4 {
                let (rows, serial) = (&rows, &serial);
                scope.spawn(move || {
                    for _ in 0..3 {
                        for offset in 0..rows.len() {
                            let i = (offset + thread * rows.len() / 4) % rows.len();
                            assert_eq!(run(&rows[i]), serial[i], "thread {thread} row {i}: {:?}", rows[i]);
                        }
                    }
                });
            }
        });
        println!("thread replay: {} rows, {} error rows, {} parallel calls", rows.len(), serial.iter().filter(|s| s.code != 0).count(), rows.len() * 12);
    }
}
