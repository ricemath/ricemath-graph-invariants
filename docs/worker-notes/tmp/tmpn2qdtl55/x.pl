use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(chromatic_polynomial);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print join( q{ }, @{ chromatic_polynomial($g)->coefficients } ), "\n";
