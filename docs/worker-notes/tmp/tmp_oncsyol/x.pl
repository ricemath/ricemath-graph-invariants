use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(normalized_laplacian_spectrum);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->complete(3);
my @out = (0) x $g->order;
my $count = normalized_laplacian_spectrum( $g, \@out );
printf "%d values, the largest is %.4f\n", $count, $out[-1];
