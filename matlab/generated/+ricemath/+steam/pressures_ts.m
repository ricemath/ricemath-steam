function varargout = pressures_ts(t, s)
%PRESSURES_TS IF97 steam function pressures_ts (C export rm_steam_pressures_ts).
%   r = ricemath.steam.pressures_ts(t, s)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     t  temperature in K
%     s  specific entropy in kJ/(kg K)
%
%   Output r: array, the input shape with a last dimension of 2.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('pressures_ts', t, s);
end
