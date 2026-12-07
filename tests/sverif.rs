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
// evidence files that exist, and open or absent surfaces stay SKIPPED (exempt, not inferred).
#[test]
fn binding_inventory_evidence() {
    let report = include_str!("../docs/sverif/report.md");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for n in 1..=18 {
        let key = format!("| D5.{n} |");
        let row = report
            .lines()
            .find(|l| l.starts_with(&key))
            .unwrap_or_else(|| panic!("missing row {key}"));
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(cells[2] == "SKIPPED", "{row}: unfinished rows stay exempt");
        assert!(
            cells[3].starts_with("F2/F3:") || cells[3].starts_with("F3:"),
            "{row}"
        );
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
    let absent = report.lines().find(|l| l.starts_with("| D5.18 |")).unwrap();
    assert!(absent.contains("absent pyo3/SIMD exempt"));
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
