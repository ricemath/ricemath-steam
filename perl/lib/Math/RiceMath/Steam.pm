package Math::RiceMath::Steam;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Steam - Perl binding of the ricemath-steam C library

=head1 SYNOPSIS

    use Math::RiceMath::Steam ();
    print "version $Math::RiceMath::Steam::VERSION\n";

=head1 DESCRIPTION

This module binds the C library built by the C<capi/> crate with L<FFI::Platypus>.
Later releases add the functions to C<@EXPORT_OK>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
