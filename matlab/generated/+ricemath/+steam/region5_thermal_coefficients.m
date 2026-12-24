function varargout = region5_thermal_coefficients(p, t)
%REGION5_THERMAL_COEFFICIENTS IF97 steam function region5_thermal_coefficients (C export rm_steam_region5_thermal_coefficients).
%   r = ricemath.steam.region5_thermal_coefficients(p, t)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     p  pressure in MPa
%     t  temperature in K
%   An input may be a scalar struct with fields value and std_dev (docs/matlab.md).
%
%   Output r: array, the input shape with a last dimension of 3.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('region5_thermal_coefficients', p, t);
end
