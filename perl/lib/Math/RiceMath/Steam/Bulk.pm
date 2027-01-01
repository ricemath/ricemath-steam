package Math::RiceMath::Steam::Bulk;

use strict;
use warnings;
use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::Steam::FFI;

our @EXPORT_OK = qw(function_count function_id function_shape call_batch call_batch_stats
    summary_merge stats_merge);
my %calls;
my $ready;
my ( $summary_size, $stats_size );
my @summary
    = qw(size count failed mean variance std_dev has_min has_max min_row min max_row max state);
my @values = qw(count failed mean variance std_dev has_min has_max min_row min max_row max);

sub _init {
    return if $ready;
    my $ffi    = Math::RiceMath::Steam::FFI::load();
    my @layout = (
        size_t       => 'size',
        uint64       => 'count',
        uint64       => 'failed',
        double       => 'mean',
        double       => 'variance',
        double       => 'std_dev',
        sint32       => 'has_min',
        sint32       => 'has_max',
        uint64       => 'min_row',
        double       => 'min',
        uint64       => 'max_row',
        double       => 'max',
        'uint64[12]' => 'state'
    );
    Math::RiceMath::Steam::FFI::layout( 'Math::RiceMath::Steam::Bulk::Summary', @layout );
    my @flat;
    while (@layout) {
        my ( $type, $name ) = splice @layout, 0, 2;
        push @flat, $type, "summary_$name";
    }
    Math::RiceMath::Steam::FFI::layout(
        'Math::RiceMath::Steam::Bulk::Stats',
        size_t => 'size',
        size_t => 'column',
        uint64 => 'first_row',
        @flat,
        size_t => 'n_limits',
        opaque => 'limits',
        opaque => 'below',
        opaque => 'at_or_above',
        size_t => 'bins',
        double => 'low',
        double => 'high',
        opaque => 'bin_counts',
        uint64 => 'hist_below',
        uint64 => 'hist_above',
        size_t => 'n_groups',
        opaque => 'group_ids',
        size_t => 'n_group_ids',
        opaque => 'groups'
    );
    $ffi->type( 'record(Math::RiceMath::Steam::Bulk::Summary)*' => 'summary' );
    $ffi->type( 'record(Math::RiceMath::Steam::Bulk::Stats)*'   => 'stats' );
    $summary_size = $ffi->sizeof('record(Math::RiceMath::Steam::Bulk::Summary)');
    $stats_size   = $ffi->sizeof('record(Math::RiceMath::Steam::Bulk::Stats)');
    require FFI::Platypus::Buffer;
    $ready = 1;
    return;
}

sub _call {
    my ( $name, $types, @args ) = @_;
    _init();
    my $call = $calls{$name}
        //= Math::RiceMath::Steam::FFI::load()->function( "rm_steam_$name", $types, 'sint32' );
    return $call->call(@args);
}

sub function_count {
    my (@args) = @_;
    croak 'function_count expects no arguments' if @args;
    return _call( 'function_count', [] );
}

sub function_id {
    my (@args) = @_;
    croak 'function_id expects a name' if @args != 1;
    return _call( 'function_id', ['string'], @args );
}

sub function_shape {
    my (@args) = @_;
    croak 'function_shape expects an id' if @args != 1;
    my ( $n, $m ) = ( 0, 0 );
    my $code = _call( 'function_shape', [ 'sint32', 'size_t*', 'size_t*' ], $args[0], \$n, \$m );
    croak "function_shape: code $code" if $code;
    return [ $n, $m ];
}

# Buffers stay owned by the result until the native statistics are no longer needed.
sub _buffer {
    my ( $owner, $key, $format, $values ) = @_;
    $owner->{buffers}{$key} = pack $format, @{$values};
    my ($pointer) = FFI::Platypus::Buffer::scalar_to_buffer( $owner->{buffers}{$key} );
    return $pointer;
}

sub _pointer {
    my ($bytes)   = @_;
    my ($pointer) = FFI::Platypus::Buffer::scalar_to_buffer( ${$bytes} );
    return $pointer;
}

sub _stats {
    my ( $options, $rows ) = @_;
    my $s = Math::RiceMath::Steam::Bulk::Stats->new;
    $s->size($stats_size);
    $s->column( $options->{column}       // 0 );
    $s->first_row( $options->{first_row} // 0 );
    my $out    = { native => $s, buffers => {}, options => $options };
    my $limits = $options->{limits} // [];
    croak 'at most 16 limits' if @{$limits} > 16;
    $s->n_limits( scalar @{$limits} );
    $s->limits( _buffer( $out, 'limits', 'd*', $limits ) );
    $s->below( _buffer( $out, 'below', 'Q*', [ (0) x @{$limits} ] ) );
    $s->at_or_above( _buffer( $out, 'at_or_above', 'Q*', [ (0) x @{$limits} ] ) );
    my ( $bins, $low, $high ) = @{ $options->{histogram} // [ 0, 0, 0 ] };
    croak 'bins must be a nonnegative integer' if $bins < 0 || $bins != int $bins;
    $s->bins($bins);
    $s->low($low);
    $s->high($high);
    $s->bin_counts( _buffer( $out, 'bin_counts', 'Q*', [ (0) x $bins ] ) );
    my $groups = $options->{groups}   // [];
    my $count  = $options->{n_groups} // 0;
    croak 'at most 64 groups' if $count < 0 || $count > 64 || $count != int $count;
    $s->n_groups($count);
    $s->n_group_ids( scalar @{$groups} );
    $s->group_ids( _buffer( $out, 'group_ids', 'L*', $groups ) );
    my $size = $summary_size;
    $s->groups( _buffer( $out, 'groups', 'C*', [ (0) x ( $size * $count ) ] ) );
    return $out;
}

sub _summary_hash {
    my ($native_summary) = @_;
    return { native => $native_summary, map { $_ => $native_summary->$_ } @values };
}

sub _refresh {
    my ($out)   = @_;
    my $s       = $out->{native};
    my $summary = Math::RiceMath::Steam::Bulk::Summary->new;
    for my $name (@summary) {
        my $field = "summary_$name";
        $summary->$name( $s->$field );
    }
    $out->{summary} = _summary_hash($summary);
    for my $key (qw(below at_or_above bin_counts)) {
        $out->{$key} = [ unpack 'Q*', $out->{buffers}{$key} ];
    }
    $out->{$_} = $s->$_ for qw(hist_below hist_above);
    my $size = $summary_size;
    my @groups;
    for my $i ( 0 .. $s->n_groups - 1 ) {
        my $bytes          = substr $out->{buffers}{groups}, $i * $size, $size;
        my $native_summary = bless \$bytes, 'Math::RiceMath::Steam::Bulk::Summary';
        push @groups, _summary_hash($native_summary);
    }
    $out->{groups} = \@groups;
    return $out;
}

sub _batch {
    my ( $id, $rows, $inputs, $options ) = @_;
    _init();
    croak 'rows must be a nonnegative integer' if $rows < 0 || $rows != int $rows;
    $id = function_id($id) if $id !~ /\A-?[0-9]+\z/xms;
    my ( $n, $m ) = @{ function_shape($id) };
    croak "expected $n input columns" if @{$inputs} != $n;
    croak 'each input length must be rows or 1'
        if grep { ref $_ ne 'ARRAY' || ( @{$_} != $rows && @{$_} != 1 ) } @{$inputs};
    my @in         = map { pack 'd*', @{$_} } @{$inputs};
    my @out        = map { pack 'd*', (0) x $rows } 1 .. $m;
    my @ptr_in     = map { _pointer( \$_ ) } @in;
    my @ptr_out    = map { _pointer( \$_ ) } @out;
    my @lens       = map { scalar @{$_} } @{$inputs};
    my $status_len = $rows || 1;
    my @status     = (0) x $status_len;
    my @types
        = ( 'sint32', 'size_t', "opaque[$n]", "size_t[$n]", "opaque[$m]", "sint32[$status_len]" );
    my @args = ( $id, $rows, \@ptr_in, \@lens, \@ptr_out, \@status );
    my $stats;
    my $name = 'call_batch';

    if ( defined $options ) {
        $stats = _stats( $options, $rows );
        push @types, 'stats';
        push @args,  $stats->{native};
        $name = 'call_batch_stats';
    }

    # Array types depend on the row count; do not cache a function by name alone.
    my $code
        = Math::RiceMath::Steam::FFI::load()
        ->function( "rm_steam_$name", \@types, 'sint32' )
        ->call(@args);
    croak "$name: code $code" if $code;
    @status = () if !$rows;
    my $result = { outputs => [ map { [ unpack 'd*', $_ ] } @out ], row_status => \@status };
    $result->{stats} = _refresh($stats) if $stats;
    return $result;
}

sub call_batch {
    my (@args) = @_;
    croak 'call_batch expects (function, rows, inputs)' if @args != 3;
    return _batch(@args);
}

sub call_batch_stats {
    my (@args) = @_;
    croak 'call_batch_stats expects (function, rows, inputs, options)' if @args != 4;
    return _batch(@args);
}

sub summary_merge {
    my ( $target, $other, @extra ) = @_;
    croak 'summary_merge expects two summaries' if !defined $other || @extra;
    my $code
        = _call( 'summary_merge', [ 'summary', 'summary' ], $target->{native}, $other->{native} );
    croak "summary_merge: code $code" if $code;
    %{$target} = %{ _summary_hash( $target->{native} ) };
    return $target;
}

sub stats_merge {
    my ( $target, $other, @extra ) = @_;
    croak 'stats_merge expects two statistics records' if !defined $other || @extra;
    my $code = _call( 'stats_merge', [ 'stats', 'stats' ], $target->{native}, $other->{native} );
    croak "stats_merge: code $code" if $code;
    return _refresh($target);
}

1;

__END__

=head1 NAME

Math::RiceMath::Steam::Bulk - Native column calls and mergeable statistics

=head1 DESCRIPTION

Public functions are re-exported by L<Math::RiceMath::Steam>. Batch inputs and
outputs are arrays of columns; singleton input columns broadcast to every row.
Statistics retain their native records and owned buffers for subsequent merges.
Treat the C<native> and C<buffers> keys as private and retain the returned records.

=cut
