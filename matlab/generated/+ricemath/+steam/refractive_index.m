function varargout = refractive_index(t, rho, wavelength)
%REFRACTIVE_INDEX IF97 steam function refractive_index (C export rm_steam_refractive_index).
%   r = ricemath.steam.refractive_index(t, rho, wavelength)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     t  temperature in K
%     rho  density in kg/m^3
%     wavelength  vacuum wavelength in micrometres
%   An input may be a scalar struct with fields value and std_dev (docs/matlab.md).
%
%   Output r: value, the input shape.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('refractive_index', t, rho, wavelength);
end
