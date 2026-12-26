function varargout = state_trho(t, rho)
%STATE_TRHO IF97 steam function state_trho (C export rm_steam_state_trho).
%   r = ricemath.steam.state_trho(t, rho)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     t  temperature in K
%     rho  density in kg/m^3
%
%   Output r: struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('state_trho', t, rho);
end
