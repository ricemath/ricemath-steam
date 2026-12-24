function varargout = viscosity(rho, t)
%VISCOSITY IF97 steam function viscosity (C export rm_steam_viscosity).
%   r = ricemath.steam.viscosity(rho, t)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     rho  density in kg/m^3
%     t  temperature in K
%   An input may be a scalar struct with fields value and std_dev (docs/matlab.md).
%
%   Output r: value, the input shape.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('viscosity', rho, t);
end
