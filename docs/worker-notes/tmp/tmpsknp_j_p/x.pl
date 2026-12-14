use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(clique_number);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->complete(4);
print clique_number($g), "\n";
