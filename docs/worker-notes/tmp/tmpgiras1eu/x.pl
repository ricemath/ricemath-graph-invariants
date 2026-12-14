use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(spanning_tree_count);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print spanning_tree_count($g), "\n";
