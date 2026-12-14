use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(triangle_count);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->complete(4);
print triangle_count($g), "\n";
