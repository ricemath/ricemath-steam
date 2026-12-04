function test_errors()
    % TEST_ERRORS test the error output forms through the public wrappers.
    %   Run the Octave test blocks with matlab/tests/run_tests.m.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! # Given invalid pressure, when two outputs are requested, then detail is returned.
%! [r, err] = ricemath.steam.region1(NaN, 500);
%! assert(isempty(r));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'p');
%! assert(err.reason, 'must be finite and greater than 0');
%! assert(err.message, 'invalid input p: must be finite and greater than 0');

%!test
%! # Given invalid pressure, when one output is requested, then Rust Display text is thrown.
%! caught = false;
%! try
%!   r = ricemath.steam.region1(NaN, 500);
%! catch err
%!   caught = true;
%!   assert(err.identifier, 'ricemath:steam:invalid_input');
%!   assert(err.message, 'invalid input p: must be finite and greater than 0');
%! end
%! assert(caught);
