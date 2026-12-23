package main;

use strict;
use warnings;
use Test2::V0;
use Carp                  qw(croak);
use FindBin               qw($Bin);
use File::Spec            ();
use Math::RiceMath::Steam qw(thermal_conductivity_rho_t region2_metastable dielectric_constant
    refractive_index refractive_index_f32);

my $root = File::Spec->rel2abs("$Bin/../..");
plan( skip_all => 'repository checkout required' ) if !-d "$root/tests/data";
my $eps = 2.220446049250313e-16;

sub rows {
    my ($name) = @_;
    open my $fh, '<', "$root/tests/data/$name" or croak "$name: $!";
    my @lines = <$fh>;
    chomp @lines;
    @lines = grep { length && !/\A\#/xms } @lines;
    close $fh or croak "$name: $!";
    shift @lines;
    return map { [ split /\t/xms ] } @lines;
}

# Given the generator rows, when each function runs, then it is within the bound of the row.
my $n = 0;
for my $f ( rows('conductivity_critical.tsv') ) {
    next if $f->[0] ne 'thermal_conductivity_rho_t' || $f->[3] ne q{-};
    my $got = thermal_conductivity_rho_t( $f->[1], $f->[2] );
    ok( abs( $got - $f->[4] ) <= $f->[5] * abs $f->[4], "conductivity $f->[1] $f->[2]" );
    $n++;
}
ok( $n > 0, 'conductivity rows read' );
$n = 0;
for my $f ( rows('region2_metastable.tsv') ) {
    next if $f->[3] ne q{-};
    my ( undef, $field ) = split /[.]/xms, $f->[0];
    my $got = region2_metastable( $f->[1], $f->[2] )->{$field};
    ok( abs( $got - $f->[4] ) <= $f->[6] * $eps * $f->[5], "metastable $f->[0] $f->[1] $f->[2]" );
    $n++;
}
ok( $n > 0, 'metastable rows read' );

# Given Table 4 of the release (read from tests/dielectric.rs), when called, then within 3e-5.
open my $fh, '<', "$root/tests/dielectric.rs" or croak "dielectric.rs: $!";
my $text = do { local $/ = undef; <$fh> };
close $fh or croak "dielectric.rs: $!";
my ($block) = $text =~ /const \s TABLE4 .*? = \s* \[ (.*?) \]; /xms;
my @table = map {
    [ map {s/_//xmsgr} @{$_} ]
    }
    map { [/([\d._]+)/xmsg] } $block =~ /\( ([^)]*) \)/xmsg;
is( scalar @table, 10, 'ten rows in Table 4' );

for my $r (@table) {
    ok( abs( dielectric_constant( $r->[0], $r->[1] * 18.015268 ) - $r->[2] ) <= 3e-5,
        "dielectric $r->[0] $r->[1]" );
}

# Given a vacuum and a single precision call, then the index is 1 and the twin is close.
ok( abs( refractive_index( 300, 0, 0.589 ) - 1 ) < 1e-15, 'vacuum' );
ok( abs( refractive_index_f32( 300, 997, 0.589 ) - refractive_index( 300, 997, 0.589 ) ) < 1e-5,
    'f32 twin' );

# Given an invalid input, when called, then the Perl error is thrown.
ok( dies { refractive_index( 300, 1000, 0.1 ) },    'wavelength out of range' );
ok( dies { thermal_conductivity_rho_t( -1, 300 ) }, 'negative density' );
ok( dies { dielectric_constant( 100, 1000 ) },      'temperature out of range' );
ok( dies { region2_metastable( 1, 'nan' ) },        'NaN temperature' );
like( dies { refractive_index( 300, 1000, 0.1 ) }, qr/wavelength/xms, 'error names the argument' );

done_testing;

1;
