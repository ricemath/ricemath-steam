function varargout = region_of(p, t)
%REGION_OF IF97 steam function region_of (C export rm_steam_region_of).
%   r = ricemath.steam.region_of(p, t)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     p  pressure in MPa
%     t  temperature in K
%
%   Output r: IF97 region code (dimensionless).
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('region_of', p, t);
end
