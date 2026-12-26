function varargout = ionization_pkw(t, rho)
%IONIZATION_PKW IF97 steam function ionization_pkw (C export rm_steam_ionization_pkw).
%   r = ricemath.steam.ionization_pkw(t, rho)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     t  temperature in K
%     rho  density in kg/m^3
%
%   Output r: value, the input shape.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('ionization_pkw', t, rho);
end
