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

Math::RiceMath::GraphInvariants - Pure-Perl graph invariants

=head1 SYNOPSIS

    use Math::RiceMath::GraphInvariants ();

=head1 DESCRIPTION

A pure-Perl port of RiceMath graph invariants, with no runtime dependency
outside the Perl core. It loads L<Math::RiceMath::GraphInvariants::Error> (the
error classes) and L<Math::RiceMath::GraphInvariants::Graph> (the graph type).
L<Math::RiceMath::GraphInvariants::Poly> supplies IntPoly and TuttePoly.
The characteristic polynomial exports and their contracts are documented in
L<Math::RiceMath::GraphInvariants::Charpoly>.
L<Math::RiceMath::GraphInvariants::Independence> and L<Math::RiceMath::GraphInvariants::Matching>
add the independence, domination and matching functions.

L<Math::RiceMath::GraphInvariants::Metric> documents distance and cycle exports;
L<Math::RiceMath::GraphInvariants::Spectrum> documents the four spectrum exports.

C<spanning_tree_count(g)> counts spanning trees exactly; see
L<Math::RiceMath::GraphInvariants::Trees>.
C<tutte_polynomial(g)> returns the bivariate TuttePoly,
C<flow_polynomial(g)> the nowhere-zero flow IntPoly, and
C<reliability_polynomial(g)> the all-terminal reliability IntPoly; see
L<Math::RiceMath::GraphInvariants::Tutte> for limits and errors.

=head1 LICENSE

Copyright Kevin J. Rice.

This software is available under MIT OR Apache-2.0.

=cut
