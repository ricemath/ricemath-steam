function varargout = state_pv(p, v)
%STATE_PV IF97 steam function state_pv (C export rm_steam_state_pv).
%   r = ricemath.steam.state_pv(p, v)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     p  pressure in MPa
%     v  specific volume in m^3/kg
%
%   Output r: struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('state_pv', p, v);
end
