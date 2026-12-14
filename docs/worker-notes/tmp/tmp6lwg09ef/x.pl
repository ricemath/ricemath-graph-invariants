use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(characteristic_polynomial);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print join( q{ }, @{ characteristic_polynomial($g)->coefficients } ), "\n";
