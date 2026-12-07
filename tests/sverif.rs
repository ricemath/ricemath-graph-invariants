//! Independent fresh oracle replay and release boundary verification.
#[cfg(test)]
mod common;
use ricemath_graph_invariants::{self as r, Error, Float, Graph};

fn exact(f: &str, g: &Graph) -> Result<Vec<i128>, Error> {
    use r::*;
    Ok(match f {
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
fn fresh<T: Float>() {
    let mut rows = 0;
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(3)
    {
        let c: Vec<_> = line.split('\t').collect();
        let g = common::graph(c[2]);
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
            let got = exact(c[0], &g);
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
