use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(perfect_matching_count);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print perfect_matching_count($g), "\n";
