function varargout = wet_properties_px(p, x)
%WET_PROPERTIES_PX IF97 steam function wet_properties_px (C export rm_steam_wet_properties_px).
%   r = ricemath.steam.wet_properties_px(p, x)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     p  pressure in MPa
%     x  vapor fraction (dimensionless)
%   An input may be a scalar struct with fields value and std_dev (docs/matlab.md).
%
%   Output r: array, the input shape with a last dimension of 4.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('wet_properties_px', p, x);
end
