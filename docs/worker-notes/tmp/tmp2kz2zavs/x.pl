use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(independence_number);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print independence_number($g), "\n";
