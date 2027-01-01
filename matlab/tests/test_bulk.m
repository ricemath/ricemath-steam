% Copyright (c) 2026 Kevin J. Rice
% Bulk call: one call for a whole column; the rules of the C bulk call.
% Given a bad row first and last, when the bulk call runs, then the good rows equal the plain call.
%!test
%! t = [-1; 300; 450; 700];
%! [outs, status] = ricemath_steam_bulk('saturation_pressure', t);
%! assert(isequal(status, int32([1; 0; 0; 2])));
%! assert(isnan(outs{1}(1)) && isnan(outs{1}(4)));
%! assert(outs{1}(2) == ricemath_steam_call('saturation_pressure', 300));
%! assert(outs{1}(3) == ricemath_steam_call('saturation_pressure', 450));
% Given 1000 rows, when the bulk call runs, then the library is called once.
%!test
%! before = ricemath_steam_mex('bulk_calls');
%! [outs, status] = ricemath_steam_bulk('saturation_pressure', linspace(280, 640, 1000)');
%! assert(ricemath_steam_mex('bulk_calls') - before == 1);
%! assert(all(status == 0) && numel(outs{1}) == 1000);
% Given one constant and one column, then each row equals the plain call with the constant.
%!test
%! rho = [900; 950; 1000];
%! outs = ricemath_steam_bulk('viscosity', rho, 400);
%! for i = 1:3
%!   assert(outs{1}(i) == ricemath_steam_call('viscosity', rho(i), 400));
%! end
% Given an empty column and a column of one row, then the outcomes follow the C rule.
%!test
%! [outs, status] = ricemath_steam_bulk('saturation_pressure', zeros(0, 1));
%! assert(isempty(outs{1}) && isempty(status));
%! outs = ricemath_steam_bulk('saturation_pressure', 300);
%! assert(numel(outs{1}) == 1);
% Given input columns of different lengths, then the call fails and writes nothing.
%!error <input lengths> ricemath_steam_bulk('viscosity', [900; 950; 1000], [400; 500]);

% Given the bulk registry, when counted through C, then all registered ids are included.
%!test
%! ids = regexp(fileread('src/bulk.rs'), '^        id: ', 'match', 'lineanchors');
%! assert(ricemath_steam_function_count(), numel(ids));
%!error id=ricemath:steam:invalid_input ricemath_steam_mex('function_count', 1)
