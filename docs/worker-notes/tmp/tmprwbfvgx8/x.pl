use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(component_count);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->from_edges(4, [[0,1],[2,3]]);
print component_count($g), "\n";
