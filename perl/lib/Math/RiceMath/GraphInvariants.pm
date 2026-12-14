package Math::RiceMath::GraphInvariants;

use strict;
use warnings;

use Exporter qw(import);

use Math::RiceMath::GraphInvariants::Error ();
use Math::RiceMath::GraphInvariants::Graph ();

our $VERSION = 'v0.1.1';

use Math::RiceMath::GraphInvariants::Poly     ();
use Math::RiceMath::GraphInvariants::Charpoly qw(
    characteristic_polynomial laplacian_characteristic_polynomial
    signless_laplacian_characteristic_polynomial distance_characteristic_polynomial
    seidel_characteristic_polynomial walk_count closed_walk_count
);
use Math::RiceMath::GraphInvariants::Chromatic qw(
    chromatic_polynomial chromatic_number line_graph chromatic_index
    acyclic_orientation_count proper_colouring_count
);
use Math::RiceMath::GraphInvariants::Families qw(
    labeled_graph_count connected_labeled_graph_count labeled_tree_count
    unlabeled_graph_count unlabeled_tree_count labeled_rooted_tree_count
    labeled_forest_count unlabeled_rooted_tree_count unlabeled_connected_graph_count
    unlabeled_forest_count labeled_even_graph_count labeled_bicoloured_graph_count
);
use Math::RiceMath::GraphInvariants::Independence qw(
    independence_polynomial clique_polynomial independence_number clique_number
    domination_polynomial domination_number independent_domination_number vertex_cover_number
);
use Math::RiceMath::GraphInvariants::Matching qw(
    matching_polynomial perfect_matching_count matching_number
    maximum_matching hosoya_index edge_cover_number
);
use Math::RiceMath::GraphInvariants::Metric qw(
    component_count diameter radius wiener_index girth triangle_count eccentricity center
    periphery is_bipartite odd_girth hyper_wiener_index degree_distance gutman_index
);
use Math::RiceMath::GraphInvariants::Spectrum qw(
    adjacency_spectrum laplacian_spectrum signless_laplacian_spectrum normalized_laplacian_spectrum
);
use Math::RiceMath::GraphInvariants::Trees qw(spanning_tree_count);
use Math::RiceMath::GraphInvariants::Tutte
    qw(tutte_polynomial flow_polynomial reliability_polynomial);
our @EXPORT_OK = (
    @Math::RiceMath::GraphInvariants::Charpoly::EXPORT_OK,
    @Math::RiceMath::GraphInvariants::Chromatic::EXPORT_OK,
    @Math::RiceMath::GraphInvariants::Families::EXPORT_OK,
    @Math::RiceMath::GraphInvariants::Independence::EXPORT_OK,
    @Math::RiceMath::GraphInvariants::Matching::EXPORT_OK,
    @Math::RiceMath::GraphInvariants::Metric::EXPORT_OK,
    @Math::RiceMath::GraphInvariants::Spectrum::EXPORT_OK,
    @Math::RiceMath::GraphInvariants::Trees::EXPORT_OK,
    @Math::RiceMath::GraphInvariants::Tutte::EXPORT_OK,
);

1;

__END__

=head1 NAME

Math::RiceMath::GraphInvariants - Exact counts, polynomials and measures of small graphs, in pure Perl

=head1 VERSION

This document describes version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;

    use Math::RiceMath::GraphInvariants qw(spanning_tree_count chromatic_polynomial diameter);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $graph = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print 'spanning trees: ', spanning_tree_count($graph), "\n";
    print 'chromatic polynomial: ',
        join( q{ }, @{ chromatic_polynomial($graph)->coefficients } ), "\n";
    print 'diameter: ', diameter($graph), "\n";

This program prints:

    spanning trees: 4
    chromatic polynomial: 0 -3 6 -4 1
    diameter: 2

=head1 DESCRIPTION

This library answers questions about graphs. A graph is a set of vertices
with edges between some of them. The library counts and measures things in a
graph. Most answers are exact whole numbers with no rounding.

The library calculates spanning tree counts, characteristic and related
polynomials, chromatic, independence, clique, domination and matching
numbers and polynomials, Tutte, flow and reliability polynomials,
distance and cycle measures, spectra, and counts of graph families.

A graph is simple, undirected and unweighted. A graph has at most 32
vertices. Some functions have a lower limit. Some functions can take
exponential time.

The module is pure Perl. It has no runtime dependency outside the Perl core.
Build a graph with a constructor of L<Math::RiceMath::GraphInvariants::Graph>.
Pass the graph object to a function.

=head1 INSTALLATION

Install the module from CPAN with this command:

    cpanm Math::RiceMath::GraphInvariants

The module needs Perl 5.20 or newer. It needs no compiler and no other module.

To install from an unpacked copy of the distribution, run these commands:

    perl Makefile.PL
    make
    make test
    make install

=head1 EXPORTS

The module exports nothing by default. Each function in C<@EXPORT_OK> is
an optional export. Name each function that you need:

    use Math::RiceMath::GraphInvariants qw(spanning_tree_count diameter);

=head1 FUNCTIONS

In this section, C<$g> is a Graph object, C<$n> is a nonnegative vertex
count, C<$v> is a zero-based vertex, and C<$k> is an integer. C<\@out> is an
array reference. Each polynomial is an IntPoly object. Its
C<coefficients> method returns the whole-number coefficients from the
constant term upward, as decimal strings.

=head2 characteristic_polynomial

Call: C<characteristic_polynomial($g)>

Inputs: C<g>: a Graph object (at most 32 vertices).

Returns: An IntPoly: det(xI-A).

Errors: C<NoValue> if a coefficient does not fit the signed 128-bit type.

Example:

    use Math::RiceMath::GraphInvariants qw(characteristic_polynomial);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print join( q{ }, @{ characteristic_polynomial($g)->coefficients } ), "\n";

=head2 laplacian_characteristic_polynomial

Call: C<laplacian_characteristic_polynomial($g)>

Inputs: C<g>: a Graph object (at most 32 vertices).

Returns: An IntPoly: det(xI-(D-A)).

Errors: C<NoValue> if a coefficient does not fit the signed 128-bit type.

Example:

    use Math::RiceMath::GraphInvariants qw(laplacian_characteristic_polynomial);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print join( q{ }, @{ laplacian_characteristic_polynomial($g)->coefficients } ), "\n";

=head2 signless_laplacian_characteristic_polynomial

Call: C<signless_laplacian_characteristic_polynomial($g)>

Inputs: C<g>: a Graph object (at most 32 vertices).

Returns: An IntPoly: det(xI-(D+A)).

Errors: C<NoValue> if a coefficient does not fit the signed 128-bit type.

Example:

    use Math::RiceMath::GraphInvariants qw(signless_laplacian_characteristic_polynomial);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print join( q{ }, @{ signless_laplacian_characteristic_polynomial($g)->coefficients } ), "\n";

=head2 seidel_characteristic_polynomial

Call: C<seidel_characteristic_polynomial($g)>

Inputs: C<g>: a Graph object (at most 32 vertices).

Returns: An IntPoly: the polynomial of the Seidel matrix J-I-2A.

Errors: C<NoValue> if a coefficient does not fit the signed 128-bit type.

Example:

    use Math::RiceMath::GraphInvariants qw(seidel_characteristic_polynomial);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print join( q{ }, @{ seidel_characteristic_polynomial($g)->coefficients } ), "\n";

=head2 distance_characteristic_polynomial

Call: C<distance_characteristic_polynomial($g)>

Inputs: C<g>: a connected Graph object.

Returns: An IntPoly of the distance matrix.

Errors: C<NoValue> if the graph is not connected. C<NoValue> if a coefficient does not fit the signed 128-bit type.

Example:

    use Math::RiceMath::GraphInvariants qw(distance_characteristic_polynomial);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print join( q{ }, @{ distance_characteristic_polynomial($g)->coefficients } ), "\n";

=head2 walk_count

Call: C<walk_count($g, $k)>

Inputs: C<g>: a Graph object. C<k>: an integer from 0 to 128.

Returns: The sum of the entries of A^k, as an exact count (a Math::BigInt object when large).

Errors: C<InvalidInput> (name C<k>) if C<k> is above 128. C<NoValue> on overflow.

Example:

    use Math::RiceMath::GraphInvariants qw(walk_count);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print walk_count($g, 2), "\n";

=head2 closed_walk_count

Call: C<closed_walk_count($g, $k)>

Inputs: C<g>: a Graph object. C<k>: an integer from 0 to 128.

Returns: The trace of A^k, as an exact count. Length 0 gives the vertex count.

Errors: C<InvalidInput> (name C<k>) if C<k> is above 128. C<NoValue> on overflow.

Example:

    use Math::RiceMath::GraphInvariants qw(closed_walk_count);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print closed_walk_count($g, 2), "\n";

=head2 chromatic_polynomial

Call: C<chromatic_polynomial($g)>

Inputs: C<g>: a Graph object.

Returns: An IntPoly: the number of proper colourings as a function of the number of colours.

Errors: C<NoValue> if a coefficient does not fit the signed 128-bit type.

Example:

    use Math::RiceMath::GraphInvariants qw(chromatic_polynomial);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print join( q{ }, @{ chromatic_polynomial($g)->coefficients } ), "\n";

=head2 chromatic_number

Call: C<chromatic_number($g)>

Inputs: C<g>: a Graph object.

Returns: An integer: the fewest vertex colours.

Errors: C<NoValue> if the result or an intermediate value does not fit its integer type.

Example:

    use Math::RiceMath::GraphInvariants qw(chromatic_number);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print chromatic_number($g), "\n";

=head2 line_graph

Call: C<line_graph($g)>

Inputs: C<g>: a Graph object with at most 32 edges.

Returns: A Graph object. Its vertices are the edges of C<g>.

Errors: C<InvalidInput> (name C<g>) if C<g> has more than 32 edges.

Example:

    use Math::RiceMath::GraphInvariants qw(line_graph);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print line_graph($g)->order, "\n";

=head2 chromatic_index

Call: C<chromatic_index($g)>

Inputs: C<g>: a Graph object with at most 32 edges.

Returns: An integer: the fewest edge colours.

Errors: C<InvalidInput> if C<g> has more than 32 edges.

Example:

    use Math::RiceMath::GraphInvariants qw(chromatic_index);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print chromatic_index($g), "\n";

=head2 acyclic_orientation_count

Call: C<acyclic_orientation_count($g)>

Inputs: C<g>: a Graph object.

Returns: An exact count: the absolute value of the chromatic polynomial at -1.

Errors: C<NoValue> if the result or an intermediate value does not fit its integer type.

Example:

    use Math::RiceMath::GraphInvariants qw(acyclic_orientation_count);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print acyclic_orientation_count($g), "\n";

=head2 proper_colouring_count

Call: C<proper_colouring_count($g, $k)>

Inputs: C<g>: a Graph object. C<k>: an integer, the number of colours.

Returns: An exact count: the chromatic polynomial at C<k>.

Errors: C<NoValue> if the result or an intermediate value does not fit its integer type. A negative count also gives C<NoValue>.

Example:

    use Math::RiceMath::GraphInvariants qw(proper_colouring_count);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print proper_colouring_count($g, 2), "\n";

=head2 labeled_graph_count

Call: C<labeled_graph_count($n)>

Inputs: C<n>: an integer from 0 to 16.

Returns: A Math::BigInt object, at most the largest C<u128> value: Labeled simple graph count.

Errors: C<InvalidInput> (name C<n>) if C<n> is outside the range. C<NoValue> if a result or an intermediate value is outside the range of C<u128>.

Example:

    use Math::RiceMath::GraphInvariants qw(labeled_graph_count);

    print labeled_graph_count(10), "\n";

=head2 connected_labeled_graph_count

Call: C<connected_labeled_graph_count($n)>

Inputs: C<n>: an integer from 0 to 16.

Returns: A Math::BigInt object, at most the largest C<u128> value: Connected labeled graph count.

Errors: C<InvalidInput> (name C<n>) if C<n> is outside the range. C<NoValue> if a result or an intermediate value is outside the range of C<u128>.

Example:

    use Math::RiceMath::GraphInvariants qw(connected_labeled_graph_count);

    print connected_labeled_graph_count(10), "\n";

=head2 labeled_tree_count

Call: C<labeled_tree_count($n)>

Inputs: C<n>: an integer from 0 to 28.

Returns: A Math::BigInt object, at most the largest C<u128> value: Labeled tree count.

Errors: C<InvalidInput> (name C<n>) if C<n> is outside the range. C<NoValue> if a result or an intermediate value is outside the range of C<u128>.

Example:

    use Math::RiceMath::GraphInvariants qw(labeled_tree_count);

    print labeled_tree_count(10), "\n";

=head2 unlabeled_graph_count

Call: C<unlabeled_graph_count($n)>

Inputs: C<n>: an integer from 0 to 16.

Returns: A Math::BigInt object, at most the largest C<u128> value: Unlabeled simple graph count.

Errors: C<InvalidInput> (name C<n>) if C<n> is outside the range. C<NoValue> if a result or an intermediate value is outside the range of C<u128>.

Example:

    use Math::RiceMath::GraphInvariants qw(unlabeled_graph_count);

    print unlabeled_graph_count(10), "\n";

=head2 unlabeled_tree_count

Call: C<unlabeled_tree_count($n)>

Inputs: C<n>: an integer from 0 to 84.

Returns: A Math::BigInt object, at most the largest C<u128> value: Unlabeled unrooted tree count.

Errors: C<InvalidInput> (name C<n>) if C<n> is outside the range. C<NoValue> if a result or an intermediate value is outside the range of C<u128>.

Example:

    use Math::RiceMath::GraphInvariants qw(unlabeled_tree_count);

    print unlabeled_tree_count(10), "\n";

=head2 labeled_rooted_tree_count

Call: C<labeled_rooted_tree_count($n)>

Inputs: C<n>: an integer from 0 to 27.

Returns: A Math::BigInt object, at most the largest C<u128> value: Labeled rooted tree count.

Errors: C<InvalidInput> (name C<n>) if C<n> is outside the range. C<NoValue> if a result or an intermediate value is outside the range of C<u128>.

Example:

    use Math::RiceMath::GraphInvariants qw(labeled_rooted_tree_count);

    print labeled_rooted_tree_count(10), "\n";

=head2 labeled_forest_count

Call: C<labeled_forest_count($n)>

Inputs: C<n>: an integer from 0 to 28.

Returns: A Math::BigInt object, at most the largest C<u128> value: Labeled forest count.

Errors: C<InvalidInput> (name C<n>) if C<n> is outside the range. C<NoValue> if a result or an intermediate value is outside the range of C<u128>.

Example:

    use Math::RiceMath::GraphInvariants qw(labeled_forest_count);

    print labeled_forest_count(10), "\n";

=head2 unlabeled_rooted_tree_count

Call: C<unlabeled_rooted_tree_count($n)>

Inputs: C<n>: an integer from 0 to 84.

Returns: A Math::BigInt object, at most the largest C<u128> value: Unlabeled rooted tree count.

Errors: C<InvalidInput> (name C<n>) if C<n> is outside the range. C<NoValue> if a result or an intermediate value is outside the range of C<u128>.

Example:

    use Math::RiceMath::GraphInvariants qw(unlabeled_rooted_tree_count);

    print unlabeled_rooted_tree_count(10), "\n";

=head2 unlabeled_connected_graph_count

Call: C<unlabeled_connected_graph_count($n)>

Inputs: C<n>: an integer from 0 to 16.

Returns: A Math::BigInt object, at most the largest C<u128> value: Connected unlabeled graph count.

Errors: C<InvalidInput> (name C<n>) if C<n> is outside the range. C<NoValue> if a result or an intermediate value is outside the range of C<u128>.

Example:

    use Math::RiceMath::GraphInvariants qw(unlabeled_connected_graph_count);

    print unlabeled_connected_graph_count(10), "\n";

=head2 unlabeled_forest_count

Call: C<unlabeled_forest_count($n)>

Inputs: C<n>: an integer from 0 to 84.

Returns: A Math::BigInt object, at most the largest C<u128> value: Unlabeled forest count.

Errors: C<InvalidInput> (name C<n>) if C<n> is outside the range. C<NoValue> if a result or an intermediate value is outside the range of C<u128>.

Example:

    use Math::RiceMath::GraphInvariants qw(unlabeled_forest_count);

    print unlabeled_forest_count(10), "\n";

=head2 labeled_even_graph_count

Call: C<labeled_even_graph_count($n)>

Inputs: C<n>: an integer from 0 to 17.

Returns: A Math::BigInt object, at most the largest C<u128> value: Labeled graph count with all degrees even.

Errors: C<InvalidInput> (name C<n>) if C<n> is outside the range. C<NoValue> if a result or an intermediate value is outside the range of C<u128>.

Example:

    use Math::RiceMath::GraphInvariants qw(labeled_even_graph_count);

    print labeled_even_graph_count(10), "\n";

=head2 labeled_bicoloured_graph_count

Call: C<labeled_bicoloured_graph_count($n)>

Inputs: C<n>: an integer from 0 to 20.

Returns: A Math::BigInt object, at most the largest C<u128> value: Labeled graph count with a designated proper two-colouring.

Errors: C<InvalidInput> (name C<n>) if C<n> is outside the range. C<NoValue> if a result or an intermediate value is outside the range of C<u128>.

Example:

    use Math::RiceMath::GraphInvariants qw(labeled_bicoloured_graph_count);

    print labeled_bicoloured_graph_count(10), "\n";

=head2 independence_polynomial

Call: C<independence_polynomial($g)>

Inputs: C<g>: a Graph object.

Returns: An IntPoly that counts the independent sets by size.

Errors: C<NoValue> if a coefficient does not fit the signed 128-bit type.

Example:

    use Math::RiceMath::GraphInvariants qw(independence_polynomial);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print join( q{ }, @{ independence_polynomial($g)->coefficients } ), "\n";

=head2 clique_polynomial

Call: C<clique_polynomial($g)>

Inputs: C<g>: a Graph object.

Returns: An IntPoly that counts the cliques by size.

Errors: C<NoValue> if a coefficient does not fit the signed 128-bit type.

Example:

    use Math::RiceMath::GraphInvariants qw(clique_polynomial);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print join( q{ }, @{ clique_polynomial($g)->coefficients } ), "\n";

=head2 independence_number

Call: C<independence_number($g)>

Inputs: C<g>: a Graph object.

Returns: An integer: the size of the largest independent set.

Errors: C<NoValue> if the result or an intermediate value does not fit its integer type.

Example:

    use Math::RiceMath::GraphInvariants qw(independence_number);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print independence_number($g), "\n";

=head2 clique_number

Call: C<clique_number($g)>

Inputs: C<g>: a Graph object.

Returns: An integer: the size of the largest clique.

Errors: C<NoValue> if the result or an intermediate value does not fit its integer type.

Example:

    use Math::RiceMath::GraphInvariants qw(clique_number);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print clique_number($g), "\n";

=head2 domination_polynomial

Call: C<domination_polynomial($g)>

Inputs: C<g>: a Graph object with at most 24 vertices.

Returns: An IntPoly that counts the dominating sets by size.

Errors: C<InvalidInput> (name C<g>) if the graph has more than 24 vertices.

Example:

    use Math::RiceMath::GraphInvariants qw(domination_polynomial);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print join( q{ }, @{ domination_polynomial($g)->coefficients } ), "\n";

=head2 domination_number

Call: C<domination_number($g)>

Inputs: C<g>: a Graph object with at most 24 vertices.

Returns: An integer: the least size of a dominating set.

Errors: C<InvalidInput> (name C<g>) if the graph has more than 24 vertices.

Example:

    use Math::RiceMath::GraphInvariants qw(domination_number);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print domination_number($g), "\n";

=head2 independent_domination_number

Call: C<independent_domination_number($g)>

Inputs: C<g>: a Graph object.

Returns: An integer: the least size of a maximal independent set.

Errors: C<NoValue> if the result or an intermediate value does not fit its integer type.

Example:

    use Math::RiceMath::GraphInvariants qw(independent_domination_number);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print independent_domination_number($g), "\n";

=head2 vertex_cover_number

Call: C<vertex_cover_number($g)>

Inputs: C<g>: a Graph object.

Returns: An integer: the least size of a vertex cover.

Errors: C<NoValue> if the result or an intermediate value does not fit its integer type.

Example:

    use Math::RiceMath::GraphInvariants qw(vertex_cover_number);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print vertex_cover_number($g), "\n";

=head2 matching_polynomial

Call: C<matching_polynomial($g)>

Inputs: C<g>: a Graph object.

Returns: An IntPoly: the coefficient of x^(n-2k) is (-1)^k times the number of matchings of size k.

Errors: C<NoValue> if a coefficient does not fit the signed 128-bit type.

Example:

    use Math::RiceMath::GraphInvariants qw(matching_polynomial);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print join( q{ }, @{ matching_polynomial($g)->coefficients } ), "\n";

=head2 perfect_matching_count

Call: C<perfect_matching_count($g)>

Inputs: C<g>: a Graph object.

Returns: An exact count of the perfect matchings.

Errors: C<NoValue> if the result or an intermediate value does not fit its integer type.

Example:

    use Math::RiceMath::GraphInvariants qw(perfect_matching_count);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print perfect_matching_count($g), "\n";

=head2 matching_number

Call: C<matching_number($g)>

Inputs: C<g>: a Graph object.

Returns: An integer: the size of a maximum matching.

Errors: C<NoValue> if the result or an intermediate value does not fit its integer type.

Example:

    use Math::RiceMath::GraphInvariants qw(matching_number);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print matching_number($g), "\n";

=head2 maximum_matching

Call: C<maximum_matching($g, \@out)>

Inputs: C<g>: a Graph object. C<out>: an array reference with at least floor(n/2) slots.

Returns: An integer: the number of pairs. The function writes the pairs as C<[u, v]> and keeps later slots.

Errors: C<InvalidInput> (name C<out>) if C<out> is too short. The check comes before any write.

Example:

    use Math::RiceMath::GraphInvariants qw(maximum_matching);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    my @out = (0) x 2;
    my $pairs = maximum_matching($g, \@out);
    print "$pairs pairs\n";

=head2 hosoya_index

Call: C<hosoya_index($g)>

Inputs: C<g>: a Graph object.

Returns: An exact count of all matchings, with the empty matching.

Errors: C<NoValue> if the result or an intermediate value does not fit its integer type.

Example:

    use Math::RiceMath::GraphInvariants qw(hosoya_index);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print hosoya_index($g), "\n";

=head2 edge_cover_number

Call: C<edge_cover_number($g)>

Inputs: C<g>: a Graph object with no isolated vertex.

Returns: An integer: the least size of an edge cover (n minus the matching number).

Errors: C<NoValue> if the graph has an isolated vertex.

Example:

    use Math::RiceMath::GraphInvariants qw(edge_cover_number);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print edge_cover_number($g), "\n";

=head2 component_count

Call: C<component_count($g)>

Inputs: C<g>: a Graph object.

Returns: An integer: the number of connected components.

Errors: None for a valid graph.

Example:

    use Math::RiceMath::GraphInvariants qw(component_count);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print component_count($g), "\n";

=head2 diameter

Call: C<diameter($g)>

Inputs: C<g>: a nonempty, connected Graph object.

Returns: An integer. The largest eccentricity. Distances count edges.

Errors: C<NoValue> if the graph has no vertices or is not connected.

Example:

    use Math::RiceMath::GraphInvariants qw(diameter);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print diameter($g), "\n";

=head2 radius

Call: C<radius($g)>

Inputs: C<g>: a nonempty, connected Graph object.

Returns: An integer. The smallest eccentricity. Distances count edges.

Errors: C<NoValue> if the graph has no vertices or is not connected.

Example:

    use Math::RiceMath::GraphInvariants qw(radius);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print radius($g), "\n";

=head2 wiener_index

Call: C<wiener_index($g)>

Inputs: C<g>: a nonempty, connected Graph object.

Returns: An integer. The sum of the distances of all unordered pairs. Distances count edges.

Errors: C<NoValue> if the graph has no vertices or is not connected.

Example:

    use Math::RiceMath::GraphInvariants qw(wiener_index);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print wiener_index($g), "\n";

=head2 hyper_wiener_index

Call: C<hyper_wiener_index($g)>

Inputs: C<g>: a nonempty, connected Graph object.

Returns: An integer. The sum of (d*d+d)/2 over the unordered pairs. Distances count edges.

Errors: C<NoValue> if the graph has no vertices or is not connected.

Example:

    use Math::RiceMath::GraphInvariants qw(hyper_wiener_index);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print hyper_wiener_index($g), "\n";

=head2 degree_distance

Call: C<degree_distance($g)>

Inputs: C<g>: a nonempty, connected Graph object.

Returns: An integer. The sum of (deg(u)+deg(v))*d over the unordered pairs. Distances count edges.

Errors: C<NoValue> if the graph has no vertices or is not connected.

Example:

    use Math::RiceMath::GraphInvariants qw(degree_distance);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print degree_distance($g), "\n";

=head2 gutman_index

Call: C<gutman_index($g)>

Inputs: C<g>: a nonempty, connected Graph object.

Returns: An integer. The sum of deg(u)*deg(v)*d over the unordered pairs. Distances count edges.

Errors: C<NoValue> if the graph has no vertices or is not connected.

Example:

    use Math::RiceMath::GraphInvariants qw(gutman_index);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print gutman_index($g), "\n";

=head2 girth

Call: C<girth($g)>

Inputs: C<g>: a Graph object that has a cycle.

Returns: An integer: the length of the shortest cycle.

Errors: C<NoValue> if the graph has no cycle.

Example:

    use Math::RiceMath::GraphInvariants qw(girth);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print girth($g), "\n";

=head2 odd_girth

Call: C<odd_girth($g)>

Inputs: C<g>: a Graph object that has an odd cycle.

Returns: An integer: the length of the shortest odd cycle.

Errors: C<NoValue> if the graph has no odd cycle.

Example:

    use Math::RiceMath::GraphInvariants qw(odd_girth);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print odd_girth($g), "\n";

=head2 triangle_count

Call: C<triangle_count($g)>

Inputs: C<g>: a Graph object.

Returns: An integer: the number of unordered triangles.

Errors: None for a valid graph.

Example:

    use Math::RiceMath::GraphInvariants qw(triangle_count);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print triangle_count($g), "\n";

=head2 eccentricity

Call: C<eccentricity($g, $v)>

Inputs: C<g>: a Graph object. C<v>: a zero-based vertex.

Returns: An integer: the greatest distance from C<v>.

Errors: C<InvalidInput> (name C<v>) if C<v> is not a vertex. C<NoValue> if the graph is not connected.

Example:

    use Math::RiceMath::GraphInvariants qw(eccentricity);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print eccentricity($g, 0), "\n";

=head2 center

Call: C<center($g)>

Inputs: C<g>: a nonempty, connected Graph object.

Returns: A bitset (bit v is vertex v) of the vertices with the least eccentricity.

Errors: C<NoValue> if the graph has no vertices or is not connected.

Example:

    use Math::RiceMath::GraphInvariants qw(center);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print center($g), "\n";

=head2 periphery

Call: C<periphery($g)>

Inputs: C<g>: a nonempty, connected Graph object.

Returns: A bitset of the vertices with the greatest eccentricity.

Errors: C<NoValue> if the graph has no vertices or is not connected.

Example:

    use Math::RiceMath::GraphInvariants qw(periphery);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print periphery($g), "\n";

=head2 is_bipartite

Call: C<is_bipartite($g)>

Inputs: C<g>: a Graph object.

Returns: A boolean: true when the graph has no odd cycle.

Errors: None for a valid graph.

Example:

    use Math::RiceMath::GraphInvariants qw(is_bipartite);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print is_bipartite($g), "\n";

=head2 adjacency_spectrum

Call: C<adjacency_spectrum($g, \@out)>

Inputs: C<g>: a Graph object (1 to 32 vertices). C<out>: an array reference with at least as many slots as vertices.

Returns: An integer: the number of values written, which equals the vertex count. The function writes the eigenvalues of A in ascending order as double-precision numbers. It keeps later slots.

Errors: C<InvalidInput> if C<out> has fewer slots than the graph has vertices. C<NoValue> if the method does not settle in 64 sweeps.

Example:

    use Math::RiceMath::GraphInvariants qw(adjacency_spectrum);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    my @out = (0) x $g->order;
    my $count = adjacency_spectrum($g, \@out);
    print "$count values: ", join( q{ }, map { sprintf '%.4f', $_ } @out ), "\n";

=head2 laplacian_spectrum

Call: C<laplacian_spectrum($g, \@out)>

Inputs: C<g>: a Graph object (1 to 32 vertices). C<out>: an array reference with at least as many slots as vertices.

Returns: An integer: the number of values written, which equals the vertex count. The function writes the eigenvalues of D-A in ascending order as double-precision numbers. It keeps later slots.

Errors: C<InvalidInput> if C<out> has fewer slots than the graph has vertices. C<NoValue> if the method does not settle in 64 sweeps.

Example:

    use Math::RiceMath::GraphInvariants qw(laplacian_spectrum);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    my @out = (0) x $g->order;
    my $count = laplacian_spectrum($g, \@out);
    print "$count values: ", join( q{ }, map { sprintf '%.4f', $_ } @out ), "\n";

=head2 signless_laplacian_spectrum

Call: C<signless_laplacian_spectrum($g, \@out)>

Inputs: C<g>: a Graph object (1 to 32 vertices). C<out>: an array reference with at least as many slots as vertices.

Returns: An integer: the number of values written, which equals the vertex count. The function writes the eigenvalues of D+A in ascending order as double-precision numbers. It keeps later slots.

Errors: C<InvalidInput> if C<out> has fewer slots than the graph has vertices. C<NoValue> if the method does not settle in 64 sweeps.

Example:

    use Math::RiceMath::GraphInvariants qw(signless_laplacian_spectrum);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    my @out = (0) x $g->order;
    my $count = signless_laplacian_spectrum($g, \@out);
    print "$count values: ", join( q{ }, map { sprintf '%.4f', $_ } @out ), "\n";

=head2 normalized_laplacian_spectrum

Call: C<normalized_laplacian_spectrum($g, \@out)>

Inputs: C<g>: a Graph object (1 to 32 vertices). C<out>: an array reference with at least as many slots as vertices.

Returns: An integer: the number of values written, which equals the vertex count. The function writes the eigenvalues of I-D^(-1/2) A D^(-1/2) (a zero diagonal entry for an isolated vertex) in ascending order as double-precision numbers. It keeps later slots.

Errors: C<InvalidInput> if C<out> has fewer slots than the graph has vertices. C<NoValue> if the method does not settle in 64 sweeps.

Example:

    use Math::RiceMath::GraphInvariants qw(normalized_laplacian_spectrum);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    my @out = (0) x $g->order;
    my $count = normalized_laplacian_spectrum($g, \@out);
    print "$count values: ", join( q{ }, map { sprintf '%.4f', $_ } @out ), "\n";

=head2 spanning_tree_count

Call: C<spanning_tree_count($g)>

Inputs: C<g>: a Graph object.

Returns: An exact count (a Math::BigInt object when large). It is 0 for the empty graph and for a disconnected graph.

Errors: C<NoValue> if the count is above the C<u128> range.

Example:

    use Math::RiceMath::GraphInvariants qw(spanning_tree_count);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print spanning_tree_count($g), "\n";

=head2 tutte_polynomial

Call: C<tutte_polynomial($g)>

Inputs: C<g>: a Graph object with at most 24 edges.

Returns: A TuttePoly object.

Errors: C<InvalidInput> (name C<g>) if the graph has more than 24 edges. C<NoValue> on overflow.

Example:

    use Math::RiceMath::GraphInvariants qw(tutte_polynomial);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    my $t = tutte_polynomial($g);
    print $t->x_degree, q{ }, $t->y_degree, "\n";

=head2 flow_polynomial

Call: C<flow_polynomial($g)>

Inputs: C<g>: a Graph object with at most 24 edges.

Returns: An IntPoly: the nowhere-zero flow polynomial.

Errors: C<InvalidInput> (name C<g>) if the graph has more than 24 edges. C<NoValue> on overflow.

Example:

    use Math::RiceMath::GraphInvariants qw(flow_polynomial);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print join( q{ }, @{ flow_polynomial($g)->coefficients } ), "\n";

=head2 reliability_polynomial

Call: C<reliability_polynomial($g)>

Inputs: C<g>: a Graph object with at most 24 edges.

Returns: An IntPoly: the all-terminal reliability in the edge survival probability.

Errors: C<InvalidInput> (name C<g>) if the graph has more than 24 edges. C<NoValue> on overflow.

Example:

    use Math::RiceMath::GraphInvariants qw(reliability_polynomial);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
    print join( q{ }, @{ reliability_polynomial($g)->coefficients } ), "\n";

=head1 ERRORS

A failed call throws an object. Catch it with C<eval>, and read C<$@> at
once. Test the class with C<ref> and C<isa>. The object turns into its
message text when you print it. The base class is
L<Math::RiceMath::GraphInvariants::Error>. It has the methods C<kind>,
C<message> and C<throw>.

=over 4

=item C<Math::RiceMath::GraphInvariants::Error::InvalidInput>

Fields: C<kind> (C<InvalidInput>), C<message>, C<name> and C<reason>. The
module throws it when an argument is wrong: a bad size, a loop, a repeated
edge, a vertex out of range, or an output array that is too short.

=item C<Math::RiceMath::GraphInvariants::Error::NoValue>

Fields: C<kind> (C<NoValue>), C<message> and C<reason>. The module throws
it when the answer does not exist or does not fit: a missing distance or
cycle, an integer overflow, or a spectrum run that does not settle in 64
sweeps. The class method C<overflow> throws it for an integer that does not
fit.

=back

Example:

    use Math::RiceMath::GraphInvariants qw(diameter);
    use Math::RiceMath::GraphInvariants::Graph ();

    my $ok = eval { diameter( Math::RiceMath::GraphInvariants::Graph->empty(0) ); 1 };
    if ( !$ok ) {
        my $error = $@;
        if ( ref $error && $error->isa('Math::RiceMath::GraphInvariants::Error::NoValue') ) {
            print 'No value: ', $error->reason, "\n";
        }
    }

=head1 NUMBER TYPES AND ACCURACY

Exact counts are Perl scalars, or Math::BigInt objects when the number is
large. Print them with C<"$value"> or C<%s> to keep all digits. Do not turn
them into floats.

An IntPoly has signed 128-bit coefficients. A TuttePoly has coefficients up
to 64 bits. The C<coefficients> method returns decimal strings. The module
keeps the integer limits of the reference code and throws C<NoValue> on
overflow. It does not wrap.

Spectra are Perl floating-point numbers (double precision). Perl has no
single-precision mode. Spectra use Perl floating-point arithmetic. Compare
spectra with a bound, not with C<==>. In the tests, the largest error was
5.201 in units of machine epsilon times the size of the matrix values. The
test limit is 64 of these units.

Exact results are equal to the reference values from other tools.

=head1 SEE ALSO

L<Math::RiceMath>,
L<Math::RiceMath::GraphInvariants::Graph>,
L<Math::RiceMath::GraphInvariants::Error>,
L<Math::RiceMath::GraphInvariants::Poly>,
L<Math::RiceMath::GraphInvariants::Charpoly>,
L<Math::RiceMath::GraphInvariants::Chromatic>,
L<Math::RiceMath::GraphInvariants::Families>,
L<Math::RiceMath::GraphInvariants::Independence>,
L<Math::RiceMath::GraphInvariants::Matching>,
L<Math::RiceMath::GraphInvariants::Metric>,
L<Math::RiceMath::GraphInvariants::Spectrum>,
L<Math::RiceMath::GraphInvariants::Trees>,
L<Math::RiceMath::GraphInvariants::Tutte>.

Full documentation: L<https://github.com/ricemath/ricemath-graph-invariants/blob/HEAD/docs/perl.md>.

Project home: L<https://ricemath.com/>.

=head1 SUPPORT

To report a fault or ask a question, use the issues page:
L<https://github.com/ricemath/ricemath-graph-invariants/issues>.

The documentation is also at
L<https://metacpan.org/pod/Math::RiceMath::GraphInvariants>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) Kevin J. Rice. See L<https://justanyone.com>.

This software is available under MIT OR Apache-2.0.

=cut
