package Math::RiceMath::GraphInvariants;

use strict;
use warnings;

use Exporter qw(import);

use Math::RiceMath::GraphInvariants::Error ();
use Math::RiceMath::GraphInvariants::Graph ();

our $VERSION = '0.1.0';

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
our @EXPORT_OK = (
    @Math::RiceMath::GraphInvariants::Charpoly::EXPORT_OK,
    @Math::RiceMath::GraphInvariants::Chromatic::EXPORT_OK,
    @Math::RiceMath::GraphInvariants::Families::EXPORT_OK,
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
The seven optional exports and their contracts are documented in
L<Math::RiceMath::GraphInvariants::Charpoly>.

=head1 LICENSE

Copyright Kevin J. Rice.

This software is available under MIT OR Apache-2.0.

=cut
