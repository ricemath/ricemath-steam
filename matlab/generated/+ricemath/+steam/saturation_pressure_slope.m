function varargout = saturation_pressure_slope(t)
%SATURATION_PRESSURE_SLOPE IF97 steam function saturation_pressure_slope (C export rm_steam_saturation_pressure_slope).
%   r = ricemath.steam.saturation_pressure_slope(t)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     t  temperature in K
%   An input may be a scalar struct with fields value and std_dev (docs/matlab.md).
%
%   Output r: value, the input shape.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('saturation_pressure_slope', t);
end
