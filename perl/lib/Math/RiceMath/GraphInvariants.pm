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
our @EXPORT_OK = qw(
    characteristic_polynomial laplacian_characteristic_polynomial
    signless_laplacian_characteristic_polynomial distance_characteristic_polynomial
    seidel_characteristic_polynomial walk_count closed_walk_count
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
The seven optional function exports are documented in
L<Math::RiceMath::GraphInvariants::Charpoly>: C<characteristic_polynomial>,
C<laplacian_characteristic_polynomial>, C<signless_laplacian_characteristic_polynomial>,
C<distance_characteristic_polynomial>, C<seidel_characteristic_polynomial>,
C<walk_count> and C<closed_walk_count>.

=head1 LICENSE

Copyright Kevin J. Rice.

This software is available under MIT OR Apache-2.0.

=cut
