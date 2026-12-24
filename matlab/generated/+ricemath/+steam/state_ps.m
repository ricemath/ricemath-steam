function varargout = state_ps(p, s)
%STATE_PS IF97 steam function state_ps (C export rm_steam_state_ps).
%   r = ricemath.steam.state_ps(p, s)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     p  pressure in MPa
%     s  specific entropy in kJ/(kg K)
%   An input may be a scalar struct with fields value and std_dev (docs/matlab.md).
%
%   Output r: struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('state_ps', p, s);
end
