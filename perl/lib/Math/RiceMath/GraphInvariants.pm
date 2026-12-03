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
use Math::RiceMath::GraphInvariants::Chromatic ();
use Math::RiceMath::GraphInvariants::Families  ();
our @EXPORT_OK = (
    @Math::RiceMath::GraphInvariants::Charpoly::EXPORT_OK,
    @Math::RiceMath::GraphInvariants::Chromatic::EXPORT_OK,
    @Math::RiceMath::GraphInvariants::Families::EXPORT_OK,
);

# Re-export the functions of the loaded modules from this package.
for my $name (@EXPORT_OK) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict)
    for my $module (qw(Charpoly Chromatic Families)) {
        my $code = "Math::RiceMath::GraphInvariants::${module}"->can($name) or next;
        *{$name} = $code;
        last;
    }
}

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
