use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(radius);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->path(4);
print radius($g), "\n";
