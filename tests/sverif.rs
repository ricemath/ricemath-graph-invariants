//! Independent fresh oracle replay and release boundary verification.
#[cfg(test)]
mod common;
use ricemath_graph_invariants::{self as r, Error, Float, Graph};

fn exact(f: &str, g: &Graph, ints: &[i128]) -> Result<Vec<i128>, Error> {
    use r::{charpoly::*, chromatic::*, independence::*, matching::*, metric::*, tutte::*, *};
    let k = || u32::try_from(ints[0]).unwrap();
    let v = || usize::try_from(ints[0]).unwrap();
    Ok(match f {
        "signless_laplacian_characteristic_polynomial" => {
            common::poly(&signless_laplacian_characteristic_polynomial(g)?)
        }
        "distance_characteristic_polynomial" => {
            common::poly(&distance_characteristic_polynomial(g)?)
        }
        "seidel_characteristic_polynomial" => common::poly(&seidel_characteristic_polynomial(g)?),
        "walk_count" => common::one(walk_count(g, k())?),
        "closed_walk_count" => common::one(closed_walk_count(g, k())?),
        "chromatic_index" => common::one(chromatic_index(g)?),
        "acyclic_orientation_count" => common::one(acyclic_orientation_count(g)?),
        "proper_colouring_count" => common::one(proper_colouring_count(g, k())?),
        "line_graph" => {
            let l = line_graph(g)?;
            let mut d: Vec<i128> = (0..l.order()).map(|u| l.degree(u) as i128).collect();
            d.sort_unstable();
            [vec![l.order() as i128, l.size() as i128], d].concat()
        }
        "matching_number" => common::one(matching_number(g)),
        "maximum_matching" => {
            let mut out = vec![[usize::MAX; 2]; g.order() + 1];
            let c = maximum_matching(g, &mut out)?;
            let mut used = 0_u32;
            for &[a, b] in out.iter().take(c) {
                assert!(g.has_edge(a, b) && used & (1 << a | 1 << b) == 0);
                used |= 1 << a | 1 << b;
            }
            common::one(c)
        }
        "hosoya_index" => common::one(hosoya_index(g)),
        "edge_cover_number" => common::one(edge_cover_number(g)?),
        "domination_polynomial" => common::poly(&domination_polynomial(g)?),
        "domination_number" => common::one(domination_number(g)?),
        "independent_domination_number" => common::one(independent_domination_number(g)),
        "vertex_cover_number" => common::one(vertex_cover_number(g)),
        "flow_polynomial" => common::poly(&flow_polynomial(g)?),
        "reliability_polynomial" => common::poly(&reliability_polynomial(g)?),
        "eccentricity" => common::one(eccentricity(g, v())?),
        "center" => common::one(center(g)?),
        "periphery" => common::one(periphery(g)?),
        "is_bipartite" => common::one(is_bipartite(g)),
        "odd_girth" => common::one(odd_girth(g)?),
        "hyper_wiener_index" => common::one(hyper_wiener_index(g)?),
        "degree_distance" => common::one(degree_distance(g)?),
        "gutman_index" => common::one(gutman_index(g)?),
        "characteristic_polynomial" => common::poly(&characteristic_polynomial(g)?),
        "laplacian_characteristic_polynomial" => {
            common::poly(&laplacian_characteristic_polynomial(g)?)
        }
        "chromatic_polynomial" => common::poly(&chromatic_polynomial(g)),
        "matching_polynomial" => common::poly(&matching_polynomial(g)),
        "independence_polynomial" => common::poly(&independence_polynomial(g)),
        "clique_polynomial" => common::poly(&clique_polynomial(g)),
        "tutte_polynomial" => common::tutte(&tutte_polynomial(g)?),
        "chromatic_number" => common::one(chromatic_number(g)),
        "independence_number" => common::one(independence_number(g)),
        "clique_number" => common::one(clique_number(g)),
        "perfect_matching_count" => common::one(perfect_matching_count(g)),
        "spanning_tree_count" => common::one(spanning_tree_count(g)?),
        "component_count" => common::one(component_count(g)),
        "diameter" => common::one(diameter(g)?),
        "radius" => common::one(radius(g)?),
        "wiener_index" => common::one(wiener_index(g)?),
        "girth" => common::one(girth(g)?),
        "triangle_count" => common::one(triangle_count(g)),
        _ => panic!("unhandled fresh function {f}"),
    })
}
fn spectra<T: Float>(f: &str, g: &Graph) -> Vec<T> {
    let call = match f {
        "adjacency_spectrum" => r::adjacency_spectrum::<T>,
        "laplacian_spectrum" => r::laplacian_spectrum::<T>,
        "signless_laplacian_spectrum" => r::signless_laplacian_spectrum::<T>,
        "normalized_laplacian_spectrum" => r::normalized_laplacian_spectrum::<T>,
        _ => panic!("unknown spectrum {f}"),
    };
    common::spectrum(g, &[g.order()], call).unwrap()
}
fn count(f: &str, n: usize) -> Result<u128, Error> {
    use r::families::*;
    match f {
        "labeled_graph_count" => labeled_graph_count(n),
        "connected_labeled_graph_count" => connected_labeled_graph_count(n),
        "labeled_tree_count" => labeled_tree_count(n),
        "unlabeled_graph_count" => unlabeled_graph_count(n),
        "unlabeled_tree_count" => unlabeled_tree_count(n),
        "unlabeled_connected_graph_count" => unlabeled_connected_graph_count(n),
        "unlabeled_forest_count" => unlabeled_forest_count(n),
        "labeled_even_graph_count" => labeled_even_graph_count(n),
        "labeled_bicoloured_graph_count" => labeled_bicoloured_graph_count(n),
        "labeled_rooted_tree_count" => labeled_rooted_tree_count(n),
        "labeled_forest_count" => labeled_forest_count(n),
        "unlabeled_rooted_tree_count" => unlabeled_rooted_tree_count(n),
        _ => panic!("unknown count {f}"),
    }
}
/// Integer-argument rows: a fresh n, or a proof row that fixtures exhaust every valid n.
fn count_row(c: &[&str]) {
    let n: usize = c[3].parse().unwrap();
    if c[4] == "Exhausted" {
        // The generator proved that every n in 0..=limit is in a fixture; n = limit is the last
        // valid input and limit + 1 the first invalid one, so no unseen valid input exists.
        assert!(count(c[0], n).is_ok(), "{}", c[0]);
        for column in [c[5], c[9]].into_iter().filter(|s| *s != "-") {
            assert_eq!(count(c[0], n), Ok(column.parse().unwrap()), "{} {n}", c[0]);
        }
        assert!(matches!(
            count(c[0], n + 1),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        return;
    }
    let want: u128 = c[5].parse().unwrap();
    assert_eq!(count(c[0], n), Ok(want), "{} {n}", c[0]);
    if c[9] != "-" {
        assert_eq!(count(c[0], n), Ok(c[9].parse().unwrap()), "{} {n} S", c[0]);
    }
}
fn check_spectrum<T: Float>(c: &[&str], g: &Graph, line: &str) {
    let y = spectra::<T>(c[0], g);
    let o = common::nums(c[5]);
    assert_eq!(y.len(), o.len());
    let k = common::num(c[if T::MANTISSA_DIGITS == 53 { 7 } else { 8 }]);
    let scale = o.iter().fold(1.0_f64, |a, b| a.max(b.abs()));
    assert!(k <= 64.0);
    for column in [c[5], c[6], c[9]].into_iter().filter(|s| *s != "-") {
        let expected = common::nums(column);
        assert_eq!(y.len(), expected.len());
        for (a, b) in y.iter().zip(expected) {
            assert!(
                common::within((a.to_f64() - b).abs(), k * common::eps::<T>() * scale),
                "{line}: {a:?}"
            );
        }
    }
}
fn fresh<T: Float>() {
    let mut rows = 0;
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(3)
    {
        let c: Vec<_> = line.split('\t').collect();
        if c[2] == "-" {
            count_row(&c);
            rows += 1;
            continue;
        }
        let g = common::graph(c[2]);
        let ints: Vec<i128> = if c[3] == "-" || c[0].ends_with("_spectrum") {
            vec![]
        } else {
            common::exact(c[3])
        };
        if c[0].ends_with("_spectrum") {
            check_spectrum::<T>(&c, &g, line);
        } else {
            let got = exact(c[0], &g, &ints);
            match c[4] {
                "-" => {
                    let v = got.unwrap();
                    for column in [c[5], c[6], c[9]].into_iter().filter(|s| *s != "-") {
                        assert_eq!(v, common::exact(column), "{line}");
                    }
                }
                "NoValue" => assert!(matches!(got, Err(Error::NoValue { .. })), "{line}"),
                e => assert!(
                    matches!(got, Err(Error::InvalidInput { name, .. }) if Some(name) == e.strip_prefix("InvalidInput:")),
                    "{line}"
                ),
            }
        }
        rows += 1;
    }
    assert!(rows > 100);
}
#[test]
fn fresh_f64() {
    fresh::<f64>();
}
#[test]
fn fresh_f32() {
    fresh::<f32>();
}

const D2_SPECS: [&str; 18] = [
    include_str!("../spec/spectrum.yaml"),
    include_str!("../spec/trees.yaml"),
    include_str!("../spec/charpoly.yaml"),
    include_str!("../spec/charpoly_more.yaml"),
    include_str!("../spec/charpoly_seidel.yaml"),
    include_str!("../spec/chromatic.yaml"),
    include_str!("../spec/chromatic_more.yaml"),
    include_str!("../spec/tutte.yaml"),
    include_str!("../spec/tutte_more.yaml"),
    include_str!("../spec/matching.yaml"),
    include_str!("../spec/matching_more.yaml"),
    include_str!("../spec/independence.yaml"),
    include_str!("../spec/domination.yaml"),
    include_str!("../spec/families.yaml"),
    include_str!("../spec/families_more.yaml"),
    include_str!("../spec/families_euler.yaml"),
    include_str!("../spec/metric.yaml"),
    include_str!("../spec/metric_more.yaml"),
];
fn spec_functions(spec: &str) -> Vec<&str> {
    let line = spec.lines().find(|l| l.starts_with("functions:")).unwrap();
    line["functions:".len()..]
        .trim()
        .trim_matches(['[', ']'])
        .split(',')
        .map(str::trim)
        .collect()
}
/// Route S agrees with route O on one row: exact rows by equality, spectra within 1e-12 * scale.
fn route_s_matches(c: &[&str]) -> bool {
    if c[0].ends_with("_spectrum") {
        let (o, s) = (common::nums(c[5]), common::nums(c[9]));
        let scale = o.iter().fold(1.0_f64, |a, b| a.max(b.abs()));
        o.len() == s.len()
            && o.iter()
                .zip(&s)
                .all(|(a, b)| common::within((a - b).abs(), 1e-12 * scale))
    } else {
        c[5] == c[9]
    }
}
// Given the fresh TSV, when route S is read, then each D2 module has route S values equal to
// route O, and each graph function has 3 to 6 fresh graph inputs per argument.
#[test]
fn fresh_route_s_agrees() {
    let rows: Vec<Vec<&str>> = include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(3)
        .map(|l| l.split('\t').collect())
        .collect();
    for spec in D2_SPECS {
        let names = spec_functions(spec);
        let mut with_s = 0;
        for c in rows.iter().filter(|c| names.contains(&c[0])) {
            assert_eq!(c.len(), 10, "{c:?}");
            if c[9] != "-" {
                assert!(route_s_matches(c), "route S differs from route O: {c:?}");
                with_s += 1;
            }
        }
        assert!(with_s >= 3, "{names:?}: {with_s} route S rows");
    }
    let mut inputs = std::collections::BTreeMap::<(&str, &str), usize>::new();
    for c in rows.iter().filter(|c| c[2] != "-") {
        let arg = match c[0] {
            "walk_count" | "closed_walk_count" | "proper_colouring_count" => c[3],
            "eccentricity" if c[3] == "0" => "0",
            _ => "",
        };
        *inputs.entry((c[0], arg)).or_default() += 1;
    }
    for (key, n) in inputs {
        assert!((3..=6).contains(&n), "{key:?}: {n} inputs");
    }
}

// Given output sentinels, when spectra run, then only the first n slots change (D3.5).
#[test]
fn sentinels_and_short_outputs() {
    for call in [
        r::adjacency_spectrum::<f64>,
        r::laplacian_spectrum,
        r::signless_laplacian_spectrum,
        r::normalized_laplacian_spectrum,
    ] {
        let g = Graph::path(6).unwrap();
        let mut reference = [0.0; 6];
        call(&g, &mut reference).unwrap();
        for v in [
            0.0,
            -0.0,
            -1.0,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::from_bits(1),
            f64::MAX,
        ] {
            let mut out = [v; 7];
            assert_eq!(call(&g, &mut out), Ok(6));
            assert_eq!(out[6].to_bits(), v.to_bits());
            for (a, b) in out.iter().zip(reference) {
                assert_eq!(a.to_bits(), b.to_bits());
            }
        }
        assert!(matches!(
            call(&g, &mut [0.0; 5]),
            Err(Error::InvalidInput { name: "out", .. })
        ));
    }
}

// Given the binding rows D5.1-D5.18, when the report is graded, then each row names present
// evidence files that exist, the closed rows are `yes`, and the open rows stay SKIPPED.
#[test]
fn binding_inventory_evidence() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/sverif").is_dir() {
        println!("SKIP binding inventory: docs/sverif is absent from this package");
        return;
    }
    let report = std::fs::read_to_string(root.join("docs/sverif/report.md")).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for n in 1..=18 {
        let key = format!("| D5.{n} |");
        let row = report
            .lines()
            .find(|l| l.starts_with(&key))
            .unwrap_or_else(|| panic!("missing row {key}"));
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        let (status, lead) = if ![6, 7, 8, 15, 17].contains(&n) {
            ("yes", "Repair:")
        } else if [6, 7, 8, 15, 17].contains(&n) {
            ("yes", "Recheck 3, closed:")
        } else {
            ("SKIPPED", "Recheck 3, still open:")
        };
        assert!(cells[2] == status && cells[3].starts_with(lead), "{row}");
        let named: Vec<_> = cells[3]
            .split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == ':')
            .filter(|w| {
                w.contains('/') && [".rs", ".mjs", ".py", ".go"].iter().any(|e| w.ends_with(e))
            })
            .collect();
        assert!(!named.is_empty(), "{row}: names no evidence file");
        for file in named {
            assert!(root.join(file).is_file(), "{row}: {file} is absent");
        }
    }
    let scope = report.lines().find(|l| l.starts_with("| D5.18 |")).unwrap();
    assert!(scope.contains("pyo3 is present") && root.join("python/pyo3").is_dir());
}

type SpecFn<T> = fn(&Graph, &mut [T]) -> Result<usize, Error>;
fn sentinels<T: Float>() {
    let calls: [SpecFn<T>; 4] = [
        r::adjacency_spectrum::<T>,
        r::laplacian_spectrum,
        r::signless_laplacian_spectrum,
        r::normalized_laplacian_spectrum,
    ];
    for call in calls {
        let g = Graph::path(6).unwrap();
        let mut reference = [T::ZERO; 6];
        call(&g, &mut reference).unwrap();
        let specials = [
            0.0_f64,
            -0.0,
            -1.0,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::from(f32::from_bits(1)),
            f64::from(f32::MAX),
            f64::from(f32::MIN_POSITIVE),
        ];
        for v in specials {
            let s = T::from_f64(v);
            let mut out = [s; 8];
            assert_eq!(call(&g, &mut out), Ok(6));
            assert_eq!(out[6].to_f64().to_bits(), s.to_f64().to_bits());
            assert_eq!(out[7].to_f64().to_bits(), s.to_f64().to_bits());
            for (a, b) in out.iter().zip(reference) {
                assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
            }
        }
        assert!(matches!(
            call(&g, &mut [T::ZERO; 5]),
            Err(Error::InvalidInput { name: "out", .. })
        ));
    }
}
// Given f32 and f64 output sentinels, when spectra run, then only the first n slots change.
#[test]
fn sentinels_both_precisions() {
    sentinels::<f32>();
    sentinels::<f64>();
}

fn specials<T: Float>() {
    let bits = |x: T| x.to_f64().to_bits();
    assert!(!T::from_f64(f64::NAN).is_finite());
    assert!(!T::from_f64(f64::INFINITY).is_finite());
    assert_eq!(
        bits(T::from_f64(f64::NEG_INFINITY)),
        f64::NEG_INFINITY.to_bits()
    );
    assert_eq!(bits(T::from_f64(-0.0)), (-0.0_f64).to_bits());
    assert_eq!(bits(T::from_f64(-0.0).abs()), 0.0_f64.to_bits());
    assert_eq!(
        bits(T::from_f64(f64::NEG_INFINITY).abs()),
        f64::INFINITY.to_bits()
    );
    assert!(T::from_f64(f64::NAN).abs().to_f64().is_nan());
    assert!(T::from_f64(-1.0).sqrt().to_f64().is_nan());
    assert_eq!(
        bits(T::from_f64(f64::INFINITY).sqrt()),
        f64::INFINITY.to_bits()
    );
    assert_eq!(bits(T::from_f64(4.0).sqrt()), 2.0_f64.to_bits());
    assert_eq!(bits(T::from_f64(0.0).sqrt()), 0.0_f64.to_bits());
    assert_eq!(bits(T::from_usize(3)), 3.0_f64.to_bits());
    assert_eq!(bits(T::from_u32(7)), 7.0_f64.to_bits());
    assert_eq!(bits(T::ZERO), 0.0_f64.to_bits());
    assert_eq!(bits(T::ONE), 1.0_f64.to_bits());
    assert_eq!(bits(T::HALF), 0.5_f64.to_bits());
}
// Given the Float special values, when conversions and sqrt run, then IEEE bits hold.
#[test]
fn float_special_values() {
    specials::<f32>();
    specials::<f64>();
    // A value above the f32 range converts to infinity; a subnormal converts exactly.
    assert!(!<f32 as Float>::from_f64(1e300).is_finite());
    let tiny = f64::from(f32::from_bits(1));
    assert_eq!(
        <f32 as Float>::from_f64(tiny).to_f64().to_bits(),
        tiny.to_bits()
    );
    assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
    assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
}

// Given two invalid arguments at once, when the call runs, then the documented check order holds.
#[test]
fn float_and_boundary_contracts() {
    use r::metric::*;
    // eccentricity: v is checked first, then connectivity.
    let two = Graph::from_edges(4, &[[0, 1], [2, 3]]).unwrap();
    assert!(matches!(
        eccentricity(&two, 4),
        Err(Error::InvalidInput { name: "v", .. })
    ));
    assert!(matches!(eccentricity(&two, 0), Err(Error::NoValue { .. })));
    let empty = Graph::empty(0).unwrap();
    for v in [0, usize::MAX] {
        assert!(matches!(
            eccentricity(&empty, v),
            Err(Error::InvalidInput { name: "v", .. })
        ));
    }
    walk_boundaries();
    size_boundaries();
}
fn walk_boundaries() {
    use r::charpoly::*;
    // walk counts: k above 128 is rejected before any overflow; k = 128 overflows on K32.
    let k32 = Graph::complete(32).unwrap();
    for k in [129, u32::MAX] {
        assert!(matches!(
            walk_count(&k32, k),
            Err(Error::InvalidInput { name: "k", .. })
        ));
        assert!(matches!(
            closed_walk_count(&k32, k),
            Err(Error::InvalidInput { name: "k", .. })
        ));
    }
    assert!(matches!(walk_count(&k32, 128), Err(Error::NoValue { .. })));
    assert!(matches!(
        closed_walk_count(&k32, 128),
        Err(Error::NoValue { .. })
    ));
}
fn size_boundaries() {
    use r::chromatic::*;
    // size limits of the edge-subset routines.
    let k9 = Graph::complete(9).unwrap();
    assert!(matches!(
        line_graph(&k9),
        Err(Error::InvalidInput { name: "g", .. })
    ));
    assert!(matches!(
        chromatic_index(&k9),
        Err(Error::InvalidInput { name: "g", .. })
    ));
}

fn bad<T: core::fmt::Debug>(r: &Result<T, Error>, want: &str) {
    assert!(
        matches!(r, Err(Error::InvalidInput { name, .. }) if *name == want),
        "want InvalidInput {want}, got {r:?}"
    );
}
fn none<T: core::fmt::Debug>(r: &Result<T, Error>) {
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
}

// Given each limit of dod.md D3, when boundary_matrix runs, then the predecessor and the
// boundary succeed and the successor gives the documented error (D3.1, D3.2, D3.9-D3.19).
#[test]
fn boundary_matrix() {
    graph_limits();
    builder_limits();
    edge_limits();
    family_limits();
    argument_limits();
}
fn graph_limits() {
    // D3.1: orders 31 and 32 are valid, 33 and usize::MAX are not; endpoint n-1 is valid, n is not.
    for n in [0, 31, 32] {
        assert_eq!(Graph::empty(n).unwrap().order(), n);
        assert_eq!(Graph::from_edges(n, &[]).unwrap().order(), n);
    }
    for n in [33, usize::MAX] {
        bad(&Graph::empty(n), "n");
        bad(&Graph::from_edges(n, &[]), "n");
    }
    for n in [2, 31, 32] {
        assert!(
            Graph::from_edges(n, &[[0, n - 1]])
                .unwrap()
                .has_edge(n - 1, 0)
        );
        bad(&Graph::from_edges(n, &[[0, n]]), "edges");
        bad(&Graph::from_edges(n, &[[n, 0]]), "edges");
        bad(&Graph::from_edges(n, &[[0, usize::MAX]]), "edges");
        bad(&Graph::from_edges(n, &[[n - 1, n - 1]]), "edges");
        bad(&Graph::from_edges(n, &[[0, n - 1], [n - 1, 0]]), "edges");
    }
}
fn builder_limits() {
    // D3.2: last invalid, first valid and last valid orders of each builder.
    type Build = fn(usize) -> Result<Graph, Error>;
    let rows: [(Build, usize, usize); 5] = [
        (Graph::path, 0, 32),
        (Graph::complete, 0, 32),
        (Graph::cycle, 3, 32),
        (Graph::star, 1, 32),
        (Graph::wheel, 4, 32),
    ];
    for (f, low, high) in rows {
        for n in [low, low + 1, high - 1, high] {
            assert_eq!(f(n).unwrap().order(), n);
        }
        if low > 0 {
            bad(&f(low - 1), "n");
        }
        bad(&f(high + 1), "n");
        bad(&f(usize::MAX), "n");
    }
    for d in [0, 4, 5] {
        assert_eq!(Graph::hypercube(d).unwrap().order(), 1 << d);
    }
    for d in [6, 64, usize::MAX] {
        bad(&Graph::hypercube(d), "d");
    }
    for (a, b) in [(0, 0), (0, 32), (32, 0), (16, 16), (31, 1)] {
        assert_eq!(Graph::complete_bipartite(a, b).unwrap().order(), a + b);
    }
    for (a, b) in [(16, 17), (33, 0), (0, 33), (usize::MAX, 1), (1, usize::MAX)] {
        bad(&Graph::complete_bipartite(a, b), "a");
    }
    for (r, c) in [
        (0, 0),
        (4, 8),
        (1, 32),
        (32, 1),
        (0, usize::MAX),
        (usize::MAX, 0),
    ] {
        assert_eq!(Graph::grid(r, c).unwrap().order(), r * c);
    }
    for (r, c) in [(3, 11), (1, 33), (33, 1), (usize::MAX, 2), (2, usize::MAX)] {
        bad(&Graph::grid(r, c), "r");
    }
}
fn edge_limits() {
    use r::{chromatic::*, independence::*, tutte::*};
    // D3.11: 31 and 32 edges are valid for line_graph and chromatic_index, 33 is not.
    let c32 = Graph::cycle(32).unwrap();
    let p32 = Graph::path(32).unwrap();
    for g in [&p32, &c32] {
        assert_eq!(line_graph(g).unwrap().order(), g.size());
        assert_eq!(chromatic_index(g), Ok(2));
    }
    let c33 = c32.with_edge(0, 2);
    assert_eq!(c33.size(), 33);
    bad(&line_graph(&c33), "g");
    bad(&chromatic_index(&c33), "g");
    // D3.12: 23 and 24 edges are valid for the Tutte family, 25 is not.
    for e in [23, 24] {
        let g = Graph::path(e + 1).unwrap();
        assert!(tutte_polynomial(&g).is_ok());
        assert!(flow_polynomial(&g).is_ok());
        assert!(reliability_polynomial(&g).is_ok());
    }
    let p26 = Graph::path(26).unwrap();
    bad(&tutte_polynomial(&p26), "g");
    bad(&flow_polynomial(&p26), "g");
    bad(&reliability_polynomial(&p26), "g");
    // D3.13: domination accepts orders 23 and 24, rejects 25 and 32; the others stay defined.
    for n in [23, 24] {
        let g = Graph::empty(n).unwrap();
        assert_eq!(domination_number(&g), Ok(n));
        assert_eq!(domination_polynomial(&g).unwrap().degree(), n);
    }
    for n in [25, 32] {
        let g = Graph::empty(n).unwrap();
        bad(&domination_polynomial(&g), "g");
        bad(&domination_number(&g), "g");
        assert_eq!(independent_domination_number(&g), n);
        assert_eq!(vertex_cover_number(&g), 0);
    }
}
fn family_limits() {
    use r::families::*;
    // D3.15-D3.17: each count accepts its maximum and maximum - 1 and rejects the successor.
    type Count = fn(usize) -> Result<u128, Error>;
    let rows: [(Count, usize, u128); 12] = [
        (labeled_graph_count, 16, 1),
        (connected_labeled_graph_count, 16, 1),
        (labeled_tree_count, 28, 1),
        (unlabeled_graph_count, 16, 1),
        (unlabeled_tree_count, 84, 1),
        (labeled_rooted_tree_count, 27, 0),
        (labeled_forest_count, 28, 1),
        (unlabeled_rooted_tree_count, 84, 0),
        (unlabeled_connected_graph_count, 16, 1),
        (unlabeled_forest_count, 84, 1),
        (labeled_even_graph_count, 17, 1),
        (labeled_bicoloured_graph_count, 20, 1),
    ];
    for (f, max, at_zero) in rows {
        assert_eq!(f(0), Ok(at_zero), "{max}");
        assert!(
            f(1).is_ok() && f(max - 1).is_ok() && f(max).is_ok(),
            "{max}"
        );
        assert!(f(max - 1).unwrap() < f(max).unwrap(), "{max}");
        for n in [max + 1, max + 2, usize::MAX] {
            bad(&f(n), "n");
        }
    }
}
fn argument_limits() {
    use r::{charpoly::*, chromatic::*, matching::*, metric::*, trees::*};
    // D3.9: walk lengths 0, 1 and 128 are accepted when representable, 129 is not.
    for n in [0, 1, 5] {
        let g = Graph::path(n).unwrap();
        assert_eq!(walk_count(&g, 0), Ok(n as u128));
        assert_eq!(closed_walk_count(&g, 0), Ok(n as u128));
    }
    let k2 = Graph::complete(2).unwrap();
    for k in [1, 127, 128] {
        assert_eq!(walk_count(&k2, k), Ok(2));
        assert_eq!(
            closed_walk_count(&k2, k),
            Ok(if k % 2 == 0 { 2 } else { 0 })
        );
    }
    for k in [129, u32::MAX] {
        bad(&walk_count(&k2, k), "k");
        bad(&closed_walk_count(&Graph::empty(0).unwrap(), k), "k");
    }
    // D3.11: colouring count at k = 0 and k = u32::MAX.
    assert_eq!(proper_colouring_count(&Graph::empty(0).unwrap(), 0), Ok(1));
    assert_eq!(proper_colouring_count(&k2, 0), Ok(0));
    let m = u128::from(u32::MAX);
    assert_eq!(proper_colouring_count(&k2, u32::MAX), Ok(m * (m - 1)));
    none(&proper_colouring_count(
        &Graph::complete(32).unwrap(),
        u32::MAX,
    ));
    // D3.14: maximum_matching needs floor(n/2) slots: one fewer fails, exact and one more work.
    for n in [0, 1, 4, 5, 32] {
        let g = Graph::path(n).unwrap();
        let need = n / 2;
        for len in [need, need + 1] {
            let mut out = vec![[usize::MAX; 2]; len];
            assert_eq!(maximum_matching(&g, &mut out), Ok(need));
        }
        if need > 0 {
            let mut out = vec![[usize::MAX; 2]; need - 1];
            bad(&maximum_matching(&g, &mut out), "out");
        }
    }
    // D3.19: v = n - 1 is valid, v = n and usize::MAX are not.
    let c5 = Graph::cycle(5).unwrap();
    assert_eq!(eccentricity(&c5, 4), Ok(2));
    bad(&eccentricity(&c5, 5), "v");
    bad(&eccentricity(&c5, usize::MAX), "v");
    // D2.19: K28 tree count fits u128 and equals Cayley's count; K29 overflows to NoValue.
    assert_eq!(
        spanning_tree_count(&Graph::complete(28).unwrap()),
        r::families::labeled_tree_count(28)
    );
    none(&spanning_tree_count(&Graph::complete(29).unwrap()));
    none(&spanning_tree_count(&Graph::complete(32).unwrap()));
}

// Given two invalid arguments, when paired_invalid_order runs, then the documented first
// error is returned (D3.1, D3.2, D3.19, D3.9).
#[test]
fn paired_invalid_order() {
    use r::{charpoly::*, matching::*, metric::*};
    // The order is checked before any edge.
    bad(&Graph::from_edges(33, &[[0, 0]]), "n");
    bad(
        &Graph::from_edges(usize::MAX, &[[5, 5], [0, 1], [0, 1]]),
        "n",
    );
    // Edges are checked in list order; inside one edge, range comes before loop.
    let reason = |r: Result<Graph, Error>| match r {
        Err(Error::InvalidInput {
            name: "edges",
            reason,
        }) => reason,
        other => panic!("{other:?}"),
    };
    let range = reason(Graph::from_edges(3, &[[0, 3]]));
    let looped = reason(Graph::from_edges(3, &[[1, 1]]));
    let repeated = reason(Graph::from_edges(3, &[[0, 1], [1, 0]]));
    assert!(range != looped && looped != repeated && range != repeated);
    assert_eq!(reason(Graph::from_edges(3, &[[3, 3]])), range);
    assert_eq!(reason(Graph::from_edges(3, &[[1, 1], [0, 3]])), looped);
    assert_eq!(reason(Graph::from_edges(3, &[[0, 3], [1, 1]])), range);
    assert_eq!(
        reason(Graph::from_edges(3, &[[0, 1], [0, 1], [2, 2]])),
        repeated
    );
    // Two oversize dimensions name the first parameter.
    bad(&Graph::complete_bipartite(usize::MAX, usize::MAX), "a");
    bad(&Graph::grid(usize::MAX, usize::MAX), "r");
    bad(&Graph::grid(33, 33), "r");
    // An invalid vertex on a disconnected or empty graph is InvalidInput v, not NoValue.
    let two = Graph::from_edges(4, &[[0, 1], [2, 3]]).unwrap();
    for v in [4, usize::MAX] {
        bad(&eccentricity(&two, v), "v");
    }
    bad(&eccentricity(&Graph::empty(0).unwrap(), 0), "v");
    // An invalid walk length on a graph whose walks would overflow is InvalidInput k.
    let k32 = Graph::complete(32).unwrap();
    bad(&walk_count(&k32, 129), "k");
    bad(&closed_walk_count(&k32, u32::MAX), "k");
    // A short matching buffer is rejected even when the graph has no edge.
    bad(&maximum_matching(&Graph::empty(4).unwrap(), &mut []), "out");
}

fn member_specials<T: Float>() {
    let b = |x: T| x.to_f64().to_bits();
    let min_sub = if T::MANTISSA_DIGITS == 24 {
        f64::from(f32::from_bits(1))
    } else {
        f64::from_bits(1)
    };
    let max = if T::MANTISSA_DIGITS == 24 {
        f64::from(f32::MAX)
    } else {
        f64::MAX
    };
    // Zeros, subnormals, largest finite and infinities round-trip bit for bit.
    for v in [
        0.0,
        -0.0,
        min_sub,
        -min_sub,
        max,
        -max,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        let x = T::from_f64(v);
        assert_eq!(b(x), v.to_bits(), "{v:e}");
        assert_eq!(x.is_finite(), v.is_finite(), "{v:e}");
        assert_eq!(b(x.abs()), v.abs().to_bits(), "{v:e}");
    }
    // NaN of either sign stays NaN through every method and is never finite.
    for v in [f64::NAN, -f64::NAN] {
        let x = T::from_f64(v);
        assert!(x.to_f64().is_nan() && x.abs().to_f64().is_nan() && x.sqrt().to_f64().is_nan());
        assert!(!x.is_finite());
        assert!(!x.abs().to_f64().is_sign_negative());
    }
    // sqrt: signed zero keeps its sign, negatives and -inf give NaN, a subnormal stays positive.
    assert_eq!(b(T::from_f64(-0.0).sqrt()), (-0.0_f64).to_bits());
    assert_eq!(b(T::from_f64(0.0).sqrt()), 0.0_f64.to_bits());
    for v in [-min_sub, -1.0, -max, f64::NEG_INFINITY] {
        assert!(T::from_f64(v).sqrt().to_f64().is_nan(), "{v:e}");
    }
    let root = T::from_f64(min_sub).sqrt();
    assert!(root.is_finite() && root.to_f64() > 0.0);
    assert!(T::from_f64(max).sqrt().is_finite());
    member_integer_specials::<T>();
}

fn member_integer_specials<T: Float>() {
    let b = |x: T| x.to_f64().to_bits();
    // from_u32 is the nearest value; from_usize saturates at u32::MAX as documented.
    let u = T::from_f64(f64::from(u32::MAX));
    assert_eq!(b(T::from_u32(u32::MAX)), b(u));
    let wide = usize::try_from(u64::from(u32::MAX) + 1).unwrap_or(usize::MAX);
    for v in [u32::MAX as usize, wide, usize::MAX] {
        assert_eq!(b(T::from_usize(v)), b(u), "{v}");
    }
    let exact = 1_u32 << T::MANTISSA_DIGITS.min(31);
    assert_eq!(T::from_u32(exact).to_f64(), f64::from(exact));
    assert_eq!(T::from_usize(exact as usize).to_f64(), f64::from(exact));
    assert_eq!(b(T::from_u32(0)), 0.0_f64.to_bits());
    assert_eq!(b(T::from_usize(0)), 0.0_f64.to_bits());
}

// Given f32 and every Float member, when float_member_specials runs, then the documented bits
// hold for NaN, infinities, zeros and subnormals (D3.6).
#[test]
fn float_member_specials() {
    member_specials::<f32>();
    member_specials::<f64>();
    // f32 narrowing: overflow goes to a signed infinity, values below half the smallest
    // subnormal go to a signed zero, and representable values stay exact.
    for (v, want) in [
        (f64::MAX, f32::INFINITY),
        (-f64::MAX, f32::NEG_INFINITY),
        (1e39, f32::INFINITY),
        (f64::from_bits(1), 0.0),
        (-f64::from_bits(1), -0.0),
        (f64::MIN_POSITIVE, 0.0),
        (f64::from(f32::MIN_POSITIVE), f32::MIN_POSITIVE),
        (f64::from(f32::MIN_POSITIVE) / 2.0, f32::MIN_POSITIVE / 2.0),
        (f64::from(0.1_f32), 0.1_f32),
    ] {
        let x = <f32 as Float>::from_f64(v);
        assert_eq!(x.to_bits(), want.to_bits(), "{v:e}");
    }
    assert_eq!(<f32 as Float>::from_f64(f64::MAX), f32::INFINITY);
    assert_eq!(<f32 as Float>::from_f64(-f64::MAX), f32::NEG_INFINITY);
    assert_eq!(
        <f32 as Float>::from_f64(-f64::from_bits(1)).to_bits(),
        (-0.0_f32).to_bits()
    );
    assert_eq!(<f32 as Float>::from_f64(f64::from_bits(1)).to_bits(), 0);
    // Each f32 sentinel bit pattern is preserved by the trait methods.
    for bits in [
        0_u32,
        0x8000_0000,
        1,
        0x8000_0001,
        0x007f_ffff,
        0x7f7f_ffff,
        0x7f80_0000,
        0xff80_0000,
    ] {
        let x = f32::from_bits(bits);
        assert_eq!(<f32 as Float>::from_f64(x.to_f64()).to_bits(), bits);
        assert_eq!(Float::abs(x).to_bits(), bits & 0x7fff_ffff);
        assert_eq!(Float::is_finite(x), x.is_finite());
    }
}

type Tuple = (String, String, String);
fn tuples(text: &str, out: &mut std::collections::HashSet<Tuple>) {
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        if c.len() >= 5 && c[0] != "function" && c[4] != "Exhausted" {
            out.insert((c[0].to_string(), c[2].to_string(), c[3].to_string()));
        }
    }
}

// Given generated inputs, when tuples are compared with every fixture, then none is shared.
#[test]
fn fresh_tuples_absent_from_fixtures() {
    let mut seen = std::collections::HashSet::new();
    for text in [
        include_str!("fixtures/exact.tsv"),
        include_str!("data/charpoly_more.tsv"),
        include_str!("data/charpoly_seidel.tsv"),
        include_str!("data/chromatic_more.tsv"),
        include_str!("data/domination.tsv"),
        include_str!("data/families_euler.tsv"),
        include_str!("data/families_more.tsv"),
        include_str!("data/matching_more.tsv"),
        include_str!("data/metric_more.tsv"),
        include_str!("data/tutte_more.tsv"),
    ] {
        tuples(text, &mut seen);
    }
    let mut fresh = std::collections::HashSet::new();
    tuples(
        include_str!("sverif/generated/fresh_points.tsv"),
        &mut fresh,
    );
    // Exhausted-domain rows replay a boundary that fixtures already hold, so tuples() skips them.
    for t in &fresh {
        assert!(!seen.contains(t), "shared tuple {t:?}");
    }
    // 3 to 6 graph inputs per function and argument (D2 sampler) give a little over 300 tuples.
    assert!(fresh.len() > 300);
}

// Given the 61 spec functions, when replay coverage is counted, then each has fresh rows.
#[test]
fn complete_function_inventory() {
    let mut names = std::collections::BTreeSet::new();
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(3)
    {
        names.insert(line.split('\t').next().unwrap());
    }
    let mut listed = 0;
    for spec in [
        include_str!("../spec/charpoly.yaml"),
        include_str!("../spec/charpoly_more.yaml"),
        include_str!("../spec/charpoly_seidel.yaml"),
        include_str!("../spec/chromatic.yaml"),
        include_str!("../spec/chromatic_more.yaml"),
        include_str!("../spec/domination.yaml"),
        include_str!("../spec/families.yaml"),
        include_str!("../spec/families_euler.yaml"),
        include_str!("../spec/families_more.yaml"),
        include_str!("../spec/independence.yaml"),
        include_str!("../spec/matching.yaml"),
        include_str!("../spec/matching_more.yaml"),
        include_str!("../spec/metric.yaml"),
        include_str!("../spec/metric_more.yaml"),
        include_str!("../spec/spectrum.yaml"),
        include_str!("../spec/trees.yaml"),
        include_str!("../spec/tutte.yaml"),
        include_str!("../spec/tutte_more.yaml"),
    ] {
        let line = spec.lines().find(|l| l.starts_with("functions:")).unwrap();
        for f in line["functions:".len()..]
            .trim()
            .trim_matches(['[', ']'])
            .split(',')
        {
            let f = f.trim();
            assert!(
                names.contains(f),
                "no fresh or exhausted-domain row for {f}"
            );
            listed += 1;
        }
    }
    assert_eq!(listed, 61);
    assert_eq!(names.len(), 61);
}

// Route P on the fresh graphs (D4.1 to D4.20 except D4.13 and D4.15): each identity is checked on
// every distinct graph of fresh_points.tsv, on its relabelings and complement, and on the family
// graphs (complete, cycle, path, complete bipartite, edgeless) of the fresh orders.
fn fresh_graphs() -> Vec<Graph> {
    let mut out: Vec<Graph> = Vec::new();
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(3)
    {
        let field = line.split('\t').nth(2).unwrap();
        if field != "-" {
            let g = common::graph(field);
            if !out.contains(&g) {
                out.push(g);
            }
        }
    }
    out
}
fn relabel(g: &Graph, p: &[usize]) -> Graph {
    let e: Vec<[usize; 2]> = g.edges().map(|[u, v]| [p[u], p[v]]).collect();
    Graph::from_edges(g.order(), &e).unwrap()
}
/// Breadth-first distances from `s`, written here (route P), not by the crate.
fn bfs(g: &Graph, s: usize) -> Vec<Option<u64>> {
    let mut d = vec![None; g.order()];
    d[s] = Some(0);
    let mut queue = std::collections::VecDeque::from([s]);
    while let Some(u) = queue.pop_front() {
        for v in 0..g.order() {
            if g.has_edge(u, v) && d[v].is_none() {
                d[v] = Some(d[u].unwrap() + 1);
                queue.push_back(v);
            }
        }
    }
    d
}
fn is_forest(g: &Graph) -> bool {
    g.size() + r::metric::component_count(g) == g.order()
}
fn is_complete(g: &Graph) -> bool {
    g.size() == g.order() * g.order().saturating_sub(1) / 2
}
fn regular_degree(g: &Graph) -> Option<usize> {
    let d: Vec<usize> = (0..g.order()).map(|v| g.degree(v)).collect();
    d.first().copied().filter(|x| d.iter().all(|y| y == x))
}
fn is_cycle(g: &Graph) -> bool {
    g.order() >= 3 && r::metric::component_count(g) == 1 && regular_degree(g) == Some(2)
}
/// The deletion-contraction functions (chromatic family) run on graphs of at most 9 vertices
/// and 15 edges, the sizes of the fresh chromatic rows, so the test stays under 5 s.
fn chromatic_ok(g: &Graph) -> bool {
    g.order() <= 9 && g.size() <= 15
}
fn max_degree(g: &Graph) -> usize {
    (0..g.order()).map(|v| g.degree(v)).max().unwrap_or(0)
}
/// Spanning forests and connected spanning subgraphs by an edge subset census (route P).
fn census(g: &Graph) -> (i128, i128) {
    let edges: Vec<[usize; 2]> = g.edges().collect();
    let (mut forests, mut connected) = (0, 0);
    for mask in 0_u32..1 << edges.len() {
        let mut parent: Vec<usize> = (0..g.order()).collect();
        let find = |p: &[usize], mut x: usize| {
            while p[x] != x {
                x = p[x];
            }
            x
        };
        let (mut acyclic, mut parts) = (true, g.order());
        for (i, &[u, v]) in edges.iter().enumerate() {
            if mask >> i & 1 == 1 {
                let (a, b) = (find(&parent, u), find(&parent, v));
                if a == b {
                    acyclic = false;
                } else {
                    parent[a] = b;
                    parts -= 1;
                }
            }
        }
        forests += i128::from(acyclic);
        connected += i128::from(parts <= 1);
    }
    (forests, connected)
}
fn falling(k: i128, n: usize) -> i128 {
    (0..n as i128).map(|i| k - i).product()
}
fn sign(e: usize) -> i128 {
    if e % 2 == 0 { 1 } else { -1 }
}
type Spec<T> = fn(&Graph, &mut [T]) -> Result<usize, Error>;
/// A small count as f64, exact for the test graphs.
fn fl(x: usize) -> f64 {
    f64::from(u32::try_from(x).unwrap())
}
/// A small exponent as u32.
fn ex(x: usize) -> u32 {
    u32::try_from(x).unwrap()
}
/// A nonnegative count as i128.
fn si(x: u128) -> i128 {
    i128::try_from(x).unwrap()
}
/// D4.2, D4.3 and the spectral part of D4.4, with bounds that grow with n, the degree and eps.
fn spectral_identities<T: Float>(g: &Graph) {
    use r::metric::*;
    let (n, m) = (g.order(), fl(g.size()));
    let bound = |scale: f64| 64.0 * fl(n.max(1)) * common::eps::<T>() * scale.max(1.0);
    let f = |call: Spec<T>| -> Vec<f64> {
        let mut v: Vec<f64> = common::spectrum::<T>(g, &[n], call)
            .unwrap()
            .iter()
            .map(|x| x.to_f64())
            .collect();
        v.sort_by(f64::total_cmp);
        v
    };
    let (a, l, q, nl) = (
        f(r::adjacency_spectrum::<T>),
        f(r::laplacian_spectrum::<T>),
        f(r::signless_laplacian_spectrum::<T>),
        f(r::normalized_laplacian_spectrum::<T>),
    );
    let d = fl(max_degree(g));
    // D4.2: trace zero, squared trace 2m, bipartite symmetry.
    assert!(
        common::within(a.iter().sum::<f64>().abs(), bound(d)),
        "{g:?}"
    );
    let sq = a.iter().map(|x| x * x).sum::<f64>();
    assert!(
        common::within((sq - 2.0 * m).abs(), 4.0 * bound(d * d)),
        "{g:?}"
    );
    if is_bipartite(g) {
        for (x, y) in a.iter().zip(a.iter().rev()) {
            assert!(common::within((x + y).abs(), bound(d)), "{g:?}");
        }
    }
    // D4.3: L trace 2m, zero multiplicity c, Q = L on bipartite graphs, normalized in [0, 2].
    let tol = bound(2.0 * d);
    assert!(
        common::within((l.iter().sum::<f64>() - 2.0 * m).abs(), tol),
        "{g:?}"
    );
    let zero = 10.0 * tol;
    let zeros = l.iter().filter(|x| x.abs() <= zero).count();
    assert_eq!(zeros, component_count(g), "{g:?}");
    if is_bipartite(g) {
        for (x, y) in l.iter().zip(&q) {
            assert!(common::within((x - y).abs(), tol), "{g:?}");
        }
    }
    for x in &nl {
        assert!(*x >= -bound(2.0) && *x <= 2.0 + bound(2.0), "{g:?}");
    }
    // D4.4: tau = product of the nonzero L eigenvalues / n on connected graphs.
    if component_count(g) == 1 && n > 0 {
        let tau = r::trees::spanning_tree_count(g)
            .unwrap()
            .to_string()
            .parse::<f64>()
            .unwrap();
        let prod: f64 = l.iter().filter(|x| x.abs() > zero).product::<f64>() / fl(n);
        let rel = 4.0 * fl(n) * tol;
        assert!(
            (prod - tau).abs() <= rel * tau.max(1.0),
            "{g:?} {prod} {tau}"
        );
    }
}
/// The exact identities of D4.1 and D4.4 to D4.12, D4.14, D4.18 to D4.20 on one graph.
fn graph_identities(g: &Graph, small: bool) {
    use r::{charpoly::*, independence::*, metric::*};
    let (n, m) = (g.order(), g.size());
    let c = component_count(g);
    let tri = i128::from(triangle_count(g));
    let tau = r::trees::spanning_tree_count(g).ok().map(si);
    // D4.1: the complement is an involution; clique(G) = independence(complement G).
    let gc = g.complement();
    assert_eq!(gc.complement(), *g);
    if small {
        assert_eq!(clique_polynomial(g), independence_polynomial(&gc), "{g:?}");
    }
    // D4.7: walks of length one and closed walks of lengths two and three; regular walks n d^k.
    assert_eq!(walk_count(g, 1), Ok(2 * m as u128));
    assert_eq!(closed_walk_count(g, 2), Ok(2 * m as u128));
    assert_eq!(
        closed_walk_count(g, 3),
        Ok(6 * u128::try_from(tri).unwrap())
    );
    if let Some(d) = regular_degree(g) {
        for k in 0..6 {
            assert_eq!(
                walk_count(g, k),
                Ok(n as u128 * (d as u128).pow(k)),
                "{g:?}"
            );
        }
    }
    if small {
        charpoly_identities(g, &gc, tau);
    }
    // D4.4: closed forms.
    if is_forest(g) {
        assert_eq!(tau, Some(i128::from(c == 1)));
    }
    if is_cycle(g) {
        assert_eq!(tau, Some(n as i128));
    }
    if is_complete(g) && n >= 2 {
        assert_eq!(tau, Some((n as i128).pow(ex(n) - 2)));
    }
    eccentricity_identities(g);
    if c == 1 && n > 0 {
        distance_identities(g, &gc);
    }
    if small {
        exponential_identities(g, tau);
    }
}
/// D4.18 and D4.19 on one graph.
fn eccentricity_identities(g: &Graph) {
    use r::metric::*;
    let n = g.order();
    // D4.18: radius <= diameter <= 2 radius on connected nonempty graphs.
    // D4.19: center and periphery masks select the minimum and maximum eccentricities.
    if let (Ok(rad), Ok(dia)) = (radius(g), diameter(g)) {
        assert!(rad <= dia && dia <= 2 * rad, "{g:?}");
        let (mut cm, mut pm) = (0_u32, 0_u32);
        for v in 0..n {
            let e = eccentricity(g, v).unwrap();
            cm |= u32::from(e == rad) << v;
            pm |= u32::from(e == dia) << v;
        }
        assert_eq!(center(g), Ok(cm));
        assert_eq!(periphery(g), Ok(pm));
    }
    // D4.19: odd girth is odd when defined and absent iff bipartite.
    match odd_girth(g) {
        Ok(k) => assert!(k % 2 == 1 && !is_bipartite(g), "{g:?}"),
        Err(_) => assert!(is_bipartite(g), "{g:?}"),
    }
}
/// D4.20 on one connected nonempty graph: each unordered pair once; adding an edge does not
/// increase distances.
fn distance_identities(g: &Graph, gc: &Graph) {
    use r::metric::*;
    let n = g.order();
    {
        let (mut w, mut hw, mut dd, mut gu) = (0, 0, 0, 0);
        for u in 0..n {
            let d = bfs(g, u);
            for (v, x) in d.iter().enumerate().skip(u + 1) {
                let x = x.unwrap();
                let (du, dv) = (g.degree(u) as u64, g.degree(v) as u64);
                w += x;
                hw += x * (x + 1) / 2;
                dd += (du + dv) * x;
                gu += du * dv * x;
            }
        }
        assert_eq!(
            (
                wiener_index(g),
                hyper_wiener_index(g),
                degree_distance(g),
                gutman_index(g)
            ),
            (Ok(w), Ok(hw), Ok(dd), Ok(gu)),
            "{g:?}"
        );
        if let Some([u, v]) = gc.edges().next() {
            let h = g.with_edge(u, v);
            for s in 0..n {
                let (a, b) = (bfs(g, s), bfs(&h, s));
                assert!(a.iter().zip(&b).all(|(x, y)| y <= x));
                assert!(eccentricity(&h, s).unwrap() <= eccentricity(g, s).unwrap());
            }
            assert!(wiener_index(&h).unwrap() < w && hyper_wiener_index(&h).unwrap() < hw);
        }
    }
}
/// D4.4 (exact part), D4.5, D4.6 and the Seidel part of D4.7 (graphs of at most 12 vertices).
fn charpoly_identities(g: &Graph, gc: &Graph, tau: Option<i128>) {
    use r::metric::*;
    let (n, m) = (g.order(), g.size());
    let tri = i128::from(triangle_count(g));
    seidel_identities(g, gc);
    charpoly_coefficients(g, n, m, tri, tau);
}
/// D4.7: the Seidel polynomials of `g` and its complement.
fn seidel_identities(g: &Graph, gc: &Graph) {
    use r::charpoly::*;
    let n = g.order();
    // D4.7: S(complement G) = -S(G), so the coefficient of x^k changes by (-1)^(n-k).
    if let (Ok(s), Ok(sc)) = (
        seidel_characteristic_polynomial(g),
        seidel_characteristic_polynomial(gc),
    ) {
        for k in 0..=n {
            assert_eq!(sc.coefficient(k), sign(n - k) * s.coefficient(k), "{g:?}");
        }
    }
}
/// D4.4 (exact part), D4.5 and D4.6: charpoly coefficients.
fn charpoly_coefficients(g: &Graph, n: usize, m: usize, tri: i128, tau: Option<i128>) {
    use r::{charpoly::*, matching::*, metric::*};
    if let (Ok(a), Ok(l), Ok(q)) = (
        characteristic_polynomial(g),
        laplacian_characteristic_polynomial(g),
        signless_laplacian_characteristic_polynomial(g),
    ) {
        if n >= 2 {
            assert_eq!(a.coefficient(n - 2), -(m as i128));
        }
        if n >= 3 {
            assert_eq!(a.coefficient(n - 3), -2 * tri);
        }
        if is_forest(g) {
            assert_eq!(a, matching_polynomial(g), "{g:?}");
        }
        assert_eq!(l.coefficient(0), 0);
        if n > 0 {
            if let Some(tau) = tau {
                assert_eq!(l.coefficient(1), sign(n - 1) * n as i128 * tau, "{g:?}");
            }
            assert_eq!(q.coefficient(n - 1), -2 * m as i128);
        }
        if is_bipartite(g) {
            assert_eq!(q, l, "{g:?}");
        }
        if let Ok(dp) = distance_characteristic_polynomial(g) {
            if n > 0 {
                assert_eq!(dp.coefficient(n - 1), 0);
            }
            if is_complete(g) {
                assert_eq!(dp, a, "{g:?}");
            }
        }
    }
}
/// The identities that call the exponential-time functions (graphs of at most 12 vertices).
fn exponential_identities(g: &Graph, tau: Option<i128>) {
    use r::{independence::*, matching::*, tutte::*};
    let (n, m) = (g.order(), g.size());
    // D4.14: independence and clique coefficients and degrees.
    let (ip, cp) = (independence_polynomial(g), clique_polynomial(g));
    assert_eq!((ip.coefficient(0), cp.coefficient(0)), (1, 1));
    assert_eq!(
        (ip.coefficient(1), cp.coefficient(1)),
        (n as i128, n as i128)
    );
    if n >= 2 {
        assert_eq!(cp.coefficient(2), m as i128);
    }
    assert_eq!(
        (ip.degree(), cp.degree()),
        (independence_number(g), clique_number(g))
    );
    // D4.12: perfect matchings and the signed constant matching coefficient.
    let mp = matching_polynomial(g);
    let pm = si(perfect_matching_count(g));
    if n % 2 == 1 {
        assert_eq!(pm, 0);
    } else {
        assert_eq!(pm, sign(n / 2) * mp.coefficient(0), "{g:?}");
    }
    if !chromatic_ok(g) {
        if let Ok(t) = tutte_polynomial(g) {
            tutte_identities(g, &t, tau);
        }
        return;
    }
    chromatic_identities(g, tau);
}
/// D4.8 and D4.9 on a graph that the chromatic functions accept.
fn chromatic_identities(g: &Graph, tau: Option<i128>) {
    use r::chromatic::*;
    // D4.8: deletion-contraction and family forms of P(G, k).
    let p = chromatic_polynomial(g);
    let chi = chromatic_number(g);
    if let Some([u, v]) = g.edges().next() {
        let del = chromatic_polynomial(&g.without_edge(u, v));
        let con = chromatic_polynomial(&g.contract(u, v));
        for k in -2..6 {
            let want = del.evaluate(k).unwrap() - con.evaluate(k).unwrap();
            assert_eq!(p.evaluate(k), Ok(want));
        }
    }
    chromatic_values(g, &p, chi);
    orientation_identities(g, &p, tau);
}
/// D4.8 and D4.9: P(G, k) for k in 0..6 against the family forms and the colouring count.
fn chromatic_values(g: &Graph, p: &r::IntPoly, chi: usize) {
    use r::{chromatic::*, metric::*};
    let n = g.order();
    let c = component_count(g);
    for k in 0..6_i128 {
        let pk = p.evaluate(k).unwrap();
        if is_complete(g) {
            assert_eq!(pk, falling(k, n));
        }
        if is_cycle(g) {
            assert_eq!(pk, (k - 1).pow(ex(n)) + sign(n) * (k - 1));
        }
        if is_forest(g) && c == 1 {
            assert_eq!(pk, k * (k - 1).pow(ex(n) - 1));
        }
        // D4.9: proper colourings equal P(G, k) and vanish exactly below chi.
        if let Ok(pc) = proper_colouring_count(g, u32::try_from(k).unwrap()) {
            assert_eq!(si(pc), pk);
            assert_eq!(pk == 0, usize::try_from(k).unwrap() < chi, "{g:?}");
        }
    }
}
/// D4.9 Vizing and orientations, D4.8 and D4.10 Tutte evaluations.
fn orientation_identities(g: &Graph, p: &r::IntPoly, tau: Option<i128>) {
    use r::{chromatic::*, metric::*, tutte::*};
    let n = g.order();
    let c = component_count(g);
    // D4.9: Vizing bounds, bipartite chromatic index, orientations = (-1)^n P(G, -1).
    let delta = max_degree(g);
    if let Ok(ci) = chromatic_index(g) {
        assert!(delta <= ci && ci <= delta + 1);
        if is_bipartite(g) {
            assert_eq!(ci, delta);
        }
    }
    if let Ok(ao) = acyclic_orientation_count(g) {
        assert_eq!(si(ao), sign(n) * p.evaluate(-1).unwrap());
        if is_complete(g) {
            assert_eq!(si(ao), falling(n as i128, n));
        }
    }
    if is_cycle(g) {
        let lg = line_graph(g).unwrap();
        assert!(lg.order() == n && is_cycle(&lg), "{g:?}");
    }
    // D4.8 and D4.10: Tutte evaluations against P(G, k) and an edge subset census.
    if let Ok(t) = tutte_polynomial(g) {
        for k in 0..6_i128 {
            let rhs = sign(n - c) * k.pow(ex(c)) * t.evaluate(1 - k, 0).unwrap();
            assert_eq!(p.evaluate(k), Ok(rhs), "{g:?}");
        }
        tutte_identities(g, &t, tau);
    }
}
/// D4.10 and D4.11 from the Tutte polynomial of `g`.
fn tutte_identities(g: &Graph, t: &r::TuttePoly, tau: Option<i128>) {
    let m = g.size();
    let c = r::metric::component_count(g);
    {
        assert_eq!(t.evaluate(2, 2), Ok(1 << m));
        if c == 1 {
            assert_eq!(t.evaluate(1, 1).ok(), tau);
        }
        if m <= 16 {
            let (forests, connected) = census(g);
            assert_eq!(t.evaluate(2, 1), Ok(forests));
            if c == 1 {
                assert_eq!(t.evaluate(1, 2), Ok(connected));
            }
        }
        reliability_identities(g, c);
    }
}
/// D4.11: reliability in [0, 1] and nondecreasing at p = a/10, endpoint values, tree form; a
/// bridge leaves no nowhere-zero flow.
fn reliability_identities(g: &Graph, c: usize) {
    use r::{metric::*, tutte::*};
    let n = g.order();
    let rel = reliability_polynomial(g).unwrap();
    let (b, dg) = (10_i128, ex(rel.degree()));
    let num = |a: i128| -> i128 {
        (0..=dg)
            .map(|i| rel.coefficient(i as usize) * a.pow(i) * b.pow(dg - i))
            .sum()
    };
    let mut last = -1;
    for a in 0..=b {
        let x = num(a);
        assert!(x >= last && x >= 0 && x <= b.pow(dg), "{g:?}");
        last = x;
    }
    if n >= 2 {
        assert_eq!(rel.evaluate(1), Ok(i128::from(c == 1)), "{g:?}");
    }
    if is_forest(g) && c == 1 && n >= 1 {
        assert_eq!(common::poly(&rel), [vec![0; n - 1], vec![1]].concat());
    }
    let bridge = g
        .edges()
        .any(|[u, v]| component_count(&g.without_edge(u, v)) > c);
    if bridge {
        let f = flow_polynomial(g).unwrap();
        assert!(f.coefficients().iter().all(|x| *x == 0), "{g:?}");
    }
}
fn invariants(g: &Graph, small: bool) -> Vec<String> {
    use r::{charpoly::*, chromatic::*, independence::*, matching::*, metric::*, tutte::*};
    let tau = r::trees::spanning_tree_count(g);
    let mut v = vec![
        format!(
            "{:?}",
            (component_count(g), diameter(g), radius(g), wiener_index(g))
        ),
        format!(
            "{:?}",
            (
                girth(g),
                triangle_count(g),
                tau,
                is_bipartite(g),
                odd_girth(g)
            )
        ),
        format!(
            "{:?}",
            (hyper_wiener_index(g), degree_distance(g), gutman_index(g))
        ),
        format!("{:?}", (walk_count(g, 4), closed_walk_count(g, 5))),
    ];
    if !small {
        return v;
    }
    v.push(format!("{:?}", characteristic_polynomial(g)));
    v.push(format!("{:?}", laplacian_characteristic_polynomial(g)));
    v.push(format!(
        "{:?}",
        signless_laplacian_characteristic_polynomial(g)
    ));
    v.push(format!("{:?}", distance_characteristic_polynomial(g)));
    v.push(format!("{:?}", seidel_characteristic_polynomial(g)));
    if chromatic_ok(g) {
        v.push(format!(
            "{:?}",
            (chromatic_polynomial(g), chromatic_number(g))
        ));
        v.push(format!(
            "{:?}",
            (chromatic_index(g), acyclic_orientation_count(g))
        ));
    }
    if small {
        v.push(format!(
            "{:?}",
            (matching_polynomial(g), perfect_matching_count(g))
        ));
        v.push(format!(
            "{:?}",
            (independence_polynomial(g), clique_polynomial(g))
        ));
        v.push(format!(
            "{:?}",
            (matching_number(g), hosoya_index(g), edge_cover_number(g))
        ));
        v.push(format!(
            "{:?}",
            (domination_polynomial(g), domination_number(g))
        ));
        v.push(format!(
            "{:?}",
            (vertex_cover_number(g), independent_domination_number(g))
        ));
        v.push(format!("{:?}", tutte_polynomial(g)));
        v.push(format!(
            "{:?}",
            line_graph(g).map(|l| (l.order(), l.size()))
        ));
    }
    v
}
/// D4.1: invariants survive relabeling; masks, eccentricities, matching endpoints and spectra
/// move with the labels.
fn relabel_identities(g: &Graph, small: bool) {
    use r::{matching::*, metric::*};
    let n = g.order();
    for shift in [1, 3] {
        let p: Vec<usize> = (0..n).map(|v| (n - 1 - v + shift) % n).collect();
        let h = relabel(g, &p);
        assert_eq!(invariants(g, small), invariants(&h, small), "{g:?}");
        let mv = |mask: u32| {
            (0..n)
                .filter(|v| mask >> v & 1 == 1)
                .fold(0_u32, |a, v| a | 1 << p[v])
        };
        assert_eq!(center(g).map(mv), center(&h));
        assert_eq!(periphery(g).map(mv), periphery(&h));
        for (v, &pv) in p.iter().enumerate() {
            assert_eq!(eccentricity(g, v), eccentricity(&h, pv));
        }
        if !small {
            continue;
        }
        let mut out = vec![[usize::MAX; 2]; n + 1];
        let k = maximum_matching(g, &mut out).unwrap();
        assert!(out.iter().take(k).all(|&[a, b]| h.has_edge(p[a], p[b])));
        let mut other = vec![[usize::MAX; 2]; n + 1];
        assert_eq!(Ok(k), maximum_matching(&h, &mut other));
        let calls: [Spec<f64>; 4] = [
            r::adjacency_spectrum::<f64>,
            r::laplacian_spectrum::<f64>,
            r::signless_laplacian_spectrum::<f64>,
            r::normalized_laplacian_spectrum::<f64>,
        ];
        for call in calls {
            let x = common::spectrum(g, &[n], call).unwrap();
            let y = common::spectrum(&h, &[n], call).unwrap();
            for (s, t) in x.iter().zip(&y) {
                assert!(common::within((s - t).abs(), 1e-9), "{g:?}");
            }
        }
    }
}
/// D4.4, D4.12, D4.14 and D4.18 family closed forms at the fresh orders.
fn family_identities(n: usize) {
    use r::metric::*;
    let (p, cy) = (Graph::path(n).unwrap(), Graph::cycle(n).unwrap());
    let k = Graph::complete(n).unwrap();
    let nn = n as u64;
    assert_eq!(diameter(&p), Ok(n - 1));
    assert_eq!(wiener_index(&p), Ok((nn * nn * nn - nn) / 6));
    assert!(girth(&p).is_err() && triangle_count(&p) == 0);
    assert_eq!(diameter(&cy), Ok(n / 2));
    let wc = if n % 2 == 1 {
        nn * (nn * nn - 1) / 8
    } else {
        nn * nn * nn / 8
    };
    assert_eq!(wiener_index(&cy), Ok(wc));
    assert_eq!(
        (girth(&cy), triangle_count(&cy)),
        (Ok(n), u64::from(n == 3))
    );
    assert_eq!(diameter(&k), Ok(1));
    assert_eq!(wiener_index(&k), Ok(nn * (nn - 1) / 2));
    let t3 = nn * (nn - 1) * (nn - 2) / 6;
    assert_eq!((girth(&k), triangle_count(&k)), (Ok(3), t3));
    assert_eq!(
        gutman_index(&k),
        Ok(nn * (nn - 1) / 2 * (nn - 1) * (nn - 1))
    );
    assert_eq!(r::trees::spanning_tree_count(&cy), Ok(n as u128));
    if n <= 12 {
        small_family_identities(n, &p, &cy, &k);
    }
}
/// The family identities that call the exponential-time functions (n at most 12).
fn small_family_identities(n: usize, p: &Graph, cy: &Graph, k: &Graph) {
    use r::{independence::*, matching::*};
    let (x, y) = (n / 2, n - n / 2);
    let b = Graph::complete_bipartite(x, y).unwrap();
    let (xu, yu) = (x as u128, y as u128);
    let want = xu.pow(ex(y) - 1) * yu.pow(ex(x) - 1);
    assert_eq!(r::trees::spanning_tree_count(&b), Ok(want));
    let fib = (0..n).fold((1_i128, 2_i128), |(a, b), _| (b, a + b)).0;
    assert_eq!(independence_polynomial(p).evaluate(1), Ok(fib));
    assert_eq!(common::poly(&independence_polynomial(k)), [1, n as i128]);
    let e = Graph::empty(n).unwrap();
    assert_eq!(independence_polynomial(&e).evaluate(1), Ok(1 << n));
    let dfact = (1..n as u128).step_by(2).product::<u128>();
    let pm = if n % 2 == 0 { dfact } else { 0 };
    assert_eq!(perfect_matching_count(k), pm);
    for g in [p, cy, k, &b, &e] {
        graph_identities(g, n <= 9);
        spectral_identities::<f64>(g);
        spectral_identities::<f32>(g);
    }
}
/// D4.16 and D4.17: count bounds over the common valid domain.
fn count_identities() {
    use r::families::*;
    type C = fn(usize) -> Result<u128, Error>;
    let pairs: [(C, C); 5] = [
        (labeled_graph_count, unlabeled_graph_count),
        (
            connected_labeled_graph_count,
            unlabeled_connected_graph_count,
        ),
        (labeled_tree_count, unlabeled_tree_count),
        (labeled_forest_count, unlabeled_forest_count),
        (labeled_rooted_tree_count, unlabeled_rooted_tree_count),
    ];
    let mut seen = 0;
    for n in 0..64_usize {
        let fact = (1..=n as u128).try_fold(1_u128, u128::checked_mul);
        for (l, u) in pairs {
            if let (Ok(a), Ok(b)) = (l(n), u(n)) {
                // n! * b above u128 is above a, which fits u128.
                let top = fact.and_then(|f| f.checked_mul(b));
                assert!(b <= a && top.is_none_or(|t| a <= t), "{n}");
                seen += 1;
            }
        }
        if n >= 1 {
            if let (Ok(a), Ok(b)) = (labeled_rooted_tree_count(n), labeled_tree_count(n)) {
                assert_eq!(a, n as u128 * b);
            }
            if let (Ok(a), Ok(b)) = (unlabeled_rooted_tree_count(n), unlabeled_tree_count(n)) {
                assert!(a >= b);
            }
            if let (Ok(a), Ok(b)) = (unlabeled_forest_count(n), unlabeled_tree_count(n)) {
                assert!(a >= b);
            }
            if let (Ok(a), Ok(b)) = (labeled_even_graph_count(n), labeled_graph_count(n - 1)) {
                assert_eq!(a, b);
            }
        }
        if let (Ok(a), Ok(b)) = (unlabeled_connected_graph_count(n), unlabeled_graph_count(n)) {
            assert!(a <= b);
        }
        if let Ok(a) = labeled_bicoloured_graph_count(n) {
            assert!(1_u128.checked_shl(ex(n)).is_none_or(|x| a >= x));
        }
    }
    assert!(seen > 20);
}
// Given the fresh graphs, when fresh_property_identities runs, then every conjunct of D4.1 to
// D4.20 holds for each graph (D4.13 and D4.15 are proved in matching_more.rs and domination.rs),
// and the test finishes in under 5 seconds of its own CPU time.
// The library starts no threads, so the CPU time of this thread is the work of the test. Wall
// time also counts the time that other processes take on a loaded gate machine (12 s seen).
// On Linux, /proc/thread-self/schedstat gives that CPU time in nanoseconds; on other systems,
// or when the file is absent, the test measures wall time.
struct Clock(Option<u64>, std::time::Instant);
fn thread_cpu_ns() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    text.split_whitespace().next()?.parse().ok()
}
impl Clock {
    fn start() -> Self {
        Clock(thread_cpu_ns(), std::time::Instant::now())
    }
    fn elapsed(&self) -> core::time::Duration {
        match (self.0, thread_cpu_ns()) {
            (Some(a), Some(b)) => core::time::Duration::from_nanos(b.saturating_sub(a)),
            _ => self.1.elapsed(),
        }
    }
}
#[test]
fn fresh_property_identities() {
    let start = Clock::start();
    let graphs = fresh_graphs();
    assert!(graphs.len() >= 8);
    let mut orders = Vec::new();
    for g in &graphs {
        let small = g.order() <= 12;
        graph_identities(g, small);
        graph_identities(&g.complement(), small);
        relabel_identities(g, small);
        if small {
            spectral_identities::<f64>(g);
            spectral_identities::<f32>(g);
        }
        if !orders.contains(&g.order()) {
            orders.push(g.order());
        }
    }
    for n in orders {
        family_identities(n);
    }
    count_identities();
    let spent = start.elapsed();
    // A test built for a foreign target runs under a user-mode emulator on the build machine,
    // and the emulator, not the library, sets its CPU time; the bound holds for native runs.
    if !runs_emulated() {
        assert!(spent.as_secs_f64() < 5.0, "{spent:?}");
    }
}

/// The host triple of the compiler (`rustc -vV`), or `None` when no compiler runs.
fn rustc_host() -> Option<String> {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let o = std::process::Command::new(rustc).arg("-vV").output().ok()?;
    let text = String::from_utf8_lossy(&o.stdout).into_owned();
    text.lines()
        .find_map(|l| l.strip_prefix("host: "))
        .map(|h| h.trim().to_owned())
}

/// The target triples that the compiler knows (`rustc --print target-list`); empty when no
/// compiler runs.
fn rustc_targets() -> Vec<String> {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    std::process::Command::new(rustc)
        .args(["--print", "target-list"])
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(|l| l.trim().to_owned())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// The target triple of a build named by the path of its test executable: cargo puts the
/// output of `--target T` under a folder named `T`. `None` for a build without `--target`.
fn build_triple(exe: &std::path::Path, targets: &[String]) -> Option<String> {
    exe.ancestors()
        .filter_map(|a| a.file_name().and_then(|n| n.to_str()))
        .find(|n| targets.iter().any(|t| t == n))
        .map(str::to_owned)
}

/// The `--target` triple that this test executable was built with, if any.
fn own_triple() -> Option<String> {
    build_triple(&std::env::current_exe().ok()?, &rustc_targets())
}

/// True when this executable was built for a target whose architecture differs from the
/// compiler host, so that it runs under an emulator on the build machine.
fn runs_emulated() -> bool {
    let arch = |t: &str| t.split('-').next().unwrap_or("").to_owned();
    match (own_triple(), rustc_host()) {
        (Some(own), Some(host)) => arch(&own) != arch(&host),
        _ => false,
    }
}

// Given the path of a test executable of a cross build, when build_triple reads it, then it
// names the target folder; a host build and an unknown folder name give None. These are the
// inputs of the cross runs where float_is_sealed built its control program for the host.
#[test]
fn build_triple_reads_the_target_folder() {
    let targets: Vec<String> = [
        "aarch64-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "s390x-unknown-linux-gnu",
        "x86_64-unknown-linux-gnu",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    for t in &targets[..3] {
        let exe = std::path::PathBuf::from(format!("/w/target/{t}/debug/deps/sverif-0123"));
        assert_eq!(build_triple(&exe, &targets).as_deref(), Some(t.as_str()));
    }
    let host = std::path::Path::new("/w/target/debug/deps/sverif-0123");
    assert_eq!(build_triple(host, &targets), None);
    let odd = std::path::Path::new("/w/my-target-dir/debug/deps/sverif-0123");
    assert_eq!(build_triple(odd, &targets), None);
    assert_eq!(build_triple(host, &[]), None);
}

// D6.2 and D6.6 census. A member is a public name of one binding; `examples` are the files that
// the gate runs for that binding, and `doc` is the binding document whose "Ownership and
// concurrency per member" table must cover the member.
struct Binding {
    name: &'static str,
    members: Vec<String>,
    examples: Vec<String>,
    doc: Option<&'static str>,
}

fn read(path: &str) -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn files(dir: &str, keep: impl Fn(&str) -> bool) -> Vec<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut out: Vec<String> = std::fs::read_dir(root.join(dir))
        .unwrap_or_else(|e| panic!("{dir}: {e}"))
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|f| keep(f))
        .map(|f| format!("{dir}/{f}"))
        .collect();
    out.sort();
    out
}

fn ident(text: &str) -> String {
    text.chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect()
}

// The names that follow any of the `starts` at the start of a trimmed line.
fn declared(text: &str, starts: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim_start();
        for s in starts {
            if let Some(rest) = t.strip_prefix(s) {
                let name = ident(rest.trim_start());
                if !name.is_empty() && !out.contains(&name) {
                    out.push(name);
                }
            }
        }
    }
    out
}

fn has_word(text: &str, word: &str) -> bool {
    let part = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
    text.match_indices(word).any(|(i, _)| {
        !part(text[..i].chars().next_back()) && !part(text[i + word.len()..].chars().next())
    })
}

fn rust_binding() -> Binding {
    let mut members: Vec<String> = Vec::new();
    let starts = [
        "pub fn ",
        "pub const fn ",
        "pub struct ",
        "pub enum ",
        "pub trait ",
        "pub const ",
    ];
    for f in files("src", |f| has_ext(f, "rs")) {
        let text = read(&f);
        let text = text.split("#[cfg(test)]").next().unwrap_or_default();
        for name in declared(text, &starts) {
            // `float::sealed::Sealed` is in a private module: no caller can name it.
            if name != "Sealed" && !members.contains(&name) {
                members.push(name);
            }
        }
    }
    let mut examples = files("tests", |f| has_ext(f, "rs"));
    examples.extend(files("examples", |f| has_ext(f, "rs")));
    Binding {
        name: "Rust crate",
        members,
        examples,
        doc: None,
    }
}

fn c_binding() -> Binding {
    let header = read("capi/include/ricemath_graphinv.h");
    let mut members: Vec<String> = Vec::new();
    for line in header.lines() {
        for (i, _) in line.match_indices("rm_graphinv_") {
            let name = ident(&line[i..]);
            let after = line[i + name.len()..].trim_start();
            let decl = after.starts_with('(') || after.starts_with(';') || after.starts_with('{');
            if decl && !members.contains(&name) {
                members.push(name);
            }
        }
        if let Some(rest) = line.strip_prefix("#define RM_GRAPHINV_") {
            members.push(format!("RM_GRAPHINV_{}", ident(rest)));
        }
    }
    let mut examples = vec!["capi/examples/example.c".to_owned()];
    examples.extend(files("capi/tests", |f| has_ext(f, "rs") || has_ext(f, "c")));
    Binding {
        name: "C header",
        members,
        examples,
        doc: Some("docs/c-api.md"),
    }
}

fn wasm_binding() -> Binding {
    let doc = read("docs/wasm.md");
    let mut members: Vec<String> = Vec::new();
    let table = doc.split("| Export |").nth(1).expect("wasm ABI table");
    for row in table.lines().skip(2).take_while(|l| l.starts_with('|')) {
        let first = row.split('|').nth(1).unwrap_or_default();
        let names = first.split('`').skip(1).step_by(2);
        members.extend(names.map(|n| format!("rm_graphinv_wasm_{n}")));
    }
    let dts = read("wasm/js/graph-invariants.d.ts");
    let starts = [
        "export declare const ",
        "export declare class ",
        "export declare function ",
    ];
    members.extend(declared(&dts, &starts));
    for block in [
        "export interface Graphs {",
        "export interface Spectra {",
        "export interface GraphInvariants {",
    ] {
        let body = dts.split(block).nth(1).expect(block);
        let body = body.split('}').next().unwrap_or_default();
        for name in body.lines().map(|l| ident(l.trim())) {
            if !name.is_empty() && !members.contains(&name) {
                members.push(name);
            }
        }
    }
    let mut examples = vec!["wasm/js/example.mjs".to_owned()];
    examples.extend(files("wasm/tests", |f| has_ext(f, "mjs")));
    Binding {
        name: "wasm module",
        members,
        examples,
        doc: Some("docs/wasm.md"),
    }
}

// Exported Go names: functions, methods, types, and top-level or grouped const and var names.
fn go_exported(dir: &str) -> Vec<String> {
    let mut members: Vec<String> = Vec::new();
    for f in files(dir, |f| has_ext(f, "go") && !f.ends_with("_test.go")) {
        let text = read(&f);
        let mut group = false;
        for line in text.lines() {
            if line == ")" {
                group = false;
            }
            let decl = if line.starts_with("func (") {
                line.split_once(") ").map(|p| p.1)
            } else {
                ["func ", "type ", "const ", "var "]
                    .iter()
                    .find_map(|s| line.strip_prefix(s))
            };
            let grouped = group && line.starts_with('\t') && !line.starts_with("\t\t");
            let decl = decl.or(grouped.then(|| line.trim_start()));
            if let Some(t) = decl {
                let name = ident(t);
                let exported = name.starts_with(|c: char| c.is_ascii_uppercase());
                if exported && !members.contains(&name) {
                    members.push(name);
                }
            }
            if line == "const (" || line == "var (" {
                group = true;
            }
        }
    }
    members
}

fn go_bindings() -> [Binding; 2] {
    let go = Binding {
        name: "Go package",
        members: go_exported("go"),
        examples: files("go", |f| f.ends_with("_test.go")),
        doc: Some("docs/go.md"),
    };
    let cgo = Binding {
        name: "Go cgo package",
        members: go_exported("go/cgo"),
        examples: files("go/cgo", |f| f.ends_with("_test.go")),
        doc: Some("docs/go.md"),
    };
    [go, cgo]
}

fn python_binding() -> Binding {
    let init = read("python/pyrmathgraphinvariants/__init__.py");
    let list = init.split("__all__ = [").nth(1).expect("__all__");
    let list = list.split(']').next().unwrap_or_default();
    let members = list.split('"').skip(1).step_by(2).map(str::to_owned);
    let mut examples = vec!["python/examples/example.py".to_owned()];
    examples.extend(files("python/tests", |f| has_ext(f, "py")));
    Binding {
        name: "ctypes package",
        members: members.collect(),
        examples,
        doc: Some("docs/python.md"),
    }
}

// Rows of the "Ownership and concurrency per member" table of a binding document:
// (member names or `prefix*` patterns, ownership, concurrency).
type OwnershipRow = (Vec<String>, String, String);
fn ownership_rows(doc: &str) -> Vec<OwnershipRow> {
    let text = read(doc);
    let Some(section) = text.split("## Ownership and concurrency per member").nth(1) else {
        return Vec::new();
    };
    let section = section.split("\n## ").next().unwrap_or_default();
    let mut rows = Vec::new();
    for row in section.lines().filter(|l| l.starts_with('|')).skip(2) {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(cells.len() == 5, "{doc}: {row}");
        let names = cells[1].split('`').skip(1).step_by(2).map(str::to_owned);
        rows.push((names.collect(), cells[2].to_owned(), cells[3].to_owned()));
    }
    rows
}

fn covers(pattern: &str, member: &str) -> bool {
    pattern
        .strip_suffix('*')
        .map_or(pattern == member, |p| member.starts_with(p))
}

// The value of `name` in a `#define`, `const` or `pub const` line of `text`.
fn constant(text: &str, name: &str) -> String {
    let line = text
        .lines()
        .find(|l| {
            let t = l.split(name).next().unwrap_or_default().trim();
            ["#define", "const", "pub const"].contains(&t) && has_word(l, name)
        })
        .unwrap_or_else(|| panic!("{name}: no constant"));
    let value = line.split(name).nth(1).unwrap_or_default();
    let value = value.split("/*").next().unwrap_or_default();
    let value = value.trim().trim_start_matches('=').trim();
    value.trim_end_matches('u').trim_matches('"').to_owned()
}

// census-constants-begin: the example of each binding constant. Given the C header, the Go
// package and the crate, when the constants are compared, then they agree with the crate and
// with the kind table of docs/c-api.md.
#[test]
fn binding_constants_agree() {
    let h = read("capi/include/ricemath_graphinv.h");
    let num = |name: &str| constant(&h, name).parse::<usize>().expect(name);
    assert_eq!(num("RM_GRAPHINV_MAX_VERTICES"), r::MAX_VERTICES);
    assert_eq!(num("RM_GRAPHINV_POLY_LEN"), r::MAX_VERTICES + 1);
    assert_eq!(num("RM_GRAPHINV_MAX_TUTTE_EDGES"), r::MAX_TUTTE_EDGES);
    assert_eq!(num("RM_GRAPHINV_TUTTE_LEN"), r::MAX_TUTTE_EDGES + 1);
    let kinds = [
        "RM_GRAPHINV_OK",
        "RM_GRAPHINV_INVALID_INPUT",
        "RM_GRAPHINV_NO_VALUE",
        "RM_GRAPHINV_NULL_POINTER",
        "RM_GRAPHINV_PANIC",
        "RM_GRAPHINV_UNKNOWN_ERROR",
    ];
    let doc = read("docs/c-api.md");
    for (k, name) in kinds.iter().enumerate() {
        assert_eq!(num(name), k, "{name}");
        assert!(doc.contains(&format!("| {k} | `{name}` |")), "{name}");
    }
    let bits = [
        "RM_GRAPHINV_DETAIL_EXPECTED",
        "RM_GRAPHINV_DETAIL_FOUND",
        "RM_GRAPHINV_DETAIL_INDEX",
        "RM_GRAPHINV_DETAIL_EXPECTED_VALUE",
        "RM_GRAPHINV_DETAIL_FOUND_VALUE",
    ];
    let mut all = 0;
    for name in bits {
        let bit = num(name);
        assert!(bit.is_power_of_two() && all & bit == 0, "{name}");
        all |= bit;
    }
    assert_eq!(all, (1 << bits.len()) - 1);
    let go = files("go", |f| has_ext(f, "go") && !f.ends_with("_test.go"));
    let go: String = go.iter().map(|f| read(f)).collect::<Vec<_>>().join("\n");
    assert_eq!(constant(&go, "MaxVertices"), r::MAX_VERTICES.to_string());
    assert_eq!(
        constant(&go, "MaxTutteEdges"),
        r::MAX_TUTTE_EDGES.to_string()
    );
    assert_eq!(constant(&go, "Version"), r::VERSION);
    assert_eq!(r::VERSION, env!("CARGO_PKG_VERSION"));
}
// census-constants-end

// Given each binding inventory, when example_census runs, then every public member has an
// example that runs in the gate. Given docs/c-api.md, docs/wasm.md, docs/go.md and
// docs/python.md, when the census runs, then each public member states ownership and concurrency.
#[test]
fn example_census() {
    let gate = read("tools/gate.sh");
    let [go, cgo] = go_bindings();
    let bindings = [
        rust_binding(),
        c_binding(),
        wasm_binding(),
        go,
        cgo,
        python_binding(),
    ];
    let mut gaps = Vec::new();
    for b in &bindings {
        assert!(b.members.len() >= 9, "{}: {:?}", b.name, b.members);
        let mut corpus = String::new();
        for f in &b.examples {
            let dir = f.rsplit_once('/').map_or("", |p| p.0);
            let rust =
                has_ext(f, "rs") && gate.contains("cargo test --offline --locked $J --workspace");
            let go =
                f.ends_with("_test.go") && gate.contains("(cd go && CGO_ENABLED=1 go test -race");
            let base = f.rsplit_once('/').map_or(f.as_str(), |p| p.1);
            let by_test = b.examples.iter().any(|e| e != f && read(e).contains(base));
            assert!(
                rust || go
                    || by_test
                    || gate.contains(f.as_str())
                    || gate.contains(&format!(" {dir}\n")),
                "{f}: the gate does not run it"
            );
            corpus.push_str(&read(f));
            corpus.push('\n');
        }
        // The constant example above runs in the gate for the crate, the C header and Go.
        let me = read("tests/sverif.rs");
        let consts = me
            .split("// census-constants-begin")
            .nth(1)
            .unwrap_or_default();
        corpus.push_str(
            consts
                .split("// census-constants-end")
                .next()
                .unwrap_or_default(),
        );
        // The gate step "binding census" runs the wasm members that no other example calls.
        let step = gate.split("# census-wasm-begin").nth(1).unwrap_or_default();
        corpus.push_str(step.split("# census-wasm-end").next().unwrap_or_default());
        // The wrapper calls the raw wasm exports at load and on each error, under every example.
        let wrapper = read("wasm/js/graph-invariants.js");
        for m in &b.members {
            let raw = m.starts_with("rm_graphinv_wasm_") && has_word(&wrapper, m);
            if !raw && !has_word(&corpus, m) {
                gaps.push(format!("{}: {m}: no example", b.name));
            }
        }
        let Some(doc) = b.doc else { continue };
        let rows = ownership_rows(doc);
        for m in &b.members {
            let row = rows.iter().find(|r| r.0.iter().any(|p| covers(p, m)));
            if !row.is_some_and(|r| !r.1.is_empty() && !r.2.is_empty()) {
                gaps.push(format!(
                    "{}: {m}: no ownership and concurrency in {doc}",
                    b.name
                ));
            }
        }
    }
    assert!(gaps.is_empty(), "{} gaps:\n{}", gaps.len(), gaps.join("\n"));
}

fn has_ext(file: &str, ext: &str) -> bool {
    std::path::Path::new(file)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

/// The reference spectra (A, L, Q, normalized L) of a `d`-regular graph from its adjacency
/// spectrum: L = d - lambda, Q = d + lambda, normalized L = 1 - lambda / d (zero when d = 0).
fn regular_refs(d: usize, adj: &[f64]) -> [Vec<f64>; 4] {
    let df = fl(d);
    [
        adj.to_vec(),
        adj.iter().map(|l| df - l).collect(),
        adj.iter().map(|l| df + l).collect(),
        adj.iter()
            .map(|l| if d == 0 { 0.0 } else { 1.0 - l / df })
            .collect(),
    ]
}
fn rep(v: f64, m: usize) -> Vec<f64> {
    vec![v; m]
}
/// All four spectra of `g` in `T` against closed-form references: `n` finite ascending values,
/// one per reference value (multiplicities kept), each within the C8 bound
/// `k eps(T) max(1, max |o|)` with `k = 64`, the largest `k` that C8 allows.
type SpectrumFn<T> = fn(&Graph, &mut [T]) -> Result<usize, Error>;
fn check_c8<T: Float>(name: &str, g: &Graph, refs: &[Vec<f64>; 4]) {
    let calls: [SpectrumFn<T>; 4] = [
        r::adjacency_spectrum,
        r::laplacian_spectrum,
        r::signless_laplacian_spectrum,
        r::normalized_laplacian_spectrum,
    ];
    for (i, (call, o)) in calls.into_iter().zip(refs).enumerate() {
        let mut o = o.clone();
        o.sort_by(f64::total_cmp);
        assert_eq!(o.len(), g.order(), "{name}: reference {i}");
        let y = common::spectrum(g, &[g.order()], call).unwrap();
        assert_eq!(y.len(), o.len(), "{name} {i}: multiplicities");
        let scale = o.iter().fold(1.0_f64, |a, b| a.max(b.abs()));
        let bound = 64.0 * common::eps::<T>() * scale;
        for (a, b) in y.iter().zip(&o) {
            let a = a.to_f64();
            assert!(a.is_finite(), "{name} {i}: {a}");
            assert!(
                common::within((a - b).abs(), bound),
                "{name} {i} ({} bits): {a} vs {b}",
                T::MANTISSA_DIGITS
            );
        }
        assert!(
            y.windows(2).all(|w| w[0].to_f64() <= w[1].to_f64()),
            "{name} {i}"
        );
    }
}
fn c8_cases<T: Float>() {
    let k3 = [[0, 1], [1, 2], [0, 2]];
    let two_k3 = Graph::from_edges(6, &[[0, 1], [1, 2], [0, 2], [3, 4], [4, 5], [3, 5]]).unwrap();
    // Q5: eigenvalue 5 - 2i with multiplicity C(5, i).
    let q5: Vec<f64> = [1, 5, 10, 10, 5, 1]
        .iter()
        .enumerate()
        .flat_map(|(i, &m)| rep(5.0 - 2.0 * fl(i), m))
        .collect();
    let s12 = 12.0_f64.sqrt();
    let k34 = [
        [vec![-s12, s12], rep(0.0, 5)].concat(),
        vec![0.0, 3.0, 3.0, 3.0, 4.0, 4.0, 7.0],
        vec![0.0, 3.0, 3.0, 3.0, 4.0, 4.0, 7.0],
        [vec![0.0, 2.0], rep(1.0, 5)].concat(),
    ];
    let cases: Vec<(&str, Graph, [Vec<f64>; 4])> = vec![
        ("empty", Graph::empty(0).unwrap(), regular_refs(0, &[])),
        (
            "isolated5",
            Graph::empty(5).unwrap(),
            regular_refs(0, &rep(0.0, 5)),
        ),
        (
            "K3+2K1",
            Graph::from_edges(5, &k3).unwrap(),
            [
                vec![-1.0, -1.0, 0.0, 0.0, 2.0],
                vec![0.0, 0.0, 0.0, 3.0, 3.0],
                vec![0.0, 0.0, 1.0, 1.0, 4.0],
                vec![0.0, 0.0, 0.0, 1.5, 1.5],
            ],
        ),
        (
            "2K3",
            two_k3,
            regular_refs(2, &[rep(-1.0, 4), rep(2.0, 2)].concat()),
        ),
        ("K3,4", Graph::complete_bipartite(3, 4).unwrap(), k34),
        (
            "Petersen",
            Graph::petersen(),
            regular_refs(3, &[rep(-2.0, 4), rep(1.0, 5), vec![3.0]].concat()),
        ),
        ("Q5", Graph::hypercube(5).unwrap(), regular_refs(5, &q5)),
        (
            "K32",
            Graph::complete(32).unwrap(),
            regular_refs(31, &[rep(-1.0, 31), vec![31.0]].concat()),
        ),
        (
            "K16,16",
            Graph::complete_bipartite(16, 16).unwrap(),
            regular_refs(16, &[vec![-16.0, 16.0], rep(0.0, 30)].concat()),
        ),
    ];
    for (name, g, refs) in &cases {
        check_c8::<T>(name, g, refs);
    }
}

// Given the spectrum cases of D3.4 (empty, isolated, disconnected, bipartite, repeated-eigenvalue
// and 32-vertex graphs), when spectra_c8_cases runs, then every eigenvalue is finite,
// multiplicities are kept and the C8 bound holds in f64 and f32 (closed-form route P references).
#[test]
fn spectra_c8_cases() {
    c8_cases::<f64>();
    c8_cases::<f32>();
}

/// `(x - root) p` with ascending coefficients, `None` if a coefficient leaves `i128`.
fn times_linear(p: &[i128], root: i128) -> Option<Vec<i128>> {
    let mut out = vec![0_i128; p.len() + 1];
    for (i, c) in p.iter().enumerate() {
        out[i + 1] = out[i + 1].checked_add(*c)?;
        out[i] = out[i].checked_sub(c.checked_mul(root)?)?;
    }
    Some(out)
}

// Given the charpoly cases of D3.8, when charpoly_limits runs, then empty graphs give [1],
// disconnected distance charpoly gives NoValue, and a recurrence intermediate overflow gives
// NoValue even though every final coefficient fits i128.
#[test]
fn charpoly_limits() {
    use r::charpoly::*;
    let e = Graph::empty(0).unwrap();
    for p in [
        characteristic_polynomial(&e),
        laplacian_characteristic_polynomial(&e),
        signless_laplacian_characteristic_polynomial(&e),
        distance_characteristic_polynomial(&e),
        seidel_characteristic_polynomial(&e),
    ] {
        assert_eq!(common::poly(&p.unwrap()), vec![1]);
    }
    let one = Graph::empty(1).unwrap();
    assert_eq!(
        common::poly(&distance_characteristic_polynomial(&one).unwrap()),
        vec![0, 1]
    );
    let two_k3 = Graph::from_edges(6, &[[0, 1], [1, 2], [0, 2], [3, 4], [4, 5], [3, 5]]).unwrap();
    let sparse32 = Graph::from_edges(32, &[[0, 1]]).unwrap();
    for g in [Graph::empty(2).unwrap(), two_k3, sparse32] {
        none(&distance_characteristic_polynomial(&g));
    }
    // A large sparse graph succeeds: the path on 32 vertices, monic of degree 32.
    let p = common::poly(&characteristic_polynomial(&Graph::path(32).unwrap()).unwrap());
    assert_eq!((p.len(), p.last()), (33, Some(&1)));
    // K16,16: the Laplacian charpoly is x (x - 32) (x - 16)^30. Every final coefficient fits
    // i128 (checked here), but the recurrence overflows an intermediate value: NoValue.
    let mut want = vec![0_i128, 1];
    for root in core::iter::once(32).chain(core::iter::repeat_n(16, 30)) {
        want = times_linear(&want, root).expect("the final coefficients fit i128");
    }
    assert_eq!(want.len(), 33);
    assert!(want.iter().any(|c| c.unsigned_abs() > 1 << 120));
    let k = Graph::complete_bipartite(16, 16).unwrap();
    none(&laplacian_characteristic_polynomial(&k));
    // K32: the final coefficients do not fit either (32^31 > i128::MAX).
    none(&laplacian_characteristic_polynomial(
        &Graph::complete(32).unwrap(),
    ));
}

fn is_error<E>(_: &E)
where
    E: core::error::Error + core::fmt::Display + Copy + PartialEq + Send + Sync + 'static,
{
}

// Given InvalidInput and NoValue from public calls, when error_contract runs, then Display gives
// the documented text and the value is a core::error::Error (D3.20).
#[test]
fn error_contract() {
    let p3 = Graph::path(3).unwrap();
    let invalid = [
        (Graph::empty(33).map(|_| ()), "n"),
        (
            r::adjacency_spectrum::<f64>(&p3, &mut [0.0; 2]).map(|_| ()),
            "out",
        ),
    ];
    for (res, want) in invalid {
        let e = res.unwrap_err();
        is_error(&e);
        // Error is non-exhaustive: an outside crate needs the wildcard arm.
        match e {
            Error::InvalidInput { name, reason } => {
                assert_eq!(name, want);
                assert_ne!(reason, "");
                assert_eq!(e.to_string(), format!("invalid input {name}: {reason}"));
            }
            _ => panic!("want InvalidInput, got {e:?}"),
        }
        let d: &dyn core::error::Error = &e;
        assert!(d.source().is_none());
        assert_eq!(d.to_string(), e.to_string());
    }
    assert_eq!(
        r::adjacency_spectrum::<f64>(&p3, &mut [0.0; 2])
            .unwrap_err()
            .to_string(),
        "invalid input out: must hold at least one value per vertex"
    );
    let two = Graph::empty(2).unwrap();
    let k32 = Graph::complete(32).unwrap();
    let no_value = [
        r::diameter(&two).map(|_| ()),
        r::charpoly::distance_characteristic_polynomial(&two).map(|_| ()),
        r::laplacian_characteristic_polynomial(&k32).map(|_| ()),
    ];
    for res in no_value {
        let e = res.unwrap_err();
        is_error(&e);
        match e {
            Error::NoValue { reason } => {
                assert_ne!(reason, "");
                assert_eq!(e.to_string(), format!("no value: {reason}"));
            }
            _ => panic!("want NoValue, got {e:?}"),
        }
        let d: &dyn core::error::Error = &e;
        assert!(d.source().is_none());
    }
    assert_eq!(
        r::laplacian_characteristic_polynomial(&k32)
            .unwrap_err()
            .to_string(),
        "no value: the result or an intermediate value does not fit the integer type"
    );
}

/// An outside type with every supertrait of `Float` except the private seal, and a complete
/// `impl Float`. `{IMPL}` is replaced by that impl (negative case) or by a use of `f64`
/// (control case).
const OUTSIDE_FLOAT: &str = r"
use core::ops::{Add, Div, Mul, Neg, Sub};
use ricemath_graph_invariants::Float;
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Outside(pub f64);
impl core::fmt::Display for Outside {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { self.0.fmt(f) }
}
impl Add for Outside { type Output = Self; fn add(self, o: Self) -> Self { Self(self.0 + o.0) } }
impl Sub for Outside { type Output = Self; fn sub(self, o: Self) -> Self { Self(self.0 - o.0) } }
impl Mul for Outside { type Output = Self; fn mul(self, o: Self) -> Self { Self(self.0 * o.0) } }
impl Div for Outside { type Output = Self; fn div(self, o: Self) -> Self { Self(self.0 / o.0) } }
impl Neg for Outside { type Output = Self; fn neg(self) -> Self { Self(-self.0) } }
{IMPL}
";
const OUTSIDE_IMPL: &str = r"
impl Float for Outside {
    const ZERO: Self = Self(0.0);
    const ONE: Self = Self(1.0);
    const HALF: Self = Self(0.5);
    const EPSILON: Self = Self(f64::EPSILON);
    const MANTISSA_DIGITS: u32 = 53;
    fn from_f64(v: f64) -> Self { Self(v) }
    fn from_u32(v: u32) -> Self { Self(f64::from(v)) }
    fn from_usize(v: usize) -> Self { Self(v as f64) }
    fn to_f64(self) -> f64 { self.0 }
    fn abs(self) -> Self { Self(self.0.abs()) }
    fn sqrt(self) -> Self { Self(self.0.sqrt()) }
    fn is_finite(self) -> bool { self.0.is_finite() }
}
";
const OUTSIDE_CONTROL: &str = r"
pub fn half() -> Outside { Outside(<f64 as Float>::HALF.to_f64() + <f32 as Float>::ZERO.to_f64()) }
";

/// Compiles `src` as an outside library crate against the rlib `lib`; returns the exit status
/// and the compiler messages.
fn compile_outside(
    src: &str,
    lib: &std::path::Path,
    dirs: &[std::path::PathBuf],
    out: &std::path::Path,
) -> (bool, String) {
    let file = out.join("outside.rs");
    std::fs::write(&file, src).unwrap();
    let mut cmd =
        std::process::Command::new(std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into()));
    for d in dirs {
        cmd.arg("-L").arg(format!("dependency={}", d.display()));
    }
    // A cross build holds rlibs of its target; the outside crate must name the same target.
    if let Some(t) = own_triple() {
        cmd.arg("--target").arg(t);
    }
    let o = cmd
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "--edition",
            "2021",
            "--crate-type",
            "lib",
            "--crate-name",
            "outside",
        ])
        .args(["--emit", "metadata", "--out-dir"])
        .arg(out)
        .arg("--extern")
        .arg(format!("ricemath_graph_invariants={}", lib.display()))
        .arg(&file)
        .output()
        .unwrap();
    (
        o.status.success(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// The folders that hold the rlibs of this build: the folder of the test executable (the
/// classic `deps` layout) and each `build/<package>/<hash>/out` folder of the newer layout.
fn rlib_dirs() -> Vec<std::path::PathBuf> {
    let exe = std::env::current_exe().unwrap();
    let mut dirs = vec![exe.parent().unwrap().to_path_buf()];
    if let Some(build) = exe
        .ancestors()
        .find(|a| a.file_name().is_some_and(|n| n == "build"))
    {
        for package in std::fs::read_dir(build).into_iter().flatten().flatten() {
            for hash in std::fs::read_dir(package.path())
                .into_iter()
                .flatten()
                .flatten()
            {
                let out = hash.path().join("out");
                if out.is_dir() {
                    dirs.push(out);
                }
            }
        }
    }
    dirs
}

// Given an outside type, when float_is_sealed runs, then the implementation of Float does not
// compile (D1.2, design point C1): the only missing bound is the private seal. The control
// program, the same crate without the impl, compiles against the same rlib, so the failure
// comes from the seal and not from the set-up.
#[test]
fn float_is_sealed() {
    let dirs = rlib_dirs();
    let mut libs: Vec<_> = dirs
        .iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.extension().is_some_and(|x| x == "rlib")
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("libricemath_graph_invariants-"))
        })
        .collect();
    libs.sort_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok());
    libs.reverse();
    assert!(!libs.is_empty(), "no crate rlib in {dirs:?}");
    let out = std::env::temp_dir().join(format!("graphinv-float-sealed-{}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();
    let control = OUTSIDE_FLOAT.replace("{IMPL}", OUTSIDE_CONTROL);
    let mut setup = Vec::new();
    let lib = libs
        .iter()
        .find(|lib| {
            let (ok, msg) = compile_outside(&control, lib, &dirs, &out);
            setup.push(msg);
            ok
        })
        .unwrap_or_else(|| panic!("the control program does not compile: {setup:?}"));
    let (ok, msg) = compile_outside(
        &OUTSIDE_FLOAT.replace("{IMPL}", OUTSIDE_IMPL),
        lib,
        &dirs,
        &out,
    );
    std::fs::remove_dir_all(&out).unwrap();
    assert!(!ok, "an outside type implements Float");
    assert!(msg.contains("E0277") && msg.contains("Sealed"), "{msg}");
    assert_eq!(msg.matches("error[").count(), 1, "{msg}");
}
