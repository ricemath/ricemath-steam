function varargout = region2_metastable(p, t)
%REGION2_METASTABLE IF97 steam function region2_metastable (C export rm_steam_region2_metastable).
%   r = ricemath.steam.region2_metastable(p, t)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     p  pressure in MPa
%     t  temperature in K
%   An input may be a scalar struct with fields value and std_dev (docs/matlab.md).
%
%   Output r: struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('region2_metastable', p, t);
end
