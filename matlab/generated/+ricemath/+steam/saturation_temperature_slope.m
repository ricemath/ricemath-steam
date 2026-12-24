function varargout = saturation_temperature_slope(p)
%SATURATION_TEMPERATURE_SLOPE IF97 steam function saturation_temperature_slope (C export rm_steam_saturation_temperature_slope).
%   r = ricemath.steam.saturation_temperature_slope(p)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     p  pressure in MPa
%   An input may be a scalar struct with fields value and std_dev (docs/matlab.md).
%
%   Output r: value, the input shape.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('saturation_temperature_slope', p);
end
