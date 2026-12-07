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
            && o
                .iter()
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
