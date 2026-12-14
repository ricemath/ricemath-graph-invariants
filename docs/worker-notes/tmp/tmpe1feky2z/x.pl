use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(clique_polynomial);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->complete(3);
print join( q{ }, @{ clique_polynomial($g)->coefficients } ), "\n";
