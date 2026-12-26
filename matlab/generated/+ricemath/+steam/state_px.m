function varargout = state_px(p, x)
%STATE_PX IF97 steam function state_px (C export rm_steam_state_px).
%   r = ricemath.steam.state_px(p, x)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     p  pressure in MPa
%     x  vapor fraction (dimensionless)
%
%   Output r: struct with the fields p, t, rho, v, u, h, s, cp, cv, w.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('state_px', p, x);
end
