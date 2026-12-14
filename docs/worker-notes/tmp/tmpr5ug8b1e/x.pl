use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(diameter);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->path(4);
print diameter($g), "\n";
