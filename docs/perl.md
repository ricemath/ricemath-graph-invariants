# Perl

## Status

`perl/` contains Math::RiceMath::GraphInvariants version 0.1.0, a pure-Perl
port. It is not on CPAN and has not been published. Perl 5.20 or later is
required. The optional exports cover the nine invariant modules below.

## Why this route

This port implements the mathematics in Perl rather than calling the C library.
It needs no compiler, Rust installation, shared library, or runtime module outside
Perl core. Core Math::BigInt preserves exact integer arithmetic; the port keeps
the Rust integer bounds and reports overflow rather than wrapping. Spectra use
Perl floating-point arithmetic and square roots, so compare with a numerical
bound rather than expecting Rust/libm bits on every platform.

## Setup

Run from the repository root without installing anything:

```sh
perl -Iperl/lib perl/examples/example.pl
```

For a local installation, run these commands inside a clean copy of `perl/`.
`make install` installs into the chosen local prefix:

```sh
perl Makefile.PL INSTALL_BASE="$HOME/perl5"
make
make install
```

Add the prefix's `lib/perl5` directory to `PERL5LIB` for subsequent programs.
Use a clean copy of the dist for these commands: MakeMaker produces build files.
The repository gate's distribution test builds only in a temporary directory.

## API

Import functions explicitly with `use Math::RiceMath::GraphInvariants qw(...)`;
nothing is exported by default. Each row below names one optional export.
`g` is a Graph object, `n` a nonnegative vertex count, `v` a zero-based vertex,
`k` an integer, and `out` an array reference. Counts are exact scalars, sometimes
Math::BigInt objects; stringify them with `"$value"` or `%s` to preserve digits.
Avoid coercing large exact values to floating point.

Graphs are simple, undirected and unweighted, with at most 32 vertices.
Limits describe supported inputs, not practical running times. Colouring,
Tutte, matching, independence and domination routines can take exponential time.

### Graph constructors and methods

Use `Math::RiceMath::GraphInvariants::Graph` as the class (abbreviated `G` here).
Prefer checked constructors over `new(n => n, adj => ARRAY)`, which constructs
raw fields without validation. Endpoints must be in range, without loops or
repeated undirected edges. Graph edits return a new graph.

| Method | Arguments | Result |
|---|---|---|
| `G->empty`, `G->complete` | n, 0..32 | Graph |
| `G->path` | n, 0..32 | Graph |
| `G->star` | n, 1..32 | Graph |
| `G->cycle` | n, 3..32 | Graph |
| `G->wheel` | n, 4..32 | Graph |
| `G->from_edges` | n, `[[u,v], ...]` | Graph |
| `G->complete_bipartite` | a, b; a+b <= 32 | Graph |
| `G->hypercube` | d, 0..5 | Graph with 2^d vertices |
| `G->grid` | r, c; nonnegative, r*c <= 32 | Graph |
| `G->petersen` | none | Graph on 10 vertices |
| `G->new` | `n => n, adj => ARRAY` | Raw Graph |
| `order`, `size` | none | Vertex count, edge count |
| `has_edge` | u, v | Boolean |
| `neighbors`, `degree` | v | Neighbor bitset, degree |
| `vertex_set` | none | Vertex bitset |
| `complement`, `copy` | none | Graph |
| `equals` | other Graph | Boolean |
| `with_edge`, `without_edge` | u, v | Graph |
| `without_vertex` | v | Graph with remaining vertices renumbered |
| `contract` | u, v | Graph with vertices contracted |
| `edges` | none | Iterator; `next_edge` returns `[u,v]`, then undef |

Bitsets use bit v for vertex v. The package functions `Graph::bit(v)`,
`Graph::low_bits(n)` and `Graph::lowest(bits)` provide bit helpers;
`lowest(0)` returns 32. `G->MAX_VERTICES` is 32.

### Characteristic polynomials and walks

| Function | Arguments | Result |
|---|---|---|
| `characteristic_polynomial` | g | IntPoly, det(xI-A) |
| `laplacian_characteristic_polynomial` | g | IntPoly, det(xI-(D-A)) |
| `signless_laplacian_characteristic_polynomial` | g | IntPoly, det(xI-(D+A)) |
| `distance_characteristic_polynomial` | connected g | IntPoly of the distance matrix |
| `seidel_characteristic_polynomial` | g | IntPoly of J-I-2A |
| `walk_count` | g, k in 0..128 | u128 count, sum of entries of A^k |
| `closed_walk_count` | g, k in 0..128 | u128 count, trace of A^k |

### Colouring

| Function | Arguments | Result |
|---|---|---|
| `chromatic_polynomial` | g | IntPoly, proper colourings as a function of k |
| `chromatic_number` | g | Minimum vertex colours |
| `line_graph` | g with at most 32 edges | Graph whose vertices represent edges of g |
| `chromatic_index` | g with at most 32 edges | Minimum edge colours |
| `acyclic_orientation_count` | g | Exact count, absolute chromatic polynomial at -1 |
| `proper_colouring_count` | g, k | Exact count, chromatic polynomial at k |

### Families

All twelve functions return Math::BigInt values bounded by u128; an intermediate
overflow can also give NoValue. The supported n ranges are listed below.

| Function | Arguments | Result |
|---|---|---|
| `labeled_graph_count` | n in 0..16 | Labeled simple graph count |
| `connected_labeled_graph_count` | n in 0..16 | Connected labeled graph count |
| `labeled_tree_count` | n in 0..28 | Labeled tree count |
| `unlabeled_graph_count` | n in 0..16 | Unlabeled simple graph count |
| `unlabeled_tree_count` | n in 0..84 | Unlabeled unrooted tree count |
| `labeled_rooted_tree_count` | n in 0..27 | Labeled rooted tree count |
| `labeled_forest_count` | n in 0..28 | Labeled forest count |
| `unlabeled_rooted_tree_count` | n in 0..84 | Unlabeled rooted tree count |
| `unlabeled_connected_graph_count` | n in 0..16 | Connected unlabeled graph count |
| `unlabeled_forest_count` | n in 0..84 | Unlabeled forest count |
| `labeled_even_graph_count` | n in 0..17 | Labeled graphs with all degrees even |
| `labeled_bicoloured_graph_count` | n in 0..20 | Labeled graphs with a designated proper two-colouring |

### Independence, domination and matching

| Function | Arguments | Result |
|---|---|---|
| `independence_polynomial` | g | IntPoly counting independent sets by size |
| `clique_polynomial` | g | IntPoly counting cliques by size |
| `independence_number` | g | Largest independent-set size |
| `clique_number` | g | Largest clique size |
| `domination_polynomial` | g, at most 24 vertices | IntPoly counting dominating sets by size |
| `domination_number` | g, at most 24 vertices | Least dominating-set size |
| `independent_domination_number` | g | Least maximal independent-set size |
| `vertex_cover_number` | g | Least vertex-cover size |
| `matching_polynomial` | g | IntPoly, coefficient (-1)^k m_k at x^(n-2k) |
| `perfect_matching_count` | g | Exact perfect-matching count |
| `matching_number` | g | Maximum matching size |
| `maximum_matching` | g, out with at least floor(n/2) slots | Pair count; writes `[u,v]` pairs, preserves later slots |
| `hosoya_index` | g | Count of all matchings, including the empty matching |
| `edge_cover_number` | g without isolates | Least edge-cover size |

### Distances and cycles

Distances count edges. Distance aggregates require a nonempty connected graph.

| Function | Arguments | Result |
|---|---|---|
| `component_count` | g | Number of connected components |
| `diameter` | g | Largest eccentricity |
| `radius` | g | Smallest eccentricity |
| `wiener_index` | g | Sum of unordered pair distances |
| `girth` | g with a cycle | Shortest cycle length |
| `triangle_count` | g | Number of unordered triangles |
| `eccentricity` | g, v | Greatest distance from v |
| `center` | g | Bitset of vertices with minimum eccentricity |
| `periphery` | g | Bitset of vertices with maximum eccentricity |
| `is_bipartite` | g | Boolean; true when no odd cycle exists |
| `odd_girth` | g with an odd cycle | Shortest odd-cycle length |
| `hyper_wiener_index` | g | Sum of (d*d+d)/2 over unordered pairs |
| `degree_distance` | g | Sum of (deg(u)+deg(v))*d over unordered pairs |
| `gutman_index` | g | Sum of deg(u)*deg(v)*d over unordered pairs |

### Spectra, trees and Tutte specializations

Spectrum outputs must have at least n slots. Each spectrum writes the first n
values in ascending order, preserves later slots, and returns n. The normalized
Laplacian uses zero diagonal entries for isolated vertices. There is no f32 mode.

| Function | Arguments | Result |
|---|---|---|
| `adjacency_spectrum` | g, out | Count; writes eigenvalues of A |
| `laplacian_spectrum` | g, out | Count; writes eigenvalues of D-A |
| `signless_laplacian_spectrum` | g, out | Count; writes eigenvalues of D+A |
| `normalized_laplacian_spectrum` | g, out | Count; writes eigenvalues of I-D^(-1/2) A D^(-1/2) |
| `spanning_tree_count` | g | Exact u128 count; zero for empty or disconnected g |
| `tutte_polynomial` | g, at most 24 edges | TuttePoly |
| `flow_polynomial` | g, at most 24 edges | IntPoly, nowhere-zero flows |
| `reliability_polynomial` | g, at most 24 edges | IntPoly, all-terminal reliability in edge survival probability |

### Polynomial objects

The classes `Math::RiceMath::GraphInvariants::IntPoly` and
`Math::RiceMath::GraphInvariants::TuttePoly` load through the main module.
An IntPoly has degree at most 32 and signed i128 coefficients, stored from x^0
upward. `IntPoly->from_coefficients(ARRAY)` or `->new(coeffs => ARRAY)`
constructs it; trailing zeros are trimmed. `coefficients` returns a copy as an
array reference of decimal strings; `coefficient(k)` returns zero outside the
degree; `degree` returns the degree and `evaluate(x)` uses checked i128 Horner
arithmetic. The zero polynomial has degree zero.

A TuttePoly has u64 coefficients and x/y degrees at most 24.
`TuttePoly->from_coefficients(dx, dy, ARRAY)` accepts row-major coefficients
with y varying fastest. The equivalent constructor is
`->new(dx => dx, dy => dy, coeffs => ARRAY)`. Read with `coefficient(i,j)`,
`x_degree` and `y_degree`; absent terms are zero. `add(i,j,v)` checks u64
addition. `evaluate(x,y)` uses checked i128 Horner arithmetic.

## Errors

Fallible calls throw objects derived from
`Math::RiceMath::GraphInvariants::Error`. Capture `$@` immediately after `eval`
and use `ref` and `->isa` as in the example. Errors stringify to their message;
all expose `kind` and `message`.

- `Math::RiceMath::GraphInvariants::Error::InvalidInput` has kind
  `InvalidInput`, plus `name` and `reason`. Constructors reject invalid sizes,
  loops and repeated edges; short output arrays are rejected before writing.
- `Math::RiceMath::GraphInvariants::Error::NoValue` has kind `NoValue` and
  `reason`. It covers missing distances or cycles, isolated vertices for edge
  covers, checked integer overflow, and failure of Jacobi to converge in 64 sweeps.

For the empty graph, characteristic, independence and matching polynomials are
one, and the spanning-tree count is zero. The empty perfect matching counts as
one. Diameter, radius and distance aggregates give NoValue. See the individual
module POD under [`perl/lib/`](../perl/lib/) for further contracts.

## Lint and tests

Run the complete check from the repository root with `tools/gate.sh`. Its Perl
steps check every `.pm`, `.t`, `.pl` and Makefile.PL with `perl -c`, check module
POD with `podchecker`, run perlcritic at severity 3 with `perl/.perlcriticrc`,
check that perltidy with `perl/.perltidyrc` makes no change, and run
`prove -I perl/lib -r perl/t`. Optional perlcritic/perltidy checks run when those
tools are installed; prove runs when Test2::V0 is installed. No new runtime
dependency is needed. Lint exceptions must name the policy and a reason:
`## no critic (Policy::Name) -- reason`.

The repository tests require Test2::V0 and the surrounding checkout, including
the generated fixtures. Run them before creating MakeMaker build files. For just
the documentation and distribution checks:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

`20-docs.t` checks the script, each output line and every optional export name.
`21-dist.t` copies the distribution to a temporary directory, runs
`perl Makefile.PL`, `make distcheck` and `make dist`, then checks that the tarball
contains every MANIFEST entry. It skips with a reason if make is missing and
removes its temporary copy automatically. It leaves no build files in the tree.
This is a local packaging check; nothing is uploaded to CPAN.

## Example

[`perl/examples/example.pl`](../perl/examples/example.pl) uses a four-cycle for
calls from five modules and catches an empty-graph diameter error. The Perl block
below is checked byte for byte against the script by `perl/t/20-docs.t`.

```perl
package main;
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(
    spanning_tree_count chromatic_polynomial independence_number labeled_tree_count diameter
);
use Math::RiceMath::GraphInvariants::Graph ();

my $graph = Math::RiceMath::GraphInvariants::Graph->cycle(4);
printf "spanning_tree_count: %s\n",    spanning_tree_count($graph);
printf "chromatic_polynomial: %s\n",   join q{ }, @{ chromatic_polynomial($graph)->coefficients };
printf "independence_number: %s\n",    independence_number($graph);
printf "labeled_tree_count(10): %s\n", labeled_tree_count(10);
printf "diameter: %s\n",               diameter($graph);

my $error;
eval { diameter( Math::RiceMath::GraphInvariants::Graph->empty(0) ); 1; } or $error = $@;
if ( ref $error && $error->isa('Math::RiceMath::GraphInvariants::Error::NoValue') ) {
    printf "diameter(empty): %s %s\n", $error->kind, $error->reason;
}
else {
    die "Expected a NoValue error\n";
}
1;
```

<!-- expected output of perl/examples/example.pl -->
```text
spanning_tree_count: 4
chromatic_polynomial: 0 -3 6 -4 1
independence_number: 2
labeled_tree_count(10): 100000000
diameter: 2
diameter(empty): NoValue the graph has no vertices
```
