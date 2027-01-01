package main;

use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Steam qw(call_batch call_batch_stats function_id function_shape
    function_count stats_merge summary_merge thermal_conductivity steam_state property_text
    ionization_pkw ionization_pkw_pt ionization_pkw_saturated_liquid neutral_ph
    pressures_ts saturation_pressure state_pt saturated_liquid);
use Carp       qw(croak);
use FindBin    qw($Bin);
use File::Spec ();

my $root = File::Spec->rel2abs("$Bin/../..");

sub rows {
    my ($name) = @_;
    open my $fh, '<', "$root/tests/data/$name" or croak "$name: $!";
    my @rows;
    while ( my $line = <$fh> ) {
        next if $line =~ /\A\#/xms;
        chomp $line;
        push @rows, [ split /\t/xms, $line ] if length $line;
    }
    close $fh or croak "$name: $!";
    return @rows;
}

sub close_to {
    my ( $got, $want, $relative, $label ) = @_;
    ok( abs( $got - $want ) <= $relative * abs($want) + 1e-9, $label );
    return;
}

# Given the requested API, when resolved, then every callable is available.
for my $name (
    qw(call_batch call_batch_stats function_count function_id function_shape
    ionization_pkw ionization_pkw_pt ionization_pkw_saturated_liquid neutral_ph
    pressures_ts property_text state_hs state_pv state_px state_trho state_ts state_tv
    state_tx stats_merge steam_state summary_merge thermal_conductivity)
    )
{
    ok( Math::RiceMath::Steam->can($name), "$name is callable" );
}

# Given the native table, when names and ids are resolved, then shapes match plain calls.
ok( function_count() > 0, 'nonempty function table' );
is( function_id('unknown_function'), -4, 'unknown name' );
like( dies { function_shape(-1) }, qr/code/xms, 'unknown id rejected' );
my $id = function_id('saturation_pressure');
is( function_shape($id),                       [ 1, 1 ],  'scalar shape' );
is( function_shape( function_id('state_pt') ), [ 2, 10 ], 'state shape' );

# Given columns including a bad row, when called, then status, NaN and broadcasting are preserved.
my $batch = call_batch( 'state_pt', 3, [ [3], [ 300, 0, 400 ] ] );
is( $batch->{row_status}, [ 0, 1, 0 ], 'bad row isolated' );
is( $batch->{outputs}[5][0], state_pt( 3, 300 )->{h}, 'column order' );
ok( $batch->{outputs}[0][1] != $batch->{outputs}[0][1], 'failed output NaN' );
like( dies { call_batch( $id, 3, [ [ 300, 400 ] ] ) }, qr/length/xms,  'length mismatch rejected' );
like( dies { call_batch( $id, 1, [] ) },               qr/columns/xms, 'input count checked' );
is( call_batch( $id, 0, [ [] ] )->{outputs}, [ [] ], 'zero rows' );

# Given chunks, when merged, then summaries, bins, limits and groups equal one batch.
my @temperatures = ( 300, 400, 500, 0 );
my @group_ids    = ( 0,   1,   0,   1 );
my %options = ( limits => [1], histogram => [ 4, 0, 5 ], groups => \@group_ids, n_groups => 2 );
my $all     = call_batch_stats( $id, 4, [ \@temperatures ], \%options );
my $chunk_a = call_batch_stats( $id, 2, [ [ 300, 400 ] ], \%options )->{stats};
my $chunk_b = call_batch_stats( $id, 2, [ [ 500, 0 ] ],   { %options, first_row => 2 } )->{stats};
my $summary = summary_merge( $chunk_a->{summary}, $chunk_b->{summary} );
my $merged  = stats_merge( $chunk_a, $chunk_b );

for my $key (qw(count failed min_row max_row)) {
    is( $summary->{$key},         $all->{stats}{summary}{$key}, "summary merge $key" );
    is( $merged->{summary}{$key}, $summary->{$key},             "stats merge $key" );
}
close_to( $summary->{mean},     $all->{stats}{summary}{mean},     1e-14, 'merged mean' );
close_to( $summary->{variance}, $all->{stats}{summary}{variance}, 1e-14, 'merged variance' );
is( $merged->{below},             $all->{stats}{below},      'merged limits' );
is( $merged->{bin_counts},        $all->{stats}{bin_counts}, 'merged histogram' );
is( $merged->{groups}[1]{failed}, 1,                         'group failure retained' );
is( $all->{outputs},
    call_batch( $id, 4, [ \@temperatures ] )->{outputs},
    'stats preserve value bits'
);
like( dies { stats_merge( $merged, call_batch_stats( $id, 1, [ [300] ], {} )->{stats} ) },
    qr/code/xms, 'incompatible statistics rejected' );

# Given installed distribution data is absent, when replay is reached, then it skips checkout rows.
SKIP: {
    skip 'repository data required for replay', 1 if !-d "$root/tests/data";
    my $checked = 0;
    for my $row ( rows('conductivity_critical.tsv') ) {
        next if $row->[0] ne 'thermal_conductivity' || $row->[3] ne '-';
        my ( $name, $p, $t, undef, $want, $rel ) = @{$row};
        close_to( thermal_conductivity( $p, $t ), $want, $rel, "$name replay $p $t" );
        my $u
            = thermal_conductivity( { value => $p, std_dev => 0 }, { value => $t, std_dev => 0 } );
        is( $u->{value},                thermal_conductivity( $p, $t ), 'uncertain nominal bits' );
        is( $u->{std_dev},              0,                              'exact measured inputs' );
        is( scalar @{ $u->{gradient} }, 2,                              'propagation gradient' );
        $checked++;
    }

    # Given conductivity oracle columns, when batched and merged, then the oracle mean is retained.
    my @reference = grep { $_->[0] eq 'thermal_conductivity' && $_->[3] eq '-' }
        rows('conductivity_critical.tsv');
    my @p             = map { $_->[1] } @reference;
    my @t             = map { $_->[2] } @reference;
    my $replay        = call_batch_stats( 'thermal_conductivity', scalar @p, [ \@p, \@t ], {} );
    my $expected_mean = 0;
    for my $i ( 0 .. $#reference ) {
        close_to(
            $replay->{outputs}[0][$i], $reference[$i][4],
            $reference[$i][5],         'bulk oracle replay'
        );
        $expected_mean += $reference[$i][4] / @reference;
    }
    close_to( $replay->{stats}{summary}{mean}, $expected_mean, 1e-7, 'statistics oracle replay' );
    my $half     = int( @reference / 2 );
    my $replay_a = call_batch_stats( 'thermal_conductivity', $half,
        [ [ @p[ 0 .. $half - 1 ] ], [ @t[ 0 .. $half - 1 ] ] ], {} )->{stats};
    my $replay_b = call_batch_stats(
        'thermal_conductivity', @p - $half,
        [ [ @p[ $half .. $#p ] ], [ @t[ $half .. $#t ] ] ],
        { first_row => $half }
    )->{stats};
    close_to( summary_merge( $replay_a->{summary}, $replay_b->{summary} )->{mean},
        $expected_mean, 1e-7, 'summary merge oracle replay' );
    close_to( stats_merge( $replay_a, $replay_b )->{summary}{mean},
        $expected_mean, 1e-7, 'stats merge oracle replay' );
    my $measured
        = thermal_conductivity( { value => 3, std_dev => 0.01 }, { value => 400, std_dev => 0.1 } );
    my $gradient = $measured->{gradient};
    close_to(
        $measured->{std_dev}**2,
        ( $gradient->[0] * 0.01 )**2 + ( $gradient->[1] * 0.1 )**2,
        1e-12, 'nonzero independent propagation'
    );
    ok( $measured->{std_dev} > 0, 'nonzero measured uncertainty' );

    for my $row ( rows('ionization_reference.tsv') ) {
        my ( $kind, $t, $rho, $want ) = @{$row};
        close_to(
            ionization_pkw( $t, $rho * 1000 ),
            $want,
            $kind eq 'check' ? 1e-7 : 1e-12,
            "ionization replay $t $rho"
        );
        $checked++;
    }

    # State-pair oracle rows also exercise the textual selector and complete-state record.
    my %seen;
    for my $r ( rows('state_pairs.tsv') ) {
        next if $r->[0] ne 'single' || $r->[1] != 1 || $r->[3] < 400 || $seen{ $r->[1] }++;
        my ( undef, undef, $p, $t, $v, undef, $h, $s ) = @{$r};
        my @cases = (
            [ state_hs   => $h, $s ],
            [ state_pv   => $p, $v ],
            [ state_trho => $t, 1 / $v ],
            [ state_ts   => $t, $s ],
            [ state_tv   => $t, $v ]
        );
        for my $case (@cases) {
            my ( $name, @args ) = @{$case};
            my $state = Math::RiceMath::Steam->can($name)->(@args);
            close_to( $state->{h}, $h, 1e-6, "$name replay enthalpy" );
        }
        my $pressures = pressures_ts( $t, $s );
        close_to( $pressures->[0], $p, 1e-6, 'pressure replay' );
        ok( $pressures->[1] != $pressures->[1], 'single root sentinel' );
        close_to( property_text( 'H', 'P', $p, 'T', $t ), $h, 1e-10, 'text selector replay' );
        close_to( steam_state( $p, $t )->{state}{h},      $h, 1e-10, 'whole state replay' );
        my $q = ionization_pkw_pt( $p, $t );
        is( $q, ionization_pkw( $t, state_pt( $p, $t )->{rho} ), 'pt density route' );
        is( neutral_ph( $p, $t ), $q / 2,                        'neutral pH' );
        is( ionization_pkw_saturated_liquid($t),
            ionization_pkw( $t, saturated_liquid($t)->{rho} ),
            'saturated density route'
        );
        $checked++;
    }
    my $wet_checked = 0;
    for my $r ( rows('state_pairs.tsv') ) {
        next if $r->[0] ne 'wet';
        my ( undef, $x, $p, $t, undef, undef, $h ) = @{$r};
        close_to( Math::RiceMath::Steam::state_px( $p, $x )->{h}, $h, 1e-6, 'state_px wet replay' );
        close_to( Math::RiceMath::Steam::state_tx( $t, $x )->{h}, $h, 1e-6, 'state_tx wet replay' );
        $wet_checked++;
    }
    ok( $checked && $wet_checked, 'all reference sources replayed' );
}

# Given invalid inputs, when new functions run, then errors retain their argument names.
like( dies { thermal_conductivity( -1, 300 ) },          qr/p/xms,      'conductivity error' );
like( dies { ionization_pkw( 0, 1000 ) },                qr/t/xms,      'ionization error' );
like( dies { property_text( 'bad', 'P', 3, 'T', 300 ) }, qr/output/xms, 'selector error' );
like( dies { steam_state( 0, 300 ) },                    qr/p/xms,      'whole-state error' );
my $whole = steam_state( 3, 300 );
is( $whole->{phase},                              1,     'liquid phase' );
is( steam_state( 1, 700 )->{saturation_pressure}, undef, 'absent optional field' );

done_testing;

1;
