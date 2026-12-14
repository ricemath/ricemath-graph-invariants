use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(chromatic_number);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print chromatic_number($g), "\n";
