//! Native dispatcher/core proof and word stream for the WebAssembly replay.
use core::ffi::c_char;
use ricemath_graph_invariants::{self as core_fns, Error, Float, Graph, IntPoly, TuttePoly};
use ricemath_graph_invariants_capi::{self as capi, RmGraphinvErrorDetail};
use ricemath_graph_invariants_wasm::{FUNCTION_NAMES, call};
use std::io::{self, Write};
const EXACT: &str = include_str!("../../tests/fixtures/exact.tsv");
const F64: &str = include_str!("../../tests/fixtures/values.tsv");
const F32: &str = include_str!("../../tests/fixtures/values_f32.tsv");
type Failure = Box<dyn core::error::Error>;
trait Packed {
    fn packed(self) -> Result<Vec<u64>, Error>;
}
impl<T: Packed> Packed for Result<T, Error> {
    fn packed(self) -> Result<Vec<u64>, Error> {
        self?.packed()
    }
}
macro_rules! pack {
    ($ty:ty, $v:ident, $body:expr) => {
        impl Packed for $ty {
            fn packed(self) -> Result<Vec<u64>, Error> {
                let $v = self;
                Ok($body)
            }
        }
    };
}
pack!(usize, v, vec![u64::try_from(v).unwrap_or(0)]);
pack!(u64, v, vec![v]);
pack!(u32, v, vec![u64::from(v)]);
pack!(bool, v, vec![u64::from(v)]);
pack!(
    Graph,
    v,
    core::iter::once(u64::try_from(v.order()).unwrap_or(0))
        .chain((0..32).map(|i| u64::from(v.neighbors(i))))
        .collect()
);
pack!(
    Vec<[usize; 2]>,
    v,
    core::iter::once(u64::try_from(v.len()).unwrap_or(0))
        .chain(
            v.into_iter()
                .flatten()
                .map(|i| u64::try_from(i).unwrap_or(0))
        )
        .collect()
);
pack!(u128, v, {
    let c = capi::u128_of(v);
    vec![c.lo, c.hi]
});
pack!(IntPoly, v, {
    let p = capi::poly_of(&v);
    let mut words = vec![u64::from(p.degree)];
    for c in p.coefficients.iter().take(p.degree as usize + 1) {
        words.extend([c.lo, u64::from_ne_bytes(c.hi.to_ne_bytes())]);
    }
    words
});
pack!(TuttePoly, v, {
    let p = capi::tutte_of(&v);
    let mut words = vec![u64::from(p.x_degree), u64::from(p.y_degree)];
    for row in p.coefficients.chunks(25).take(p.x_degree as usize + 1) {
        words.extend(row.iter().take(p.y_degree as usize + 1));
    }
    words
});
fn detail() -> RmGraphinvErrorDetail {
    capi::fault_of(&Error::NoValue { reason: "" }, &[]).detail()
}
fn field(d: &RmGraphinvErrorDetail) -> String {
    d.field
        .iter()
        .take_while(|b| **b != 0)
        .map(|b| char::from(u8::from_ne_bytes(c_char::to_ne_bytes(*b))))
        .collect()
}
fn graphs(text: &str) -> Result<(Graph, Vec<u32>), Failure> {
    let (n, edges) = text.split_once(':').ok_or("missing graph separator")?;
    let n = n.parse::<u32>()?;
    let pairs: Vec<[usize; 2]> = edges
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| {
            let (a, b) = s.split_once('-').ok_or("missing edge separator")?;
            Ok([a.parse()?, b.parse()?])
        })
        .collect::<Result<_, Failure>>()?;
    let g = Graph::from_edges(n as usize, &pairs)?;
    let c = capi::graph_of(&g);
    let mut args = vec![n, u32::try_from(pairs.len())?];
    for pair in pairs {
        for v in pair {
            args.push(u32::try_from(v)?);
        }
    }
    let mut out = Vec::new();
    if call(10, false, &args, &mut out, &mut detail()) != 0 {
        return Err("graph_from_edges failed".into());
    }
    let words: Vec<u32> = core::iter::once(c.n).chain(c.adjacency).collect();
    if out != words.iter().map(|v| u64::from(*v)).collect::<Vec<_>>() {
        return Err("graph words differ".into());
    }
    Ok((g, words))
}
macro_rules! exact {
    ($name:ident, $g:ident, $n:ident; $($f:ident => $module:ident ($arg:ident)),* $(,)?) => {
        fn exact($name: &str, $g: &Graph, $n: usize) -> Result<Vec<u64>, Error> {
            match $name { $(stringify!($f) => core_fns::$module::$f($arg).packed(),)*
                _ => Err(Error::NoValue { reason: "unknown function" }), }
        }
    };
}
exact! { name, g, n;
    characteristic_polynomial => charpoly(g), laplacian_characteristic_polynomial => charpoly(g),
    chromatic_polynomial => chromatic(g), matching_polynomial => matching(g),
    independence_polynomial => independence(g), clique_polynomial => independence(g),
    tutte_polynomial => tutte(g), chromatic_number => chromatic(g),
    independence_number => independence(g), clique_number => independence(g),
    component_count => metric(g), diameter => metric(g), radius => metric(g), girth => metric(g),
    triangle_count => metric(g), wiener_index => metric(g), perfect_matching_count => matching(g),
    spanning_tree_count => trees(g), labeled_graph_count => families(n),
    connected_labeled_graph_count => families(n), labeled_tree_count => families(n),
    unlabeled_graph_count => families(n), unlabeled_tree_count => families(n),
}
fn spectrum<T: Float>(name: &str, g: &Graph, len: usize) -> Result<Vec<u64>, Error> {
    let mut out = vec![T::ZERO; len];
    let count = match name {
        "adjacency_spectrum" => core_fns::spectrum::adjacency_spectrum(g, &mut out),
        "laplacian_spectrum" => core_fns::spectrum::laplacian_spectrum(g, &mut out),
        "signless_laplacian_spectrum" => {
            core_fns::spectrum::signless_laplacian_spectrum(g, &mut out)
        }
        "normalized_laplacian_spectrum" => {
            core_fns::spectrum::normalized_laplacian_spectrum(g, &mut out)
        }
        _ => Err(Error::NoValue {
            reason: "unknown spectrum",
        }),
    }?;
    Ok(out
        .iter()
        .take(count)
        .map(|v| v.to_f64().to_bits())
        .collect())
}
fn joined<T>(values: &[T], render: impl Fn(&T) -> String) -> String {
    if values.is_empty() {
        "-".into()
    } else {
        values.iter().map(render).collect::<Vec<_>>().join(",")
    }
}
fn replay_row(
    kind: &str,
    cells: &[&str],
    header: &[&str],
    id: &str,
    out: &mut impl Write,
) -> Result<(), Failure> {
    let col = |name| -> Result<&str, Failure> {
        let i = header
            .iter()
            .position(|v| *v == name)
            .ok_or("missing column")?;
        Ok(cells.get(i).ok_or("missing cell")?)
    };
    let name = col("function")?;
    let number = FUNCTION_NAMES
        .iter()
        .position(|v| v.to_bytes() == name.as_bytes())
        .ok_or("unknown function")?;
    let (g, mut args) = if col("graph")? == "-" {
        (Graph::empty(0)?, vec![])
    } else {
        graphs(col("graph")?)?
    };
    let ints = col("ints")?;
    let ints: Vec<u32> = if ints == "-" {
        vec![]
    } else {
        ints.split(';').map(str::parse).collect::<Result<_, _>>()?
    };
    args.extend(&ints);
    let n = ints.first().copied().unwrap_or(0) as usize;
    let reference = match kind {
        "int" => exact(name, &g, n),
        "f32" => spectrum::<f32>(name, &g, n),
        _ => spectrum::<f64>(name, &g, n),
    };
    let mut words = Vec::new();
    let mut d = detail();
    let code = call(
        u32::try_from(number)?,
        kind == "f32",
        &args,
        &mut words,
        &mut d,
    );
    let field = field(&d);
    match reference {
        Ok(want) if code == 0 && want == words => {}
        Err(e) => {
            let (kind, name) = match e {
                Error::InvalidInput { name, .. } => (1, name),
                Error::NoValue { .. } => (2, ""),
                _ => return Err("unknown core error".into()),
            };
            if code == 100 || code & 255 != kind || field != name {
                return Err(format!("core error differs: code {code}, field {field}").into());
            }
        }
        _ => return Err("core result words or status differ".into()),
    }
    writeln!(
        out,
        "R\t{kind}\t{name}\t{id}\t{}\t{code}\t{}\t{}",
        joined(&args, ToString::to_string),
        joined(&words, |v| format!("{v:016x}")),
        if field.is_empty() { "-" } else { &field }
    )?;
    Ok(())
}
fn excel_replay(out: &mut impl Write) -> Result<(), Failure> {
    let g = Graph::cycle(4)?;
    let c = capi::graph_of(&g);
    let graph_args: Vec<u32> = core::iter::once(c.n).chain(c.adjacency).collect();
    let mut total = 0;
    macro_rules! row {
        ($name:ident, $args:expr, $value:expr) => {{
            let args: Vec<u32> = $args;
            let expected = $value.packed()?;
            let number = FUNCTION_NAMES
                .iter()
                .position(|v| v.to_bytes() == stringify!($name).as_bytes())
                .ok_or("missing function")?;
            let mut actual = Vec::new();
            let code = call(
                u32::try_from(number)?,
                false,
                &args,
                &mut actual,
                &mut detail(),
            );
            if code != 0 || actual != expected {
                return Err(concat!(stringify!($name), ": native words differ").into());
            }
            writeln!(
                out,
                "R\tint\t{}\tcore\t{}\t0\t{}\t-",
                stringify!($name),
                joined(&args, ToString::to_string),
                joined(&expected, |v| format!("{v:016x}"))
            )?;
            total += 1;
        }};
    }
    row!(
        signless_laplacian_characteristic_polynomial,
        graph_args.clone(),
        core_fns::charpoly::signless_laplacian_characteristic_polynomial(&g)
    );
    row!(
        distance_characteristic_polynomial,
        graph_args.clone(),
        core_fns::charpoly::distance_characteristic_polynomial(&g)
    );
    row!(
        seidel_characteristic_polynomial,
        graph_args.clone(),
        core_fns::charpoly::seidel_characteristic_polynomial(&g)
    );
    row!(
        walk_count,
        graph_args.iter().copied().chain([2]).collect(),
        core_fns::charpoly::walk_count(&g, 2)
    );
    row!(
        closed_walk_count,
        graph_args.iter().copied().chain([2]).collect(),
        core_fns::charpoly::closed_walk_count(&g, 2)
    );
    row!(
        line_graph,
        graph_args.clone(),
        core_fns::chromatic::line_graph(&g)
    );
    row!(
        chromatic_index,
        graph_args.clone(),
        core_fns::chromatic::chromatic_index(&g)
    );
    row!(
        acyclic_orientation_count,
        graph_args.clone(),
        core_fns::chromatic::acyclic_orientation_count(&g)
    );
    row!(
        proper_colouring_count,
        graph_args.iter().copied().chain([2]).collect(),
        core_fns::chromatic::proper_colouring_count(&g, 2)
    );
    row!(
        labeled_rooted_tree_count,
        vec![4],
        core_fns::families::labeled_rooted_tree_count(4)
    );
    row!(
        labeled_forest_count,
        vec![4],
        core_fns::families::labeled_forest_count(4)
    );
    row!(
        unlabeled_rooted_tree_count,
        vec![4],
        core_fns::families::unlabeled_rooted_tree_count(4)
    );
    row!(
        unlabeled_connected_graph_count,
        vec![4],
        core_fns::families::unlabeled_connected_graph_count(4)
    );
    row!(
        unlabeled_forest_count,
        vec![4],
        core_fns::families::unlabeled_forest_count(4)
    );
    row!(
        labeled_even_graph_count,
        vec![4],
        core_fns::families::labeled_even_graph_count(4)
    );
    row!(
        labeled_bicoloured_graph_count,
        vec![4],
        core_fns::families::labeled_bicoloured_graph_count(4)
    );
    row!(
        domination_polynomial,
        graph_args.clone(),
        core_fns::independence::domination_polynomial(&g)
    );
    row!(
        domination_number,
        graph_args.clone(),
        core_fns::independence::domination_number(&g)
    );
    row!(
        independent_domination_number,
        graph_args.clone(),
        core_fns::independence::independent_domination_number(&g)
    );
    row!(
        vertex_cover_number,
        graph_args.clone(),
        core_fns::independence::vertex_cover_number(&g)
    );
    row!(
        matching_number,
        graph_args.clone(),
        core_fns::matching::matching_number(&g)
    );
    row!(maximum_matching, graph_args.clone(), {
        let mut edges = [[0; 2]; 16];
        let count = core_fns::matching::maximum_matching(&g, &mut edges)?;
        edges.iter().take(count).copied().collect::<Vec<_>>()
    });
    row!(
        hosoya_index,
        graph_args.clone(),
        core_fns::matching::hosoya_index(&g)
    );
    row!(
        edge_cover_number,
        graph_args.clone(),
        core_fns::matching::edge_cover_number(&g)
    );
    row!(
        eccentricity,
        graph_args.iter().copied().chain([2]).collect(),
        core_fns::metric::eccentricity(&g, 2)
    );
    row!(center, graph_args.clone(), core_fns::metric::center(&g));
    row!(
        periphery,
        graph_args.clone(),
        core_fns::metric::periphery(&g)
    );
    row!(
        is_bipartite,
        graph_args.clone(),
        core_fns::metric::is_bipartite(&g)
    );
    row!(
        odd_girth,
        core::iter::once(3)
            .chain(capi::graph_of(&Graph::cycle(3)?).adjacency)
            .collect(),
        core_fns::metric::odd_girth(&Graph::cycle(3)?)
    );
    row!(
        hyper_wiener_index,
        graph_args.clone(),
        core_fns::metric::hyper_wiener_index(&g)
    );
    row!(
        degree_distance,
        graph_args.clone(),
        core_fns::metric::degree_distance(&g)
    );
    row!(
        gutman_index,
        graph_args.clone(),
        core_fns::metric::gutman_index(&g)
    );
    row!(
        flow_polynomial,
        graph_args.clone(),
        core_fns::tutte::flow_polynomial(&g)
    );
    row!(
        reliability_polynomial,
        graph_args.clone(),
        core_fns::tutte::reliability_polynomial(&g)
    );
    writeln!(out, "END {total}")?;
    Ok(())
}
fn main() -> Result<(), Failure> {
    if std::env::args().any(|arg| arg == "--excel") {
        return excel_replay(&mut io::stdout().lock());
    }
    let mut out = io::stdout().lock();
    let mut err = io::stderr().lock();
    let mut total = 0;
    let mut failed = false;
    for (kind, file, text, expected) in [
        ("int", "exact.tsv", EXACT, 903),
        ("f64", "values.tsv", F64, 212),
        ("f32", "values_f32.tsv", F32, 212),
    ] {
        let mut lines = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.starts_with('#') && !l.is_empty());
        let header: Vec<_> = lines
            .next()
            .ok_or("missing header")?
            .1
            .split('\t')
            .collect();
        let mut count = 0;
        for (line, row) in lines {
            let id = format!("{file}:{}", line + 1);
            let cells: Vec<_> = row.split('\t').collect();
            if let Err(e) = replay_row(kind, &cells, &header, &id, &mut out) {
                writeln!(err, "{kind} {id} {row}: {e}")?;
                failed = true;
            }
            count += 1;
        }
        if count != expected {
            writeln!(err, "{file}: {count} rows, expected {expected}")?;
            failed = true;
        }
        total += count;
    }
    writeln!(out, "END {total}")?;
    if failed {
        std::process::exit(1);
    }
    Ok(())
}
