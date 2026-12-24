function varargout = thermal_coefficients_pt(p, t)
%THERMAL_COEFFICIENTS_PT IF97 steam function thermal_coefficients_pt (C export rm_steam_thermal_coefficients_pt).
%   r = ricemath.steam.thermal_coefficients_pt(p, t)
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
    [varargout{1:nargout}] = ricemath_steam_call('thermal_coefficients_pt', p, t);
end
