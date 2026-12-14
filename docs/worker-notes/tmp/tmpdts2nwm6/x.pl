use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(laplacian_characteristic_polynomial);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->complete(3);
print join( q{ }, @{ laplacian_characteristic_polynomial($g)->coefficients } ), "\n";
