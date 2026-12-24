package main;

use strict;
use warnings;
use Test2::V0;
use Carp                  qw(croak);
use FindBin               qw($Bin);
use File::Spec            ();
use Math::RiceMath::Steam qw(state_pt region1 saturation_pressure viscosity b23_pressure);

my $root = File::Spec->rel2abs("$Bin/../..");
plan( skip_all => 'repository checkout required' ) if !-d "$root/tests/data";

# Given plain numbers, when a function runs, then the result is the plain result.
my $plain = state_pt( 10, 500 );
is( ref $plain, 'HASH', 'plain state is a hash' );
ok( !exists $plain->{unavailable}, 'plain state has no uncertain keys' );

# Given records mixed with plain numbers, when a function runs, then value has the bits of the plain call.
my $r = state_pt( { value => 10, std_dev => 0.1 }, 500 );
is( $r->{h}{value}, $plain->{h}, 'record input: value equals the plain value' );
my $g = $r->{h}{gradient};
my $v = ( $g->[0] * 0.1 )**2;
ok( abs( $r->{h}{std_dev}**2 - $v ) <= 1e-12 * $v,
    'variance agrees with the identity-correlation formula'
);
is( state_pt( 10, 500 )->{h}, $plain->{h}, 'plain call unchanged after an uncertain call' );

# Given all inputs exact, when a function runs, then std_dev is 0.
my $exact = saturation_pressure( { value => 373.15, std_dev => 0 } );
is( $exact->{std_dev}, 0,                           'std_dev 0 is exact' );
is( $exact->{value},   saturation_pressure(373.15), 'scalar record value equals the plain value' );

# Given the reference rows, when the uncertain calls run, then value and gradient agree.
open my $fh, '<', "$root/tests/data/uncertain_reference.tsv" or croak "reference: $!";
my @lines = <$fh>;
close $fh or croak "reference: $!";
my %covered = map { $_ => 1 } qw(state_pt region1 region2 region3 viscosity saturation_pressure);
my $checked = 0;
for my $line (@lines) {
    chomp $line;
    next if $line =~ /\A\#/xms || !length $line;
    my ( $name, $inputs, $index, $value, @grad ) = split /\t/xms, $line;
    next if !$covered{$name};
    my @in  = map { { value => $_, std_dev => 0.001 } } split /,/xms, $inputs;
    my $res = Math::RiceMath::Steam->can($name)->(@in);
    my $rec
        = exists $res->{gradient} ? $res : $res->{ $Math::RiceMath::Steam::FFI::FIELDS[$index] };
    ok( abs( $rec->{value} - $value ) <= 1e-9 * abs($value) + 1e-12, "$name $inputs value $index" );

    for my $k ( 0 .. $#grad ) {
        ok( abs( $rec->{gradient}[$k] - $grad[$k] ) <= 1e-6 * abs( $grad[$k] ) + 1e-9,
            "$name $inputs gradient $index $k" );
    }
    $checked++;
}
ok( $checked > 0, 'reference rows read' );

# Given a bad std_dev, an Uncertain object or a nominal value out of range, when a function runs, then it dies.
for my $bad ( -1, 9**9**9, 'nan' + 0 ) {
    like( dies { saturation_pressure( { value => 400, std_dev => $bad } ) },
        qr/std_dev/xms, "bad std_dev $bad names std_dev" );
}
my $object = bless { value => 400, std_dev => 1 }, 'RiceMath::Uncertain';
like(
    dies { saturation_pressure($object) },
    qr/Uncertain.*correlations/xms,
    'Uncertain object gives a clear error'
);
ok( dies { b23_pressure( { value => 10, std_dev => 0.1 } ) },
    'nominal value out of range dies as in the plain call'
);

# Given a nominal value within 2 standard deviations of a limit, when a function runs, then carp names the input.
my @warnings;
{
    local $SIG{__WARN__} = sub { push @warnings, @_ };
    my $near = b23_pressure( { value => 623.2, std_dev => 0.1 } );
    ok( defined $near->{value}, 'near_limit returns the full result' );
}
like( "@warnings", qr/near_limit.*'t'/xms, 'carp names the input' );

done_testing;

1;
