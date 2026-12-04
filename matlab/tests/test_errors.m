% Copyright (c) 2026 Kevin J. Rice
% Given invalid inputs, both output forms preserve each fixture error kind.
%!test
%! cases = {@() ricemath.steam.region1(NaN, 300), ...
%!          @() ricemath.steam.region1(3, 700), ...
%!          @() ricemath.steam.region3(1, 650)};
%! kinds = {'invalid_input', 'out_of_range', 'no_value'};
%! fields = {'p', 't', ''};
%! prefixes = {'invalid input p: ', 'out of range t: ', 'no value: '};
%! for k = 1:numel(cases)
%!     [r, err] = cases{k}();
%!     assert(isempty(r));
%!     assert(strcmp(err.kind_name, kinds{k}));
%!     assert(strcmp(err.field, fields{k}));
%!     assert(bitand(err.status, 255), k);
%!     assert(err.code, err.status);
%!     assert(err.set, 0);
%!     assert(strcmp(err.message, [prefixes{k}, err.reason]));
%!     assert(~isfield(err, 'expected_value'));
%!     thrown = false;
%!     try
%!         r = cases{k}();
%!     catch ex
%!         thrown = true;
%!         assert(strcmp(ex.identifier, ['ricemath:steam:', kinds{k}]));
%!         assert(strcmp(ex.message, err.message));
%!     end
%!     assert(thrown);
%! end

% Given success or an array containing an error, the two-output form is complete.
%!test
%! [r, err] = ricemath.steam.region1(single(3), single(300));
%! assert(isempty(err));
%! assert(isa(r.h, 'single'));
%! [r, err] = ricemath.steam.region1([3, NaN], 300);
%! assert(isempty(r));
%! assert(strcmp(err.field, 'p'));
%! assert(err.status, 257);
