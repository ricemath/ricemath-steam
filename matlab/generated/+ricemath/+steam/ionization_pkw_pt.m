function varargout = ionization_pkw_pt(p, t)
%IONIZATION_PKW_PT IF97 steam function ionization_pkw_pt (C export rm_steam_ionization_pkw_pt).
%   r = ricemath.steam.ionization_pkw_pt(p, t)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     p  pressure in MPa
%     t  temperature in K
%
%   Output r: value, the input shape.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('ionization_pkw_pt', p, t);
end
