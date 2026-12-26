function varargout = state_ts(t, s)
%STATE_TS IF97 steam function state_ts (C export rm_steam_state_ts).
%   r = ricemath.steam.state_ts(t, s)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     t  temperature in K
%     s  specific entropy in kJ/(kg K)
%
%   Output r: struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('state_ts', t, s);
end
