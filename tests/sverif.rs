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
        "independent_domination_number" => common::one(independent_domination_number(g)?),
        "vertex_cover_number" => common::one(vertex_cover_number(g)?),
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
        assert!(matches!(
            count(c[0], n + 1),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        return;
    }
    let want: u128 = c[5].parse().unwrap();
    assert_eq!(count(c[0], n), Ok(want), "{} {n}", c[0]);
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
            let y = spectra::<T>(c[0], &g);
            let o = common::nums(c[5]);
            assert_eq!(y.len(), o.len());
            let k = common::num(c[if T::MANTISSA_DIGITS == 53 { 7 } else { 8 }]);
            let scale = o.iter().fold(1.0_f64, |a, b| a.max(b.abs()));
            assert!(k <= 64.0);
            for column in [c[5], c[6]].into_iter().filter(|s| *s != "-") {
                let expected = common::nums(column);
                assert_eq!(y.len(), expected.len());
                for (a, b) in y.iter().zip(expected) {
                    assert!(
                        common::within((a.to_f64() - b).abs(), k * common::eps::<T>() * scale),
                        "{line}: {a:?}"
                    );
                }
            }
        } else {
            let got = exact(c[0], &g, &ints);
            match c[4] {
                "-" => {
                    let v = got.unwrap();
                    for column in [c[5], c[6]].into_iter().filter(|s| *s != "-") {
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
