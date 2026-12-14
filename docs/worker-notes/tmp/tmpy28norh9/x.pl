use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(girth);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print girth($g), "\n";
