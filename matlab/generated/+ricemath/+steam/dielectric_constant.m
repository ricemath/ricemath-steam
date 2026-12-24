function varargout = dielectric_constant(t, rho)
%DIELECTRIC_CONSTANT IF97 steam function dielectric_constant (C export rm_steam_dielectric_constant).
%   r = ricemath.steam.dielectric_constant(t, rho)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     t  temperature in K
%     rho  density in kg/m^3
%   An input may be a scalar struct with fields value and std_dev (docs/matlab.md).
%
%   Output r: value, the input shape.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('dielectric_constant', t, rho);
end
