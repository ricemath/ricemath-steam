package main;

use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Steam ();

# Given the requested API, when resolved, then every callable is available.
for my $name (qw(call_batch call_batch_stats function_count function_id function_shape
    ionization_pkw ionization_pkw_pt ionization_pkw_saturated_liquid neutral_ph
    pressures_ts property_text state_hs state_pv state_px state_trho state_ts state_tv
    state_tx stats_merge steam_state summary_merge thermal_conductivity)) {
    ok( Math::RiceMath::Steam->can($name), "$name is callable" );
}

done_testing;

1;
