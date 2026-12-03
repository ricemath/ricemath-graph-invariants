package Math::RiceMath::GraphInvariants::Poly;
use strict;
use warnings;
use Math::BigInt;
use Math::RiceMath::GraphInvariants::Error ();
## no critic (Modules::ProhibitMultiplePackages) -- result classes share the Rust poly module
my $MAX  = Math::BigInt->new(2)->bpow(127)->bdec;
my $MIN  = Math::BigInt->new(2)->bpow(127)->bneg;
my $U128 = Math::BigInt->new(2)->bpow(128)->bdec;
my $U64  = Math::BigInt->new(2)->bpow(64)->bdec;

sub checked {
    my ( $v, $kind ) = @_;
    my $lo = $kind  ? 0    : $MIN;
    my $hi = !$kind ? $MAX : $kind == 64 ? $U64 : $U128;
    Math::RiceMath::GraphInvariants::Error::NoValue->overflow if $v < $lo || $v > $hi;
    return $v->numify if ref $v && $v >= -( 2**60 ) && $v <= 2**60;
    return $v;
}

sub add {
    my ( $a, $b, $kind ) = @_;
    if ( !ref $a && !ref $b && abs($a) <= 2**60 && abs($b) <= 2**60 ) {
        use integer;
        return $a + $b;
    }
    return checked( Math::BigInt->new("$a")->badd($b), $kind );
}

sub mul {
    my ( $a, $b ) = @_;
    return 0 if !$a || !$b;
    if ( !ref $a && !ref $b && abs($a) <= 2**30 && abs($b) <= 2**30 ) {
        use integer;
        return $a * $b;
    }
    return checked( Math::BigInt->new("$a")->bmul($b), 0 );
}

sub invalid {
    my ($reason) = @_;
    return Math::RiceMath::GraphInvariants::Error::InvalidInput->throw( name => 'c', reason => $reason );
}

package Math::RiceMath::GraphInvariants::IntPoly;

sub new {
    my ( $class, %field ) = @_;
    return $class->from_coefficients( $field{coeffs} // [] );
}

sub from_coefficients {
    my ( $class, $c ) = @_;
    Math::RiceMath::GraphInvariants::Poly::invalid('has more than MAX_VERTICES + 1 values')
        if @{$c} > 33;
    my @v = map { Math::RiceMath::GraphInvariants::Poly::checked( Math::BigInt->new("$_"), 0 ) }
        @{$c};
    pop @v while @v > 1 && !$v[-1];
    @v = (0) if !@v;
    return bless { coeffs => \@v, len => scalar @v }, $class;
}

sub coefficients {
    my ($self) = @_;
    return [ map { ref $_ ? $_->copy : $_ } @{ $self->{coeffs} } ];
}

sub coefficient {
    my ( $self, $k ) = @_;
    return 0 if $k < 0 || $k >= $self->{len};
    my $v = $self->{coeffs}[$k];
    return ref $v ? $v->copy : $v;
}
sub degree { my ($self) = @_; return $self->{len} - 1; }

sub evaluate {
    my ( $self, $x ) = @_;
    my $acc = 0;
    for my $c ( reverse @{ $self->{coeffs} } ) {
        $acc
            = Math::RiceMath::GraphInvariants::Poly::add(
            Math::RiceMath::GraphInvariants::Poly::mul( $acc, $x ),
            $c, 0 );
    }
    return $acc;
}

package Math::RiceMath::GraphInvariants::TuttePoly;

sub new {
    my ( $class, %field ) = @_;
    return $class->from_coefficients( $field{dx} // 0, $field{dy} // 0, $field{coeffs} // [0] );
}

sub from_coefficients {
    my ( $class, $dx, $dy, $c ) = @_;
    Math::RiceMath::GraphInvariants::Poly::invalid('does not match the degrees')
        if $dx < 0 || $dy < 0 || $dx > 24 || $dy > 24 || @{$c} != ( $dx + 1 ) * ( $dy + 1 );
    my $self = bless { coeffs => [], dx => 0, dy => 0 }, $class;
    for my $i ( 0 .. $dx ) {
        for my $j ( 0 .. $dy ) { $self->add( $i, $j, $c->[ $i * ( $dy + 1 ) + $j ] ); }
    }
    return $self;
}

sub add {
    my ( $self, $i, $j, $v ) = @_;
    Math::RiceMath::GraphInvariants::Error::NoValue->overflow
        if $i < 0 || $j < 0 || $i > 24 || $j > 24;
    my $b   = Math::RiceMath::GraphInvariants::Poly::checked( Math::BigInt->new("$v"), 64 );
    my $sum = Math::RiceMath::GraphInvariants::Poly::add( $self->{coeffs}[$i][$j] // 0, $b, 64 );
    $self->{coeffs}[$i][$j] = $sum;
    if ($sum) {
        $self->{dx} = $i if $i > $self->{dx};
        $self->{dy} = $j if $j > $self->{dy};
    }
    return;
}

sub coefficient {
    my ( $self, $i, $j ) = @_;
    return 0 if $i < 0 || $j < 0 || $i > $self->{dx} || $j > $self->{dy};
    my $v = $self->{coeffs}[$i][$j] // 0;
    return ref $v ? $v->copy : $v;
}
sub x_degree { my ($self) = @_; return $self->{dx}; }
sub y_degree { my ($self) = @_; return $self->{dy}; }

sub evaluate {
    my ( $self, $x, $y ) = @_;
    my $acc = 0;
    for my $i ( reverse 0 .. $self->{dx} ) {
        my $row = 0;
        for my $j ( reverse 0 .. $self->{dy} ) {
            $row
                = Math::RiceMath::GraphInvariants::Poly::add(
                Math::RiceMath::GraphInvariants::Poly::mul( $row, $y ),
                $self->coefficient( $i, $j ), 0 );
        }
        $acc
            = Math::RiceMath::GraphInvariants::Poly::add(
            Math::RiceMath::GraphInvariants::Poly::mul( $acc, $x ),
            $row, 0 );
    }
    return $acc;
}
1;
__END__
=head1 NAME

Math::RiceMath::GraphInvariants::Poly - Exact polynomial result classes

=head1 DESCRIPTION

C<Math::RiceMath::GraphInvariants::IntPoly> stores ascending i128 C<coeffs>
and C<len>. C<new(coeffs =E<gt> ARRAY)> and C<from_coefficients(ARRAY)> trim
trailing zeros. C<coefficients> returns a copy; C<coefficient(k)> returns
zero outside the degree. C<degree> and C<evaluate(x)> read the result.

C<Math::RiceMath::GraphInvariants::TuttePoly> stores u64 C<coeffs>, C<dx>, C<dy>.
C<new(dx =E<gt> DX, dy =E<gt> DY, coeffs =E<gt> ARRAY)> and
C<from_coefficients(dx, dy, ARRAY)> accept row-major coefficients, y fastest.
C<coefficient(i,j)>, C<x_degree>, C<y_degree> and C<evaluate(x,y)> read it;
C<add(i,j,v)> checks u64 addition. Degrees are at most 24 (IntPoly: 32).
Empty constructors produce zero. Both evaluations use checked i128 Horner
steps and throw NoValue on intermediate overflow. Bad shapes throw
InvalidInput named C<c>. Core Math::BigInt preserves every integer digit.

=cut
