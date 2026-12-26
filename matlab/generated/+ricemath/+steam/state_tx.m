function varargout = state_tx(t, x)
%STATE_TX IF97 steam function state_tx (C export rm_steam_state_tx).
%   r = ricemath.steam.state_tx(t, x)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     t  temperature in K
%     x  vapor fraction (dimensionless)
%
%   Output r: struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('state_tx', t, x);
end
