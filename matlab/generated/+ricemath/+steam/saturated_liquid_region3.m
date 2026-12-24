function varargout = saturated_liquid_region3(t)
%SATURATED_LIQUID_REGION3 IF97 steam function saturated_liquid_region3 (C export rm_steam_saturated_liquid_region3).
%   r = ricemath.steam.saturated_liquid_region3(t)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     t  temperature in K
%   An input may be a scalar struct with fields value and std_dev (docs/matlab.md).
%
%   Output r: struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('saturated_liquid_region3', t);
end
