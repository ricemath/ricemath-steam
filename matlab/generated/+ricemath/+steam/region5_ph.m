function varargout = region5_ph(p, h)
%REGION5_PH IF97 steam function region5_ph (C export rm_steam_region5_ph).
%   r = ricemath.steam.region5_ph(p, h)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     p  pressure in MPa
%     h  specific enthalpy in kJ/kg
%   An input may be a scalar struct with fields value and std_dev (docs/matlab.md).
%
%   Output r: struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('region5_ph', p, h);
end
